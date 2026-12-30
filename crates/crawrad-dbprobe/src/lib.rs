//! Database schema probe for discovering table columns out-of-process.

#![forbid(unsafe_code)]

use crawrad_note::note;

#[note("sample")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sample {
    /// The columns, in the table's order.
    pub columns: Vec<String>,
    /// The declared data types for each column ("INTEGER", "REAL", etc.).
    pub kinds: Vec<String>,
    /// The first rows, each cell already turned into the text the grid shows (None for NULL).
    pub rows: Vec<Vec<Option<String>>>,
    /// How many rows the whole table has.
    pub total: u64,
}

#[note("max-sample-rows")]
pub const MAX_SAMPLE_ROWS: usize = 50;

/// A table's schema: each column's name, kind name and nullability.
///
/// The kind is the same vocabulary [`kind_name`] prints on the sample path, so
/// the IDE reads one set of names however it asked. It crosses as a **string**
/// on purpose: this program is a separate executable beside the IDE and does
/// not share the IDE's types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schema {
    /// Column names, in the table's order.
    pub columns: Vec<String>,
    /// Each column's kind name, parallel to `columns`.
    pub kinds: Vec<String>,
    /// Whether each column admits NULL, parallel to `columns`.
    pub nullable: Vec<bool>,
}

/// Reads every table and column of the database at `url` into a
/// [`SchemaSnapshot`](portadb_core::schema_snapshot::SchemaSnapshot).
#[note("snapshot")]
pub fn snapshot(url: &str) -> Result<portadb_core::schema_snapshot::SchemaSnapshot, String> {
    check_url(url)?;
    let options = portadb::ConnectOptions::new(url);
    let dialect = dialect_from_url(url);
    block_on(async {
        let engine = portadb::Engine::connect(&options)
            .await
            .map_err(|e| e.to_string())?;
        let tables = portadb::SchemaInspector::inspect_tables(&engine)
            .await
            .map_err(|e| e.to_string())?;
        let mut out = portadb_core::schema_snapshot::SchemaSnapshot::new(dialect);
        for table in tables {
            let schema = portadb::SchemaInspector::inspect_table_schema(&engine, &table)
                .await
                .map_err(|e| e.to_string())?;
            let columns = schema
                .columns()
                .iter()
                .map(|c| portadb_core::schema_snapshot::ColumnSnapshot {
                    name: c.name.clone(),
                    kind: declared(c),
                    nullable: c.nullable,
                })
                .collect();
            out.tables.insert(
                table,
                portadb_core::schema_snapshot::TableSnapshot { columns },
            );
        }
        Ok(out)
    })
}

/// The rows of `from` that pass `filter`, `limit` of them after `offset`.
fn page_sql(
    from: &str,
    filter: &str,
    dialect: &(dyn portadb::Dialect + Send + Sync),
    limit: usize,
    offset: usize,
) -> String {
    let page = dialect.page(Some(limit), Some(offset), false);
    format!("SELECT * FROM {from}{filter}{page}")
}

fn dialect_from_url(url: &str) -> &'static str {
    let Some((scheme, _)) = url.trim().split_once(':') else {
        return "";
    };
    if scheme.eq_ignore_ascii_case("sqlite") {
        "sqlite"
    } else if scheme.eq_ignore_ascii_case("postgres") || scheme.eq_ignore_ascii_case("postgresql") {
        "postgres"
    } else if scheme.eq_ignore_ascii_case("mysql") || scheme.eq_ignore_ascii_case("mariadb") {
        "mysql"
    } else if scheme.eq_ignore_ascii_case("mssql") || scheme.eq_ignore_ascii_case("sqlserver") {
        "mssql"
    } else if scheme.eq_ignore_ascii_case("firebird") {
        "firebird"
    } else {
        ""
    }
}

#[note("columns")]
pub fn columns(url: &str, table: &str) -> Result<Schema, String> {
    check_target(url, table)?;
    let options = portadb::ConnectOptions::new(url);
    block_on(async {
        let engine = portadb::Engine::connect(&options)
            .await
            .map_err(|e| e.to_string())?;
        let schema = portadb::SchemaInspector::inspect_table_schema(&engine, table)
            .await
            .map_err(|e| e.to_string())?;
        if schema.columns().is_empty() {
            return Err(format!("no table named '{table}'"));
        }
        Ok(Schema {
            columns: schema.columns().iter().map(|c| c.name.clone()).collect(),
            kinds: schema
                .columns()
                .iter()
                .map(|c| kind_name(c.data_type).to_string())
                .collect(),
            nullable: schema.columns().iter().map(|c| c.nullable).collect(),
        })
    })
}

