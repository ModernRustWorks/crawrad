//! Table browser tab with filter chips, pagination, and batched pending edits.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::probe::Probe;

/// Supported filter operators for a table column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterOp {
    /// Column equals `value`.
    Eq,
    /// Column does not equal `value`.
    Ne,
    /// Column contains `value`.
    Contains,
    /// Column starts with `value`.
    Starts,
    /// Column is greater than `value`.
    Gt,
    /// Column is less than `value`.
    Lt,
    /// Column is `NULL`.
    IsNull,
    /// Column is not `NULL`.
    NotNull,
}

/// A single filter chip applied to a [`TableTab`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filter {
    /// Target column name.
    pub column: String,
    /// Comparison operator.
    pub op: FilterOp,
    /// Operand text (ignored for `IsNull` and `NotNull`).
    pub value: String,
}

impl Filter {
    /// Creates a new filter chip.
    pub fn new(column: impl Into<String>, op: FilterOp, value: impl Into<String>) -> Self {
        Self {
            column: column.into(),
            op,
            value: value.into(),
        }
    }
}

/// A loaded page of rows returned by `crawrad-dbprobe --page`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Page {
    /// Column names in table order.
    pub columns: Vec<String>,
    /// Declared type names parallel to `columns`.
    pub kinds: Vec<String>,
    /// Primary key column names.
    pub key: Vec<String>,
    /// Rows on this page (`None` for `NULL`).
    pub rows: Vec<Vec<Option<String>>>,
    /// Total rows matching the active filters.
    pub total: u64,
}

/// A pending mutation waiting to be committed in one transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// Update one or more columns on the row identified by `key`.
    Update {
        /// Primary key column values identifying the row.
        key: BTreeMap<String, String>,
        /// Column -> new value (`None` for `NULL`).
        set: BTreeMap<String, Option<String>>,
    },
    /// Insert a new row with the given column values.
    Insert {
        /// Column -> value (`None` for `NULL`).
        values: BTreeMap<String, Option<String>>,
    },
    /// Delete the row identified by `key`.
    Delete {
        /// Primary key column values identifying the row.
        key: BTreeMap<String, String>,
    },
}

/// Model for a Data Explorer TABLE tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableTab {
    /// Connection URL.
    pub connection: String,
    /// Table name.
    pub table: String,
    /// Active filter chips.
    pub filters: Vec<Filter>,
    /// Current loaded page.
    pub page: Page,
    /// Pending edits, inserts, and deletes.
    pub pending: Vec<Change>,
    /// Page size limit.
    pub limit: usize,
    /// Page row offset.
    pub offset: usize,
}

#[derive(Deserialize)]
struct PagePayload {
    #[serde(default)]
    columns: Vec<String>,
    #[serde(default)]
    kinds: Vec<String>,
    #[serde(default)]
    key: Vec<String>,
    #[serde(default)]
    rows: Vec<Vec<Option<String>>>,
    #[serde(default)]
    total: u64,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Deserialize)]
struct ApplyPayload {
    #[serde(default)]
    applied: Option<usize>,
    #[serde(default)]
    error: Option<String>,
}

impl TableTab {
    /// Creates a new table tab for `connection` and `table`.
    pub fn new(connection: impl Into<String>, table: impl Into<String>) -> Self {
        Self {
            connection: connection.into(),
            table: table.into(),
            filters: Vec::new(),
            page: Page::default(),
            pending: Vec::new(),
            limit: 100,
            offset: 0,
        }
    }

    /// Loads the current page from `probe`.
    pub fn load(&mut self, probe: &dyn Probe) -> Result<(), String> {
        let limit_str = self.limit.to_string();
        let offset_str = self.offset.to_string();
        let filters_json = serde_json::to_string(&self.filters).map_err(|e| e.to_string())?;
        let mut args = vec![
            "--url",
            &self.connection,
            "--page",
            "--table",
            &self.table,
            "--limit",
            &limit_str,
            "--offset",
            &offset_str,
        ];
        if !self.filters.is_empty() {
            args.push("--filters");
            args.push(&filters_json);
        }
        let raw = probe.call(&args)?;
        let payload: PagePayload =
            serde_json::from_str(raw.trim()).map_err(|e| format!("invalid --page JSON: {e}"))?;
        if let Some(err) = payload.error {
            return Err(err);
        }
        self.page = Page {
            columns: payload.columns,
            kinds: payload.kinds,
            key: payload.key,
            rows: payload.rows,
            total: payload.total,
        };
        Ok(())
    }

