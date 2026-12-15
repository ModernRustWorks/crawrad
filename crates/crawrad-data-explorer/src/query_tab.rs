//! SQL query tab with parameter extraction, schema checking, and execution.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use portadb_core::schema_snapshot::SchemaSnapshot;
use serde::Deserialize;

use crate::probe::Probe;

/// Read-only result of running a SQL statement in [`QueryTab`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryResult {
    /// Column names returned by a `SELECT`.
    pub columns: Vec<String>,
    /// Inferred type names parallel to `columns`.
    pub kinds: Vec<String>,
    /// Result rows (`None` for `NULL`).
    pub rows: Vec<Vec<Option<String>>>,
    /// Total rows returned before the 500-row cap.
    pub total: u64,
    /// Whether the result was truncated at 500 rows.
    pub truncated: bool,
    /// Affected row count for non-`SELECT` statements.
    pub affected: Option<u64>,
}

/// Model for a Data Explorer QUERY tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryTab {
    /// Connection URL.
    pub connection: String,
    /// SQL text, possibly containing `:name` parameters.
    pub sql: String,
    /// Parameter values keyed by parameter name (without leading `:`).
    pub params: BTreeMap<String, String>,
    /// Last execution result, if any.
    pub result: Option<QueryResult>,
    /// Schema check problems from [`QueryTab::check`].
    pub problems: Vec<String>,
}

#[derive(Deserialize)]
struct RunPayload {
    #[serde(default)]
    columns: Vec<String>,
    #[serde(default)]
    kinds: Vec<String>,
    #[serde(default)]
    rows: Vec<Vec<Option<String>>>,
    #[serde(default)]
    total: u64,
    #[serde(default)]
    truncated: bool,
    #[serde(default)]
    affected: Option<u64>,
    #[serde(default)]
    error: Option<String>,
}

impl QueryTab {
    /// Creates a new query tab for `connection` and `sql`.
    pub fn new(connection: impl Into<String>, sql: impl Into<String>) -> Self {
        Self {
            connection: connection.into(),
            sql: sql.into(),
            params: BTreeMap::new(),
            result: None,
            problems: Vec::new(),
        }
    }

    /// Extracts `:name` parameters in first-appearance order, ignoring quotes, comments, and `::` casts.
    pub fn parameters(&self) -> Vec<String> {
        let bytes = self.sql.as_bytes();
        let len = bytes.len();
        let mut i = 0;
        let mut out: Vec<String> = Vec::new();

        while i < len {
            let b = bytes[i];
            // Single-quoted string literal '...'
            if b == b'\'' {
                i += 1;
                while i < len {
                    if bytes[i] == b'\'' {
                        if i + 1 < len && bytes[i + 1] == b'\'' {
                            i += 2;
                        } else {
                            i += 1;
                            break;
                        }
                    } else {
                        i += 1;
                    }
                }
                continue;
            }
            // Double-quoted identifier "..."
            if b == b'"' {
                i += 1;
                while i < len {
                    if bytes[i] == b'"' {
                        if i + 1 < len && bytes[i + 1] == b'"' {
                            i += 2;
                        } else {
                            i += 1;
                            break;
                        }
                    } else {
                        i += 1;
                    }
                }
                continue;
            }
            // Line comment -- ...
            if b == b'-' && i + 1 < len && bytes[i + 1] == b'-' {
                i += 2;
                while i < len && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            // Block comment /* ... */
            if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
                i += 2;
                while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                if i + 1 < len {
                    i += 2;
                }
                continue;
            }
            // Named parameter :identifier (ignore :: casts)
            if b == b':' {
                if i + 1 < len && bytes[i + 1] == b':' {
                    i += 2;
                    continue;
                }
                if i + 1 < len && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'_') {
                    i += 1;
                    let start = i;
                    while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                        i += 1;
                    }
                    let name = &self.sql[start..i];
                    if !out.iter().any(|existing| existing == name) {
                        out.push(name.to_string());
                    }
                    continue;
                }
            }
            i += 1;
        }
        out
    }

    /// Checks `self.sql` against `snapshot` and stores any problems in `self.problems`.
    pub fn check(&mut self, snapshot: &SchemaSnapshot) {
        self.problems = match snapshot.check_sql(&self.sql) {
            Ok(()) => Vec::new(),
            Err(probs) => probs,
        };
    }

    /// Returns `true` when the statement is not a `SELECT` or `WITH` and needs confirmation.
    pub fn needs_confirmation(&self) -> bool {
        let bytes = self.sql.as_bytes();
        let len = bytes.len();
        let mut i = 0;
        loop {
            while i < len && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i + 1 < len && bytes[i] == b'-' && bytes[i + 1] == b'-' {
                i += 2;
                while i < len && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
                i += 2;
                while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                if i + 1 < len {
                    i += 2;
                }
                continue;
            }
            break;
        }
        let start = i;
        while i < len && bytes[i].is_ascii_alphabetic() {
            i += 1;
        }
        if start == i {
            return false;
        }
        let kw = &self.sql[start..i];
        !kw.eq_ignore_ascii_case("SELECT") && !kw.eq_ignore_ascii_case("WITH")
    }

    /// Executes `self.sql` through `probe`, refusing non-SELECT statements unless `confirm` is `true`.
    pub fn run(&mut self, probe: &dyn Probe, confirm: bool) -> Result<(), String> {
        if self.needs_confirmation() && !confirm {
            return Err("statement is not a SELECT and needs confirmation".to_string());
        }
        let params_json = params_json(&self.params);
        let mut args = vec![
            "--url",
            &self.connection,
            "--run",
            "--sql",
            &self.sql,
            "--params",
            &params_json,
        ];
        if confirm {
            args.push("--confirm");
        }
        let raw = probe.call(&args)?;
        let payload: RunPayload =
            serde_json::from_str(raw.trim()).map_err(|e| format!("invalid --run JSON: {e}"))?;
        if let Some(err) = payload.error {
            return Err(err);
        }
        self.result = Some(QueryResult {
            columns: payload.columns,
            kinds: payload.kinds,
            rows: payload.rows,
            total: payload.total,
            truncated: payload.truncated,
            affected: payload.affected,
        });
        Ok(())
    }

    /// Formats `self.sql` as a `portadb_derive::query!("...")` Rust macro invocation.
    pub fn as_query_macro(&self) -> String {
        let mut lit = String::with_capacity(self.sql.len() + 2);
        lit.push('"');
        for ch in self.sql.chars() {
            match ch {
                '\\' => lit.push_str("\\\\"),
                '"' => lit.push_str("\\\""),
                '\n' => lit.push_str("\\n"),
                '\r' => lit.push_str("\\r"),
                '\t' => lit.push_str("\\t"),
                c if c.is_control() => {
                    let _ = write!(lit, "\\u{{{:x}}}", c as u32);
                }
                c => lit.push(c),
            }
        }
        lit.push('"');
        format!("portadb_derive::query!({lit})")
    }
}

/// The `--params` JSON: a field that reads back exactly as an integer goes as a
/// number, so `id = :id` compares an integer column with an integer on every
/// database; anything else (`0123`, `1.0`, `abc`) stays text.
pub fn params_json(params: &BTreeMap<String, String>) -> String {
    let map: serde_json::Map<String, serde_json::Value> = params
        .iter()
        .map(|(name, text)| {
            let value = match text.parse::<i64>() {
                Ok(n) if n.to_string() == *text => serde_json::Value::from(n),
                _ => serde_json::Value::from(text.as_str()),
            };
            (name.clone(), value)
        })
        .collect();
    serde_json::Value::Object(map).to_string()
}