#[note("sample-rows")]
pub fn sample(url: &str, table: &str, limit: usize) -> Result<Sample, String> {
    check_target(url, table)?;
    let limit = limit.clamp(1, MAX_SAMPLE_ROWS);
    let options = portadb::ConnectOptions::new(url);
    block_on(async {
        let engine = portadb::Engine::connect(&options)
            .await
            .map_err(|e| e.to_string())?;
        let schema = portadb::SchemaInspector::inspect_table_schema(&engine, table)
            .await
            .map_err(|e| e.to_string())?;
        if schema.columns().is_empty() {
            return Err(format!("no table named '{table}'"));
        }
        let columns: Vec<String> = schema.columns().iter().map(|c| c.name.clone()).collect();
        let kinds: Vec<String> = schema
            .columns()
            .iter()
            .map(|c| kind_name(c.data_type).to_string())
            .collect();
        let quoted = engine.dialect().quote_identifier(table);
        let query_rows = engine
            .query(
                &page_sql(&quoted, "", engine.dialect(), limit, 0),
                &portadb::params![],
            )
            .await
            .map_err(|e| e.to_string())?;
        let rows = query_rows
            .iter()
            .map(|row| row.values().iter().map(cell_text).collect())
            .collect();
        let count_rows = engine
            .query(
                &format!("SELECT COUNT(*) AS n FROM {quoted}"),
                &portadb::params![],
            )
            .await
            .map_err(|e| e.to_string())?;
        let total = first_count(&count_rows);
        Ok(Sample {
            columns,
            kinds,
            rows,
            total,
        })
    })
}

/// The first rows of a query (a Dataset's `sql`, Grid on Dataset).
///
/// The query is wrapped as a subquery, so the probe only ever reads: the
/// limit and the count are put around it, not spliced into it.
#[note("sample-sql")]
pub fn sample_sql(url: &str, sql: &str, limit: usize) -> Result<Sample, String> {
    let sql = sql.trim().trim_end_matches(';').trim();
    check_target(url, sql).map_err(|e| e.replace("table name", "SQL"))?;
    let limit = limit.clamp(1, MAX_SAMPLE_ROWS);
    let options = portadb::ConnectOptions::new(url);
    block_on(async {
        let engine = portadb::Engine::connect(&options)
            .await
            .map_err(|e| e.to_string())?;
        let from = format!("({sql}) AS crawrad_sample");
        let query_rows = engine
            .query(
                &page_sql(&from, "", engine.dialect(), limit, 0),
                &portadb::params![],
            )
            .await
            .map_err(|e| e.to_string())?;
        let columns: Vec<String> = query_rows
            .first()
            .map(|row| row.columns().to_vec())
            .unwrap_or_default();
        // A query has no declared types: the first row's values say them.
        let kinds: Vec<String> = query_rows
            .first()
            .map(|row| {
                row.values()
                    .iter()
                    .map(|v| value_kind(v).to_string())
                    .collect()
            })
            .unwrap_or_default();
        let rows = query_rows
            .iter()
            .map(|row| row.values().iter().map(cell_text).collect())
            .collect();
        let count_rows = engine
            .query(
                &format!("SELECT COUNT(*) AS n FROM {from}"),
                &portadb::params![],
            )
            .await
            .map_err(|e| e.to_string())?;
        let total = first_count(&count_rows);
        Ok(Sample {
            columns,
            kinds,
            rows,
            total,
        })
    })
}

fn value_kind(v: &portadb::Value) -> &'static str {
    match v {
        portadb::Value::Integer(_) => "INTEGER",
        portadb::Value::Real(_) => "REAL",
        portadb::Value::Blob(_) => "BLOB",
        portadb::Value::Boolean(_) => "BOOLEAN",
        portadb::Value::Text(_) | portadb::Value::Null => "TEXT",
    }
}

/// The type a snapshot keeps: the database's own word for it, or the kind when it has none.
fn declared(column: &portadb::ColumnDef) -> String {
    if column.declared.is_empty() {
        kind_name(column.data_type).to_string()
    } else {
        column.declared.clone()
    }
}

#[note("kind-name")]
pub fn kind_name(kind: portadb::DataType) -> &'static str {
    match kind {
        portadb::DataType::Integer => "INTEGER",
        portadb::DataType::Real => "REAL",
        portadb::DataType::Text => "TEXT",
        portadb::DataType::Blob => "BLOB",
        portadb::DataType::Boolean => "BOOLEAN",
    }
}