    /// Adds a filter chip and resets pagination to the first page.
    pub fn add_filter(&mut self, filter: Filter) {
        self.filters.push(filter);
        self.offset = 0;
    }

    /// Removes the filter chip at `index` and resets pagination to the first page.
    pub fn remove_filter(&mut self, index: usize) {
        if index < self.filters.len() {
            self.filters.remove(index);
            self.offset = 0;
        }
    }

    /// Records a pending cell edit on `row` for `column`, coalescing repeated edits to the same cell.
    pub fn edit(
        &mut self,
        row: usize,
        column: &str,
        text: impl Into<String>,
    ) -> Result<(), String> {
        let key = self.row_key(row)?;
        let mut set = BTreeMap::new();
        set.insert(column.to_string(), Some(text.into()));
        self.check_values(&set)?;
        self.edit_by_key(key, set);
        Ok(())
    }

    /// Records pending column updates on the row identified by `key`, coalescing repeated edits.
    pub fn edit_by_key(
        &mut self,
        key: BTreeMap<String, String>,
        set: BTreeMap<String, Option<String>>,
    ) {
        if let Some(Change::Update { set: existing, .. }) = self
            .pending
            .iter_mut()
            .find(|c| matches!(c, Change::Update { key: k, .. } if k == &key))
        {
            for (col, val) in set {
                existing.insert(col, val);
            }
        } else {
            self.pending.push(Change::Update { key, set });
        }
    }

    /// Records a pending row insertion.
    pub fn insert(&mut self, values: BTreeMap<String, Option<String>>) {
        self.pending.push(Change::Insert { values });
    }

    /// Records a pending row deletion for `row`.
    pub fn delete(&mut self, row: usize) -> Result<(), String> {
        let key = self.row_key(row)?;
        self.delete_by_key(key);
        Ok(())
    }

    /// Records a pending row deletion for the row identified by `key`.
    pub fn delete_by_key(&mut self, key: BTreeMap<String, String>) {
        let already_deleted = self
            .pending
            .iter()
            .any(|c| matches!(c, Change::Delete { key: k } if k == &key));
        if !already_deleted {
            self.pending.push(Change::Delete { key });
        }
    }

    /// Returns the number of pending changes.
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    /// Drops all pending changes without touching the database.
    pub fn discard(&mut self) {
        self.pending.clear();
    }

    /// Commits all pending changes in a single transaction via `--apply`, then reloads on success.
    pub fn save(&mut self, probe: &dyn Probe) -> Result<usize, String> {
        if self.pending.is_empty() {
            return Ok(0);
        }
        let changes_json: Vec<serde_json::Value> = self
            .pending
            .iter()
            .map(|change| match change {
                Change::Update { key, set } => serde_json::json!({
                    "kind": "update",
                    "key": key,
                    "set": set,
                }),
                Change::Insert { values } => serde_json::json!({
                    "kind": "insert",
                    "values": values,
                }),
                Change::Delete { key } => serde_json::json!({
                    "kind": "delete",
                    "key": key,
                }),
            })
            .collect();
        let payload = serde_json::json!({
            "table": self.table,
            "changes": changes_json,
        })
        .to_string();

        let raw = probe.call(&["--url", &self.connection, "--apply", &payload])?;
        let resp: ApplyPayload =
            serde_json::from_str(raw.trim()).map_err(|e| format!("invalid --apply JSON: {e}"))?;
        if let Some(err) = resp.error {
            return Err(err);
        }
        let applied = resp.applied.unwrap_or(self.pending.len());
        self.pending.clear();
        self.load(probe)?;
        Ok(applied)
    }