#[note("answer")]
pub fn answer(args: &[String]) -> (i32, String) {
    let mut url: Option<String> = None;
    let mut table: Option<String> = None;
    let mut sql: Option<String> = None;
    let mut rows: Option<usize> = None;
    let mut want_snapshot = false;
    let mut want_page = false;
    let mut limit: Option<usize> = None;
    let mut offset: Option<usize> = None;
    let mut filters_json: Option<String> = None;
    let mut apply_json: Option<String> = None;
    let mut want_run = false;
    let mut params_json: Option<String> = None;
    let mut confirm = false;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--url" {
            if i + 1 < args.len() {
                url = Some(args[i + 1].clone());
                i += 2;
                continue;
            }
        } else if let Some(val) = args[i].strip_prefix("--url=") {
            url = Some(val.to_string());
            i += 1;
            continue;
        } else if args[i] == "--table" {
            if i + 1 < args.len() {
                table = Some(args[i + 1].clone());
                i += 2;
                continue;
            }
        } else if let Some(val) = args[i].strip_prefix("--table=") {
            table = Some(val.to_string());
            i += 1;
            continue;
        } else if args[i] == "--snapshot" {
            want_snapshot = true;
            i += 1;
            continue;
        } else if args[i] == "--page" {
            want_page = true;
            i += 1;
            continue;
        } else if args[i] == "--run" {
            want_run = true;
            i += 1;
            continue;
        } else if args[i] == "--confirm" {
            confirm = true;
            i += 1;
            continue;
        } else if args[i] == "--sql" {
            if i + 1 < args.len() {
                sql = Some(args[i + 1].clone());
                i += 2;
                continue;
            }
        } else if let Some(val) = args[i].strip_prefix("--sql=") {
            sql = Some(val.to_string());
            i += 1;
            continue;
        } else if args[i] == "--filters" {
            if i + 1 < args.len() {
                filters_json = Some(args[i + 1].clone());
                i += 2;
                continue;
            }
        } else if let Some(val) = args[i].strip_prefix("--filters=") {
            filters_json = Some(val.to_string());
            i += 1;
            continue;
        } else if args[i] == "--apply" {
            if i + 1 < args.len() {
                apply_json = Some(args[i + 1].clone());
                i += 2;
                continue;
            }
        } else if let Some(val) = args[i].strip_prefix("--apply=") {
            apply_json = Some(val.to_string());
            i += 1;
            continue;
        } else if args[i] == "--params" {
            if i + 1 < args.len() {
                params_json = Some(args[i + 1].clone());
                i += 2;
                continue;
            }
        } else if let Some(val) = args[i].strip_prefix("--params=") {
            params_json = Some(val.to_string());
            i += 1;
            continue;
        } else if args[i] == "--limit" {
            if i + 1 < args.len() {
                match args[i + 1].parse::<usize>() {
                    Ok(n) => {
                        limit = Some(n);
                        i += 2;
                        continue;
                    }
                    Err(_) => {
                        return (
                            1,
                            serde_json::json!({ "error": "--limit needs a number" }).to_string(),
                        );
                    }
                }
            } else {
                return (
                    1,
                    serde_json::json!({ "error": "--limit needs a number" }).to_string(),
                );
            }
        } else if let Some(val) = args[i].strip_prefix("--limit=") {
            match val.parse::<usize>() {
                Ok(n) => {
                    limit = Some(n);
                    i += 1;
                    continue;
                }
                Err(_) => {
                    return (
                        1,
                        serde_json::json!({ "error": "--limit needs a number" }).to_string(),
                    );
                }
            }
        } else if args[i] == "--offset" {
            if i + 1 < args.len() {
                match args[i + 1].parse::<usize>() {
                    Ok(n) => {
                        offset = Some(n);
                        i += 2;
                        continue;
                    }
                    Err(_) => {
                        return (
                            1,
                            serde_json::json!({ "error": "--offset needs a number" }).to_string(),
                        );
                    }
                }
            } else {
                return (
                    1,
                    serde_json::json!({ "error": "--offset needs a number" }).to_string(),
                );
            }
        } else if let Some(val) = args[i].strip_prefix("--offset=") {
            match val.parse::<usize>() {
                Ok(n) => {
                    offset = Some(n);
                    i += 1;
                    continue;
                }
                Err(_) => {
                    return (
                        1,
                        serde_json::json!({ "error": "--offset needs a number" }).to_string(),
                    );
                }
            }
        } else if args[i] == "--rows" {
            if i + 1 < args.len() {
                match args[i + 1].parse::<usize>() {
                    Ok(n) => {
                        rows = Some(n);
                        i += 2;
                        continue;
                    }
                    Err(_) => {
                        let err_json =
                            serde_json::json!({ "error": "--rows needs a number" }).to_string();
                        return (1, err_json);
                    }
                }
            } else {
                let err_json = serde_json::json!({ "error": "--rows needs a number" }).to_string();
                return (1, err_json);
            }
        } else if let Some(val) = args[i].strip_prefix("--rows=") {
            match val.parse::<usize>() {
                Ok(n) => {
                    rows = Some(n);
                    i += 1;
                    continue;
                }
                Err(_) => {
                    let err_json =
                        serde_json::json!({ "error": "--rows needs a number" }).to_string();
                    return (1, err_json);
                }
            }
        }
        i += 1;
    }

    let Some(url) = url else {
        let err_json = serde_json::json!({ "error": "missing --url parameter" }).to_string();
        return (1, err_json);
    };
    if want_snapshot {
        return match snapshot_json(&url) {
            Ok(json) => (0, json),
            Err(err) => (1, serde_json::json!({ "error": err }).to_string()),
        };
    }
    if let Some(apply) = apply_json {
        return match apply_changes(&url, &apply) {
            Ok(applied) => (0, serde_json::json!({ "applied": applied }).to_string()),
            Err(err) => (1, serde_json::json!({ "error": err }).to_string()),
        };
    }
    if want_run {
        let Some(sql) = sql else {
            let err_json = serde_json::json!({ "error": "missing --sql parameter" }).to_string();
            return (1, err_json);
        };
        return match run_sql(&url, &sql, params_json.as_deref(), confirm) {
            Ok(json) => (0, json),
            Err(err) => (1, serde_json::json!({ "error": err }).to_string()),
        };
    }
    if want_page {
        let Some(table) = table else {
            let err_json = serde_json::json!({ "error": "missing --table parameter" }).to_string();
            return (1, err_json);
        };
        return match page(&url, &table, limit, offset, filters_json.as_deref()) {
            Ok(p) => (
                0,
                serde_json::json!({
                    "columns": p.columns,
                    "kinds": p.kinds,
                    "key": p.key,
                    "rows": p.rows,
                    "total": p.total,
                })
                .to_string(),
            ),
            Err(err) => (1, serde_json::json!({ "error": err }).to_string()),
        };
    }
    if let Some(sql) = sql {
        let answer = sample_sql(&url, &sql, rows.unwrap_or(MAX_SAMPLE_ROWS));
        return match answer {
            Ok(s) => (
                0,
                serde_json::json!({
                    "columns": s.columns,
                    "kinds": s.kinds,
                    "rows": s.rows,
                    "total": s.total,
                })
                .to_string(),
            ),
            Err(err) => (1, serde_json::json!({ "error": err }).to_string()),
        };
    }
    let Some(table) = table else {
        let err_json = serde_json::json!({ "error": "missing --table parameter" }).to_string();
        return (1, err_json);
    };

    if let Some(limit) = rows {
        match sample(&url, &table, limit) {
            Ok(s) => {
                let json = serde_json::json!({
                    "columns": s.columns,
                    "kinds": s.kinds,
                    "rows": s.rows,
                    "total": s.total,
                })
                .to_string();
                (0, json)
            }
            Err(err) => {
                let json = serde_json::json!({ "error": err }).to_string();
                (1, json)
            }
        }
    } else {
        match columns(&url, &table) {
            Ok(schema) => {
                let json = serde_json::json!({
                    "columns": schema.columns,
                    "kinds": schema.kinds,
                    "nullable": schema.nullable,
                })
                .to_string();
                (0, json)
            }
            Err(err) => {
                let json = serde_json::json!({ "error": err }).to_string();
                (1, json)
            }
        }
    }
}

fn check_url(url: &str) -> Result<(), String> {
    if url.trim().is_empty() {
        return Err("URL cannot be empty".to_string());
    }
    // Opening a SQLite file that is not there CREATES it: a probe run at design
    // time must never leave an empty database in the user's project.
    if let Some(path) = sqlite_file(url).filter(|p| !std::path::Path::new(p).exists()) {
        return Err(format!("database file not found: {path}"));
    }
    Ok(())
}

fn check_target(url: &str, table: &str) -> Result<(), String> {
    check_url(url)?;
    if table.trim().is_empty() {
        return Err("table name cannot be empty".to_string());
    }
    Ok(())
}

fn cell_text(v: &portadb::Value) -> Option<String> {
    match v {
        portadb::Value::Null => None,
        portadb::Value::Integer(i) => Some(i.to_string()),
        portadb::Value::Real(r) => Some(format!("{r}")),
        portadb::Value::Boolean(b) => Some(b.to_string()),
        portadb::Value::Blob(b) => Some(format!("({} bytes)", b.len())),
        portadb::Value::Text(s) => {
            if s.chars().count() > 200 {
                let mut out: String = s.chars().take(200).collect();
                out.push('…');
                Some(out)
            } else {
                Some(s.clone())
            }
        }
    }
}

#[note("sqlite-file")]
fn sqlite_file(url: &str) -> Option<&str> {
    let url = url.trim();
    let path = url
        .strip_prefix("sqlite://")
        .or_else(|| url.strip_prefix("sqlite:"))?;
    (!path.is_empty() && path != ":memory:" && !path.starts_with("file:")).then_some(path)
}

/// Maximum number of rows returned by `--page`.
pub const MAX_PAGE_ROWS: usize = 500;

/// Maximum number of rows returned by `--run` for a `SELECT` statement.
pub const MAX_RUN_ROWS: usize = 500;

/// One page of rows from a table, with its primary key columns and filtered total.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// The columns, in the table's order.
    pub columns: Vec<String>,
    /// The declared data types for each column.
    pub kinds: Vec<String>,
    /// The primary key column names, in the table's order.
    pub key: Vec<String>,
    /// The rows for this page, each cell formatted as display text (`None` for NULL).
    pub rows: Vec<Vec<Option<String>>>,
    /// Total rows matching the current filters.
    pub total: u64,
}