    /// Formats the status footer, e.g. `"4 of 8 rows · filtered"` or `"8 rows"`.
    pub fn footer(&self) -> String {
        let shown = self.page.rows.len();
        let total = self.page.total;
        let noun = if total == 1 { "row" } else { "rows" };
        if self.filters.is_empty() {
            if shown as u64 == total {
                format!("{total} {noun}")
            } else {
                format!("{shown} of {total} {noun}")
            }
        } else {
            format!("{shown} of {total} {noun} · filtered")
        }
    }

    /// Returns the display text for `(row, column)`, preferring any pending edit over the loaded cell.
    pub fn cell(&self, row: usize, column: &str) -> String {
        if let Ok(key) = self.row_key(row)
            && let Some(Change::Update { set, .. }) = self
                .pending
                .iter()
                .rev()
                .find(|c| matches!(c, Change::Update { key: k, .. } if k == &key))
            && let Some(pending_val) = set.get(column)
        {
            return pending_val.clone().unwrap_or_default();
        }
        let Some(col_idx) = self.page.columns.iter().position(|c| c == column) else {
            return String::new();
        };
        self.page
            .rows
            .get(row)
            .and_then(|r| r.get(col_idx))
            .and_then(|cell| cell.as_ref())
            .cloned()
            .unwrap_or_default()
    }

    /// Refuses a value its column's declared type cannot hold, and a column
    /// the table does not have, before anything is recorded.
    pub fn check_values(&self, values: &BTreeMap<String, Option<String>>) -> Result<(), String> {
        for (column, value) in values {
            let Some(i) = self.page.columns.iter().position(|c| c == column) else {
                let known = self.page.columns.join(", ");
                return Err(format!(
                    "no column `{column}` in `{}` (it has: {known})",
                    self.table
                ));
            };
            let kind = self.page.kinds.get(i).map(String::as_str).unwrap_or("");
            check_value(column, kind, value.as_deref())?;
        }
        Ok(())
    }

    fn row_key(&self, row: usize) -> Result<BTreeMap<String, String>, String> {
        if self.page.key.is_empty() {
            return Err("table has no primary key".to_string());
        }
        let row_cells = self
            .page
            .rows
            .get(row)
            .ok_or_else(|| format!("row index {row} out of bounds"))?;
        let mut key = BTreeMap::new();
        for pk_col in &self.page.key {
            let col_idx = self
                .page
                .columns
                .iter()
                .position(|c| c == pk_col)
                .ok_or_else(|| format!("primary key column '{pk_col}' missing from page"))?;
            let val = row_cells
                .get(col_idx)
                .and_then(|v| v.as_ref())
                .ok_or_else(|| format!("primary key column '{pk_col}' is NULL"))?;
            key.insert(pk_col.clone(), val.clone());
        }
        Ok(key)
    }
}

/// Checks `value` against the declared type `kind` of `column`, by the
/// type's affinity: whole numbers for INT types, numbers for REAL, FLOAT,
/// DOUBLE, NUMERIC and DECIMAL, true/false/1/0 for BOOL. Any other type,
/// and NULL, is accepted: the database has the last word.
pub fn check_value(column: &str, kind: &str, value: Option<&str>) -> Result<(), String> {
    let Some(text) = value else {
        return Ok(());
    };
    let upper = kind.to_ascii_uppercase();
    let trimmed = text.trim();
    let (ok, expected) = if upper.contains("INT") {
        (trimmed.parse::<i64>().is_ok(), "a whole number")
    } else if ["REAL", "FLOA", "DOUB", "NUMERIC", "DECIMAL"]
        .iter()
        .any(|k| upper.contains(k))
    {
        (trimmed.parse::<f64>().is_ok_and(f64::is_finite), "a number")
    } else if upper.contains("BOOL") {
        let word = trimmed.to_ascii_lowercase();
        (
            matches!(word.as_str(), "true" | "false" | "1" | "0"),
            "true, false, 1 or 0",
        )
    } else {
        (true, "")
    };
    if ok {
        Ok(())
    } else {
        Err(format!(
            "`{column}` is {kind}: \"{text}\" is not {expected}"
        ))
    }
}