/// Reads the database schema into snapshot JSON, including `primary_key` per column.
pub fn snapshot_json(url: &str) -> Result<String, String> {
    check_url(url)?;
    let options = portadb::ConnectOptions::new(url);
    let dialect = dialect_from_url(url);
    block_on(async {
        let engine = portadb::Engine::connect(&options)
            .await
            .map_err(|e| e.to_string())?;
        let tables = portadb::SchemaInspector::inspect_tables(&engine)
            .await
            .map_err(|e| e.to_string())?;
        let mut snap = portadb_core::schema_snapshot::SchemaSnapshot::new(dialect);
        let mut pk_map: std::collections::BTreeMap<String, Vec<bool>> =
            std::collections::BTreeMap::new();
        for table in tables {
            let schema = portadb::SchemaInspector::inspect_table_schema(&engine, &table)
                .await
                .map_err(|e| e.to_string())?;
            let pks: Vec<bool> = schema.columns().iter().map(|c| c.primary_key).collect();
            let columns = schema
                .columns()
                .iter()
                .map(|c| portadb_core::schema_snapshot::ColumnSnapshot {
                    name: c.name.clone(),
                    kind: declared(c),
                    nullable: c.nullable,
                })
                .collect();
            pk_map.insert(table.clone(), pks);
            snap.tables.insert(
                table,
                portadb_core::schema_snapshot::TableSnapshot { columns },
            );
        }
        let mut val = serde_json::to_value(&snap).map_err(|e| e.to_string())?;
        if let Some(tables_obj) = val.get_mut("tables").and_then(|v| v.as_object_mut()) {
            for (table_name, table_val) in tables_obj.iter_mut() {
                if let Some(pks) = pk_map.get(table_name)
                    && let Some(cols_arr) =
                        table_val.get_mut("columns").and_then(|v| v.as_array_mut())
                {
                    for (idx, col_val) in cols_arr.iter_mut().enumerate() {
                        if let Some(obj) = col_val.as_object_mut() {
                            let is_pk = pks.get(idx).copied().unwrap_or(false);
                            obj.insert("primary_key".to_string(), serde_json::Value::Bool(is_pk));
                        }
                    }
                }
            }
        }
        let mut text = serde_json::to_string_pretty(&val).map_err(|e| e.to_string())?;
        text.push('\n');
        Ok(text)
    })
}

#[derive(serde::Deserialize)]
struct FilterInput {
    column: String,
    op: String,
    #[serde(default)]
    value: Option<serde_json::Value>,
}

/// Reads a filtered, paginated slice of `table`.
pub fn page(
    url: &str,
    table: &str,
    limit: Option<usize>,
    offset: Option<usize>,
    filters_json: Option<&str>,
) -> Result<Page, String> {
    check_target(url, table)?;
    let limit = limit.unwrap_or(100).clamp(1, MAX_PAGE_ROWS);
    let offset = offset.unwrap_or(0);
    let filters: Vec<FilterInput> = match filters_json {
        Some(raw) if !raw.trim().is_empty() => {
            serde_json::from_str(raw).map_err(|e| format!("invalid --filters JSON: {e}"))?
        }
        _ => Vec::new(),
    };
    let options = portadb::ConnectOptions::new(url);
    block_on(async {
        let engine = portadb::Engine::connect(&options)
            .await
            .map_err(|e| e.to_string())?;
        let (matched_table, schema) = inspect_verified_table(&engine, table).await?;
        let dialect = engine.dialect();
        let quoted_table = dialect.quote_identifier(&matched_table);

        let mut where_parts = Vec::with_capacity(filters.len());
        let mut params = portadb::NamedParams::new();
        for (idx, filter) in filters.iter().enumerate() {
            let col = find_column(&schema, &filter.column).ok_or_else(|| {
                format!(
                    "unknown column '{}' in table '{matched_table}'",
                    filter.column
                )
            })?;
            let quoted_col = dialect.quote_identifier(&col.name);
            let pname = format!("f{idx}");
            match filter.op.as_str() {
                "is_null" => where_parts.push(format!("{quoted_col} IS NULL")),
                "not_null" => where_parts.push(format!("{quoted_col} IS NOT NULL")),
                "eq" | "ne" | "gt" | "lt" | "contains" | "starts" => {
                    let text = filter_value_text(filter.value.as_ref()).ok_or_else(|| {
                        format!("filter '{}' on '{}' requires a value", filter.op, col.name)
                    })?;
                    match filter.op.as_str() {
                        "eq" => {
                            where_parts.push(format!("{quoted_col} = :{pname}"));
                            params.insert(pname, bind_text_for_column(col, &text));
                        }
                        "ne" => {
                            where_parts.push(format!("{quoted_col} <> :{pname}"));
                            params.insert(pname, bind_text_for_column(col, &text));
                        }
                        "gt" => {
                            where_parts.push(format!("{quoted_col} > :{pname}"));
                            params.insert(pname, bind_text_for_column(col, &text));
                        }
                        "lt" => {
                            where_parts.push(format!("{quoted_col} < :{pname}"));
                            params.insert(pname, bind_text_for_column(col, &text));
                        }
                        "contains" => {
                            where_parts.push(format!("{quoted_col} LIKE :{pname} ESCAPE '!'"));
                            params.insert(
                                pname,
                                portadb::Value::Text(format!("%{}%", escape_like(&text))),
                            );
                        }
                        "starts" => {
                            where_parts.push(format!("{quoted_col} LIKE :{pname} ESCAPE '!'"));
                            params.insert(
                                pname,
                                portadb::Value::Text(format!("{}%", escape_like(&text))),
                            );
                        }
                        _ => {}
                    }
                }
                other => return Err(format!("unsupported filter operator '{other}'")),
            }
        }

        let where_clause = if where_parts.is_empty() {
            String::new()
        } else {
            format!(" WHERE {}", where_parts.join(" AND "))
        };

        let columns: Vec<String> = schema.columns().iter().map(|c| c.name.clone()).collect();
        let kinds: Vec<String> = schema
            .columns()
            .iter()
            .map(|c| kind_name(c.data_type).to_string())
            .collect();
        let key: Vec<String> = schema
            .columns()
            .iter()
            .filter(|c| c.primary_key)
            .map(|c| c.name.clone())
            .collect();

        let data_sql = page_sql(&quoted_table, &where_clause, dialect, limit, offset);
        let query_rows = engine
            .query(&data_sql, &params)
            .await
            .map_err(|e| e.to_string())?;
        let rows = query_rows
            .iter()
            .map(|row| row.values().iter().map(cell_text).collect())
            .collect();

        let count_sql = format!("SELECT COUNT(*) AS n FROM {quoted_table}{where_clause}");
        let count_rows = engine
            .query(&count_sql, &params)
            .await
            .map_err(|e| e.to_string())?;
        let total = first_count(&count_rows);

        Ok(Page {
            columns,
            kinds,
            key,
            rows,
            total,
        })
    })
}

#[derive(serde::Deserialize)]
struct ApplyRequest {
    table: String,
    changes: Vec<ApplyChange>,
}

#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum ApplyChange {
    Update {
        #[serde(default)]
        key: std::collections::BTreeMap<String, serde_json::Value>,
        #[serde(default)]
        set: std::collections::BTreeMap<String, serde_json::Value>,
    },
    Insert {
        #[serde(default)]
        values: std::collections::BTreeMap<String, serde_json::Value>,
    },
    Delete {
        #[serde(default)]
        key: std::collections::BTreeMap<String, serde_json::Value>,
    },
}

/// Applies a batch of updates, inserts, and deletes in a single transaction.
pub fn apply_changes(url: &str, json: &str) -> Result<usize, String> {
    let req: ApplyRequest =
        serde_json::from_str(json).map_err(|e| format!("invalid --apply JSON: {e}"))?;
    check_target(url, &req.table)?;
    let options = portadb::ConnectOptions::new(url);
    block_on(async {
        let engine = portadb::Engine::connect(&options)
            .await
            .map_err(|e| e.to_string())?;
        let (matched_table, schema) = inspect_verified_table(&engine, &req.table).await?;
        let dialect = engine.dialect();
        let quoted_table = dialect.quote_identifier(&matched_table);

        let pk_cols: Vec<&portadb::ColumnDef> =
            schema.columns().iter().filter(|c| c.primary_key).collect();

        // Validate every change against the schema and primary key before starting.
        let mut statements: Vec<(&'static str, String, portadb::NamedParams)> =
            Vec::with_capacity(req.changes.len());
        for (idx, change) in req.changes.iter().enumerate() {
            match change {
                ApplyChange::Update { key, set } => {
                    validate_pk_map(&pk_cols, key, idx, "update")?;
                    if set.is_empty() {
                        return Err(format!("change #{idx} (update) has no columns to set"));
                    }
                    let mut params = portadb::NamedParams::new();
                    let what = format!("change #{idx} (update)");
                    let set_parts = bind_columns(&schema, dialect, set, "s", &what, &mut params)?;
                    let where_parts = bind_columns(&schema, dialect, key, "k", &what, &mut params)?;
                    let sql = format!(
                        "UPDATE {quoted_table} SET {} WHERE {}",
                        equalities(&set_parts, ", "),
                        equalities(&where_parts, " AND ")
                    );
                    statements.push(("update", sql, params));
                }
                ApplyChange::Insert { values } => {
                    if values.is_empty() {
                        return Err(format!("change #{idx} (insert) has no values"));
                    }
                    let mut params = portadb::NamedParams::new();
                    let what = format!("change #{idx} (insert)");
                    let pairs = bind_columns(&schema, dialect, values, "v", &what, &mut params)?;
                    let (names, holders): (Vec<_>, Vec<_>) = pairs.into_iter().unzip();
                    let sql = format!(
                        "INSERT INTO {quoted_table} ({}) VALUES ({})",
                        names.join(", "),
                        holders.join(", ")
                    );
                    statements.push(("insert", sql, params));
                }
                ApplyChange::Delete { key } => {
                    validate_pk_map(&pk_cols, key, idx, "delete")?;
                    let mut params = portadb::NamedParams::new();
                    let what = format!("change #{idx} (delete)");
                    let where_parts = bind_columns(&schema, dialect, key, "k", &what, &mut params)?;
                    let sql = format!(
                        "DELETE FROM {quoted_table} WHERE {}",
                        equalities(&where_parts, " AND ")
                    );
                    statements.push(("delete", sql, params));
                }
            }
        }

        let mut conn = engine.open_connection().await.map_err(|e| e.to_string())?;
        let mut tx = conn.begin().await.map_err(|e| e.to_string())?;
        for (idx, (kind, sql, params)) in statements.iter().enumerate() {
            if let Err(err) = tx.execute(sql, params).await {
                let undo = match tx.rollback().await {
                    Ok(()) => String::new(),
                    Err(e) => format!(" (and the rollback failed: {e})"),
                };
                return Err(format!("change #{idx} ({kind}) failed: {err}{undo}"));
            }
        }
        tx.commit()
            .await
            .map_err(|e| format!("transaction commit failed: {e}"))?;
        Ok(statements.len())
    })
}

/// Runs a parameterized SQL statement, requiring `confirm` for non-SELECT/WITH statements.
pub fn run_sql(
    url: &str,
    sql: &str,
    params_json: Option<&str>,
    confirm: bool,
) -> Result<String, String> {
    check_target(url, sql).map_err(|e| e.replace("table name", "SQL"))?;
    let read_only = is_read_only_sql(sql);
    if !read_only && !confirm {
        return Err("statement is not a SELECT and needs confirmation".to_string());
    }
    let params = parse_named_params(params_json)?;
    let options = portadb::ConnectOptions::new(url);
    block_on(async {
        let engine = portadb::Engine::connect(&options)
            .await
            .map_err(|e| e.to_string())?;
        if read_only {
            let query_rows = engine
                .query(sql, &params)
                .await
                .map_err(|e| e.to_string())?;
            let total = query_rows.len() as u64;
            let truncated = query_rows.len() > MAX_RUN_ROWS;
            let shown = &query_rows[..query_rows.len().min(MAX_RUN_ROWS)];
            let columns: Vec<String> = shown
                .first()
                .map(|row| row.columns().to_vec())
                .unwrap_or_default();
            let kinds: Vec<String> = shown
                .first()
                .map(|row| {
                    row.values()
                        .iter()
                        .map(|v| value_kind(v).to_string())
                        .collect()
                })
                .unwrap_or_default();
            let rows: Vec<Vec<Option<String>>> = shown
                .iter()
                .map(|row| row.values().iter().map(cell_text).collect())
                .collect();
            Ok(serde_json::json!({
                "columns": columns,
                "kinds": kinds,
                "rows": rows,
                "total": total,
                "truncated": truncated,
            })
            .to_string())
        } else {
            let affected = engine
                .execute(sql, &params)
                .await
                .map_err(|e| e.to_string())?;
            Ok(serde_json::json!({ "affected": affected }).to_string())
        }
    })
}

async fn inspect_verified_table(
    engine: &portadb::Engine,
    table: &str,
) -> Result<(String, portadb::TableSchema), String> {
    let tables = portadb::SchemaInspector::inspect_tables(engine)
        .await
        .map_err(|e| e.to_string())?;
    let matched = tables
        .into_iter()
        .find(|t| t.eq_ignore_ascii_case(table))
        .ok_or_else(|| format!("no table named '{table}'"))?;
    let schema = portadb::SchemaInspector::inspect_table_schema(engine, &matched)
        .await
        .map_err(|e| e.to_string())?;
    if schema.columns().is_empty() {
        return Err(format!("no table named '{table}'"));
    }
    Ok((matched, schema))
}

/// Binds each `column -> value` of one change as a parameter named `prefix` + index,
/// answering `(quoted column, :placeholder)` pairs; an unknown column is refused,
/// naming the change (`what`).
fn bind_columns(
    schema: &portadb::TableSchema,
    dialect: &(dyn portadb::Dialect + Send + Sync),
    values: &std::collections::BTreeMap<String, serde_json::Value>,
    prefix: &str,
    what: &str,
    params: &mut portadb::NamedParams,
) -> Result<Vec<(String, String)>, String> {
    let mut pairs = Vec::with_capacity(values.len());
    for (i, (name, value)) in values.iter().enumerate() {
        let col = find_column(schema, name)
            .ok_or_else(|| format!("{what} references unknown column '{name}'"))?;
        let holder = format!("{prefix}{i}");
        params.insert(holder.clone(), json_to_portadb_value(col, value)?);
        pairs.push((dialect.quote_identifier(&col.name), format!(":{holder}")));
    }
    Ok(pairs)
}

/// `a = :x<sep>b = :y` from the pairs [`bind_columns`] answers.
fn equalities(pairs: &[(String, String)], sep: &str) -> String {
    pairs
        .iter()
        .map(|(column, holder)| format!("{column} = {holder}"))
        .collect::<Vec<_>>()
        .join(sep)
}

/// The number a `SELECT COUNT(*)` answered; 0 when it answered none.
fn first_count(rows: &[portadb::Row]) -> u64 {
    rows.first()
        .and_then(|row| row.values().first())
        .and_then(|val| match val {
            portadb::Value::Integer(n) => u64::try_from(*n).ok(),
            _ => None,
        })
        .unwrap_or(0)
}

fn find_column<'a>(schema: &'a portadb::TableSchema, name: &str) -> Option<&'a portadb::ColumnDef> {
    schema
        .columns()
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case(name))
}

fn validate_pk_map(
    pk_cols: &[&portadb::ColumnDef],
    key: &std::collections::BTreeMap<String, serde_json::Value>,
    idx: usize,
    kind: &str,
) -> Result<(), String> {
    if pk_cols.is_empty() {
        return Err(format!(
            "change #{idx} ({kind}) refused: table has no primary key"
        ));
    }
    if key.is_empty() {
        return Err(format!("change #{idx} ({kind}) is missing a key"));
    }
    let all_present = pk_cols
        .iter()
        .all(|pk| key.keys().any(|k| k.eq_ignore_ascii_case(&pk.name)));
    let no_extra = key
        .keys()
        .all(|k| pk_cols.iter().any(|pk| pk.name.eq_ignore_ascii_case(k)));
    if !all_present || !no_extra {
        return Err(format!(
            "change #{idx} ({kind}) key does not match the table's primary key"
        ));
    }
    Ok(())
}

fn filter_value_text(val: Option<&serde_json::Value>) -> Option<String> {
    match val? {
        serde_json::Value::Null => None,
        serde_json::Value::String(s) => Some(s.clone()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        serde_json::Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn escape_like(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '!' | '%' | '_' => {
                out.push('!');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

fn bind_text_for_column(col: &portadb::ColumnDef, text: &str) -> portadb::Value {
    match col.data_type {
        portadb::DataType::Integer => text
            .trim()
            .parse::<i64>()
            .map(portadb::Value::Integer)
            .unwrap_or_else(|_| portadb::Value::Text(text.to_string())),
        portadb::DataType::Real => text
            .trim()
            .parse::<f64>()
            .map(portadb::Value::Real)
            .unwrap_or_else(|_| portadb::Value::Text(text.to_string())),
        portadb::DataType::Boolean => {
            if text.eq_ignore_ascii_case("true") || text == "1" {
                portadb::Value::Boolean(true)
            } else if text.eq_ignore_ascii_case("false") || text == "0" {
                portadb::Value::Boolean(false)
            } else {
                portadb::Value::Text(text.to_string())
            }
        }
        portadb::DataType::Text | portadb::DataType::Blob => portadb::Value::Text(text.to_string()),
    }
}

fn json_to_portadb_value(
    col: &portadb::ColumnDef,
    val: &serde_json::Value,
) -> Result<portadb::Value, String> {
    match val {
        serde_json::Value::Null => Ok(portadb::Value::Null),
        serde_json::Value::String(s) => Ok(bind_text_for_column(col, s)),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(portadb::Value::Integer(i))
            } else if let Some(f) = n.as_f64() {
                Ok(portadb::Value::Real(f))
            } else {
                Ok(portadb::Value::Text(n.to_string()))
            }
        }
        serde_json::Value::Bool(b) => Ok(portadb::Value::Boolean(*b)),
        _ => Err(format!("unsupported value for column '{}'", col.name)),
    }
}

fn parse_named_params(params_json: Option<&str>) -> Result<portadb::NamedParams, String> {
    let mut params = portadb::NamedParams::new();
    let Some(raw) = params_json.filter(|s| !s.trim().is_empty()) else {
        return Ok(params);
    };
    let map: std::collections::BTreeMap<String, serde_json::Value> =
        serde_json::from_str(raw).map_err(|e| format!("invalid --params JSON: {e}"))?;
    for (key, val) in map {
        let pdb_val = match val {
            serde_json::Value::Null => portadb::Value::Null,
            serde_json::Value::Bool(b) => portadb::Value::Boolean(b),
            serde_json::Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    portadb::Value::Integer(i)
                } else if let Some(f) = n.as_f64() {
                    portadb::Value::Real(f)
                } else {
                    portadb::Value::Text(n.to_string())
                }
            }
            serde_json::Value::String(s) => portadb::Value::Text(s),
            _ => return Err(format!("unsupported value for parameter ':{key}'")),
        };
        params.insert(key, pdb_val);
    }
    Ok(params)
}

/// Returns `true` when the first SQL keyword (skipping whitespace and comments)
/// is `SELECT` or `WITH`.
pub fn is_read_only_sql(sql: &str) -> bool {
    let bytes = sql.as_bytes();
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
    let kw = &sql[start..i];
    kw.eq_ignore_ascii_case("SELECT") || kw.eq_ignore_ascii_case("WITH")
}

fn block_on<T, F: std::future::Future<Output = Result<T, String>>>(future: F) -> Result<T, String> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("Failed to create tokio runtime: {e}"))?
        .block_on(future)
}

#[cfg(test)]
#[path = "test/columns/test.rs"]
mod tests;

#[cfg(test)]
#[path = "test/vocabulary/test.rs"]
mod vocabulary_tests;

#[cfg(test)]
#[path = "test/snapshot/test.rs"]
mod snapshot_tests;

#[cfg(test)]
#[path = "test/explorer/test.rs"]
mod explorer_tests;

#[cfg(test)]
#[path = "test/live/test.rs"]
mod live_tests;

/// The bound controls of a program, on the drivers this crate has.
#[cfg(test)]
#[path = "test/bound/test.rs"]
mod bound_test;
