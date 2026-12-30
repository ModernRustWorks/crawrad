//! Agent-facing `data.*` MCP operations backed by [`DataExplorer`].
//!
//! Every operation runs synchronously on the calling thread and updates the
//! same tab/tree state that the panel's background worker uses, so the Data
//! Explorer UI reflects agent actions on its next paint.

use std::collections::BTreeMap;

use crawrad_data_explorer::{
    Change, ConnectForm, ConnectKind, ConnectionEntry, ConnectionOrigin, Filter, FilterOp,
    MessageLine, Page,
};
use serde_json::{Value, json};

use crate::data_explorer::DataExplorer;

/// All `data.*` MCP tool names in catalogue order.
pub const TOOLS: [&str; 14] = [
    "data.connections",
    "data.tree",
    "data.open_table",
    "data.read",
    "data.edit",
    "data.insert",
    "data.delete",
    "data.pending",
    "data.save",
    "data.discard",
    "data.query",
    "data.open_query",
    "data.connect",
    "data.remove_connection",
];

/// What one `data.*` tool answers: its JSON, or the refusal it teaches.
pub type Answer = Result<Value, String>;

/// UI side effects requested after a `data.*` tool finishes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Effect {
    pub show_grid: bool,
    pub repaint: bool,
}

/// Executes one `data.*` tool against `explorer`.
///
/// Returns `None` when `name` is not one of [`TOOLS`].
pub fn run(
    explorer: &mut DataExplorer,
    project: Option<(Option<&crawrad_ir::Document>, Option<&std::path::Path>)>,
    name: &str,
    args: &Value,
) -> Option<(Answer, Effect)> {
    if !TOOLS.contains(&name) {
        return None;
    }
    // The connections an agent names are the project's as it stands now.
    if let Some((doc, dir)) = project {
        explorer.refresh_connections(doc, dir);
    }
    let outcome = match name {
        "data.connections" => (Ok(list_connections(explorer)), Effect::default()),
        "data.tree" => (tree(explorer, args), Effect::default()),
        "data.open_table" => match open_table(explorer, args) {
            Ok(v) => (
                Ok(v),
                Effect {
                    show_grid: true,
                    repaint: true,
                },
            ),
            Err(e) => (Err(e), Effect::default()),
        },
        "data.read" => (read_table(explorer, args), Effect::default()),
        "data.edit" => mutate_tab(explorer, args, edit_table),
        "data.insert" => mutate_tab(explorer, args, insert_table),
        "data.delete" => mutate_tab(explorer, args, delete_table),
        "data.pending" => (pending(explorer, args), Effect::default()),
        "data.save" => mutate_tab(explorer, args, save_table),
        "data.discard" => mutate_tab(explorer, args, discard_table),
        "data.query" => (query(explorer, args), Effect::default()),
        "data.connect" => (connect(explorer, args), Effect::default()),
        "data.remove_connection" => (remove_connection(explorer, args), Effect::default()),
        "data.open_query" => {
            let (answer, opened) = open_query(explorer, args);
            let fx = Effect {
                show_grid: opened,
                repaint: opened,
            };
            (answer, fx)
        }
        _ => return None,
    };
    Some(outcome)
}

fn mutate_tab(
    explorer: &mut DataExplorer,
    args: &Value,
    op: fn(&mut DataExplorer, &Value) -> Result<Value, String>,
) -> (Result<Value, String>, Effect) {
    match op(explorer, args) {
        Ok(v) => (
            Ok(v),
            Effect {
                show_grid: false,
                repaint: true,
            },
        ),
        Err(e) => (Err(e), Effect::default()),
    }
}

/// Strips `user:password@` and the query (`?password=…` is a credential too)
/// from a URL, so credentials never reach an agent.
fn strip_url_credentials(raw: &str) -> String {
    let Some((scheme, rest)) = raw.split_once("://") else {
        return raw.to_string();
    };
    let rest = rest.split(['?', '#']).next().unwrap_or(rest);
    let (authority, path_part) = match rest.split_once('/') {
        Some((a, p)) => (a, Some(p)),
        None => (rest, None),
    };
    let host = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    match path_part {
        Some(p) => format!("{scheme}://{host}/{p}"),
        None => format!("{scheme}://{host}"),
    }
}

fn connection_kind(url: &str) -> &str {
    if url.starts_with("sqlite") {
        "sqlite"
    } else if url.starts_with("postgres") {
        "postgres"
    } else if url.starts_with("mysql") {
        "mysql"
    } else if url.starts_with("mssql") || url.starts_with("sqlserver") {
        "mssql"
    } else {
        url.split_once("://").map_or("unknown", |(s, _)| s)
    }
}

fn connection_target(url: &str) -> String {
    if url.starts_with("sqlite") {
        let rest = url
            .strip_prefix("sqlite://")
            .or_else(|| url.strip_prefix("sqlite:"))
            .unwrap_or(url);
        let without_query = rest.split(['?', '#']).next().unwrap_or(rest);
        if without_query == ":memory:" || without_query.starts_with("file::memory:") {
            return ":memory:".to_string();
        }
        return without_query
            .rsplit(['/', '\\'])
            .find(|s| !s.is_empty())
            .unwrap_or(without_query)
            .to_string();
    }
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let without_query = rest.split(['?', '#']).next().unwrap_or(rest);
    let (authority, path) = match without_query.split_once('/') {
        Some((a, p)) => (a, Some(p)),
        None => (without_query, None),
    };
    let host = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    match path {
        Some(p) if !p.is_empty() => format!("{host}/{p}"),
        _ => host.to_string(),
    }
}

fn safe_connection_name(entry: &ConnectionEntry) -> String {
    if entry.name.contains("://") {
        strip_url_credentials(&entry.name)
    } else {
        entry.name.clone()
    }
}

fn list_connections(explorer: &DataExplorer) -> Value {
    let items: Vec<Value> = explorer
        .connections()
        .iter()
        .map(|c| {
            let origin = match c.origin {
                ConnectionOrigin::Form => "form",
                ConnectionOrigin::Saved => "saved",
                ConnectionOrigin::Added => "added",
            };
            json!({
                "name": safe_connection_name(c),
                "kind": connection_kind(&c.url),
                "target": connection_target(&c.url),
                "origin": origin,
            })
        })
        .collect();
    Value::Array(items)
}

fn resolve_connection(explorer: &DataExplorer, args: &Value) -> Result<(String, String), String> {
    let known: Vec<String> = explorer
        .connections()
        .iter()
        .map(safe_connection_name)
        .collect();
    let asked = args["connection"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            if known.is_empty() {
                "`connection` is required; no database connections are configured".to_string()
            } else {
                format!(
                    "`connection` is required. Known connections: {}. Call data.connections for details.",
                    known.join(", ")
                )
            }
        })?;

    if let Some(entry) = explorer
        .connections()
        .iter()
        .find(|c| c.name == asked || safe_connection_name(c) == asked)
    {
        return Ok((safe_connection_name(entry), entry.url.clone()));
    }

    if known.is_empty() {
        Err(format!(
            "Unknown connection '{asked}'. No database connections are configured."
        ))
    } else {
        Err(format!(
            "Unknown connection '{asked}'. Known connections: {}. Call data.connections for details.",
            known.join(", ")
        ))
    }
}

fn required_table<'a>(
    args: &'a Value,
    explorer: &DataExplorer,
    url: &str,
) -> Result<&'a str, String> {
    let table = args["table"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            if let Some(tree) = explorer.tree(url) {
                let names: Vec<&str> = tree.tables.iter().map(|t| t.name.as_str()).collect();
                format!("`table` is required. Known tables: {}.", names.join(", "))
            } else {
                "`table` is required. Call data.tree to list tables.".to_string()
            }
        })?;
    Ok(table)
}

fn check_known_table(
    explorer: &DataExplorer,
    conn_name: &str,
    url: &str,
    table: &str,
) -> Result<(), String> {
    let Some(tree) = explorer.tree(url) else {
        return Ok(());
    };
    if tree.tables.iter().any(|t| t.name == table) {
        return Ok(());
    }
    let names: Vec<&str> = tree.tables.iter().map(|t| t.name.as_str()).collect();
    Err(format!(
        "Unknown table '{table}' on connection '{conn_name}'. Known tables: {}.",
        names.join(", ")
    ))
}

fn enrich_table_error(
    explorer: &mut DataExplorer,
    conn_name: &str,
    url: &str,
    table: &str,
    err: String,
) -> String {
    if explorer.tree(url).is_none() {
        let _ = explorer.ensure_tree_blocking(url);
    }
    if let Err(table_err) = check_known_table(explorer, conn_name, url, table) {
        return table_err;
    }
    err
}

fn tree(explorer: &mut DataExplorer, args: &Value) -> Result<Value, String> {
    let (conn_name, url) = resolve_connection(explorer, args)?;
    let tree = explorer.ensure_tree_blocking(&url)?;
    let tables: Vec<Value> = tree
        .tables
        .iter()
        .map(|t| {
            let columns: Vec<Value> = t
                .columns
                .iter()
                .map(|c| {
                    json!({
                        "name": c.name,
                        "type": c.kind,
                        "nullable": c.nullable,
                        "pk": c.pk,
                    })
                })
                .collect();
            json!({
                "name": t.name,
                "columns": columns,
            })
        })
        .collect();
    Ok(json!({
        "connection": conn_name,
        "dialect": tree.dialect,
        "tables": tables,
    }))
}

fn page_json(page: &Page) -> Value {
    json!({
        "columns": page.columns,
        "key": page.key,
        "rows": page.rows,
        "total": page.total,
    })
}

fn open_table(explorer: &mut DataExplorer, args: &Value) -> Result<Value, String> {
    let (conn_name, url) = resolve_connection(explorer, args)?;
    let table = required_table(args, explorer, &url)?.to_string();
    check_known_table(explorer, &conn_name, &url, &table)?;
    let page = explorer
        .open_table_blocking(&url, &table)
        .map_err(|e| enrich_table_error(explorer, &conn_name, &url, &table, e))?;
    Ok(page_json(&page))
}

fn parse_filter_op(op: &str) -> Result<FilterOp, String> {
    match op.trim().to_ascii_lowercase().as_str() {
        "eq" | "=" => Ok(FilterOp::Eq),
        "ne" | "!=" | "<>" => Ok(FilterOp::Ne),
        "contains" => Ok(FilterOp::Contains),
        "starts" | "starts_with" => Ok(FilterOp::Starts),
        "gt" | ">" => Ok(FilterOp::Gt),
        "lt" | "<" => Ok(FilterOp::Lt),
        "is_null" => Ok(FilterOp::IsNull),
        "not_null" => Ok(FilterOp::NotNull),
        other => Err(format!(
            "Unknown filter op '{other}'. Valid ops: eq, ne, contains, starts, gt, lt, is_null, not_null."
        )),
    }
}

fn parse_filters(args: &Value) -> Result<Vec<Filter>, String> {
    let Some(raw) = args.get("filters") else {
        return Ok(Vec::new());
    };
    if raw.is_null() {
        return Ok(Vec::new());
    }
    let arr = raw
        .as_array()
        .ok_or_else(|| "`filters` must be an array of {column, op, value}".to_string())?;
    let mut filters = Vec::with_capacity(arr.len());
    for item in arr {
        let column = item["column"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "Each filter requires a non-empty `column` string".to_string())?;
        let op_str = item["op"]
            .as_str()
            .ok_or_else(|| "Each filter requires an `op` string".to_string())?;
        let op = parse_filter_op(op_str)?;
        let value = match item.get("value") {
            None | Some(Value::Null) => String::new(),
            Some(Value::String(s)) => s.clone(),
            Some(v) => v.to_string(),
        };
        filters.push(Filter::new(column, op, value));
    }
    Ok(filters)
}

fn read_table(explorer: &mut DataExplorer, args: &Value) -> Result<Value, String> {
    let (conn_name, url) = resolve_connection(explorer, args)?;
    let table = required_table(args, explorer, &url)?.to_string();
    check_known_table(explorer, &conn_name, &url, &table)?;
    let filters = parse_filters(args)?;
    let limit = match args.get("limit") {
        None | Some(Value::Null) => 100usize,
        Some(v) => {
            let n = v
                .as_u64()
                .ok_or_else(|| "`limit` must be a positive integer <= 500".to_string())?;
            if n == 0 || n > 500 {
                return Err(format!("`limit` must be between 1 and 500 (got {n})"));
            }
            n as usize
        }
    };
    let offset = match args.get("offset") {
        None | Some(Value::Null) => 0usize,
        Some(v) => v
            .as_u64()
            .ok_or_else(|| "`offset` must be a non-negative integer".to_string())?
            as usize,
    };
    let page = explorer
        .read_table_blocking(&url, &table, filters, limit, offset)
        .map_err(|e| enrich_table_error(explorer, &conn_name, &url, &table, e))?;
    Ok(page_json(&page))
}

fn scalar_to_string(val: &Value, field: &str) -> Result<String, String> {
    match val {
        Value::String(s) => Ok(s.clone()),
        Value::Number(n) => Ok(n.to_string()),
        Value::Bool(b) => Ok(b.to_string()),
        Value::Null => Err(format!("`{field}` cannot contain null")),
        _ => Err(format!(
            "`{field}` values must be scalar (string, number, or boolean)"
        )),
    }
}

fn scalar_to_opt_string(val: &Value, field: &str) -> Result<Option<String>, String> {
    match val {
        Value::Null => Ok(None),
        other => scalar_to_string(other, field).map(Some),
    }
}

fn parse_key_map(args: &Value) -> Result<BTreeMap<String, String>, String> {
    let obj = args["key"]
        .as_object()
        .filter(|m| !m.is_empty())
        .ok_or_else(|| "`key` is required as a non-empty {column: value} object".to_string())?;
    let mut map = BTreeMap::new();
    for (k, v) in obj {
        map.insert(k.clone(), scalar_to_string(v, "key")?);
    }
    Ok(map)
}

fn parse_value_map(args: &Value, field: &str) -> Result<BTreeMap<String, Option<String>>, String> {
    let obj = args[field]
        .as_object()
        .filter(|m| !m.is_empty())
        .ok_or_else(|| format!("`{field}` is required as a non-empty {{column: value}} object"))?;
    let mut map = BTreeMap::new();
    for (k, v) in obj {
        map.insert(k.clone(), scalar_to_opt_string(v, field)?);
    }
    Ok(map)
}

fn pending_json(changes: &[Change]) -> Value {
    let items: Vec<Value> = changes
        .iter()
        .map(|c| match c {
            Change::Update { key, set } => json!({ "kind": "update", "key": key, "set": set }),
            Change::Insert { values } => json!({ "kind": "insert", "values": values }),
            Change::Delete { key } => json!({ "kind": "delete", "key": key }),
        })
        .collect();
    Value::Array(items)
}

fn ensure_tab_open(
    explorer: &mut DataExplorer,
    conn_name: &str,
    url: &str,
    table: &str,
) -> Result<(), String> {
    check_known_table(explorer, conn_name, url, table)?;
    if explorer.tab(url, table).is_none() {
        explorer
            .open_table_blocking(url, table)
            .map_err(|e| enrich_table_error(explorer, conn_name, url, table, e))?;
    }
    Ok(())
}

fn edit_table(explorer: &mut DataExplorer, args: &Value) -> Result<Value, String> {
    let (conn_name, url) = resolve_connection(explorer, args)?;
    let table = required_table(args, explorer, &url)?.to_string();
    let key = parse_key_map(args)?;
    let set = parse_value_map(args, "set")?;
    ensure_tab_open(explorer, &conn_name, &url, &table)?;
    let tab = explorer
        .tab_mut(&url, &table)
        .ok_or_else(|| format!("Tab for '{table}' is not open"))?;
    tab.check_values(&set)?;
    tab.edit_by_key(key, set);
    Ok(json!({
        "pending_count": tab.pending_count(),
        "pending": pending_json(&tab.pending),
    }))
}

fn insert_table(explorer: &mut DataExplorer, args: &Value) -> Result<Value, String> {
    let (conn_name, url) = resolve_connection(explorer, args)?;
    let table = required_table(args, explorer, &url)?.to_string();
    let values = parse_value_map(args, "values")?;
    ensure_tab_open(explorer, &conn_name, &url, &table)?;
    let tab = explorer
        .tab_mut(&url, &table)
        .ok_or_else(|| format!("Tab for '{table}' is not open"))?;
    tab.check_values(&values)?;
    tab.insert(values);
    Ok(json!({
        "pending_count": tab.pending_count(),
        "pending": pending_json(&tab.pending),
    }))
}

fn delete_table(explorer: &mut DataExplorer, args: &Value) -> Result<Value, String> {
    let (conn_name, url) = resolve_connection(explorer, args)?;
    let table = required_table(args, explorer, &url)?.to_string();
    let key = parse_key_map(args)?;
    ensure_tab_open(explorer, &conn_name, &url, &table)?;
    let tab = explorer
        .tab_mut(&url, &table)
        .ok_or_else(|| format!("Tab for '{table}' is not open"))?;
    tab.delete_by_key(key);
    Ok(json!({
        "pending_count": tab.pending_count(),
        "pending": pending_json(&tab.pending),
    }))
}

fn pending(explorer: &DataExplorer, args: &Value) -> Result<Value, String> {
    let (conn_name, url) = resolve_connection(explorer, args)?;
    let table = required_table(args, explorer, &url)?;
    check_known_table(explorer, &conn_name, &url, table)?;
    let changes = explorer
        .tab(&url, table)
        .map(|t| t.pending.as_slice())
        .unwrap_or(&[]);
    Ok(json!({
        "pending_count": changes.len(),
        "pending": pending_json(changes),
    }))
}

fn save_table(explorer: &mut DataExplorer, args: &Value) -> Result<Value, String> {
    let (conn_name, url) = resolve_connection(explorer, args)?;
    let table = required_table(args, explorer, &url)?.to_string();
    check_known_table(explorer, &conn_name, &url, &table)?;
    let applied = explorer.save_tab_blocking(&url, &table)?;
    Ok(json!({ "applied": applied }))
}

fn discard_table(explorer: &mut DataExplorer, args: &Value) -> Result<Value, String> {
    let (conn_name, url) = resolve_connection(explorer, args)?;
    let table = required_table(args, explorer, &url)?.to_string();
    check_known_table(explorer, &conn_name, &url, &table)?;
    let discarded = explorer.discard_tab(&url, &table);
    Ok(json!({
        "discarded": discarded,
        "pending_count": 0,
    }))
}

fn parse_query_args(args: &Value) -> Result<(&str, BTreeMap<String, String>, bool), String> {
    let sql = args["sql"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "`sql` is required as a non-empty SQL string".to_string())?;
    let mut params = BTreeMap::new();
    if let Some(obj) = args.get("params").and_then(Value::as_object) {
        for (k, v) in obj {
            params.insert(k.clone(), scalar_to_string(v, "params")?);
        }
    }
    let confirm = args["confirm"].as_bool().unwrap_or(false);
    Ok((sql, params, confirm))
}

fn query_result_json(res: &crawrad_data_explorer::QueryResult, output: &str) -> Value {
    json!({
        "columns": res.columns,
        "kinds": res.kinds,
        "rows": res.rows,
        "total": res.total,
        "truncated": res.truncated,
        "affected": res.affected,
        "output": output,
    })
}

fn query(explorer: &mut DataExplorer, args: &Value) -> Result<Value, String> {
    let (_, url) = resolve_connection(explorer, args)?;
    let (sql, params, confirm) = parse_query_args(args)?;
    let (run, output) = explorer.run_query_blocking(&url, sql, params, confirm)?;
    let res = run?;
    Ok(query_result_json(&res, &output))
}

/// The answer, and whether a query tab was opened: a database error opens
/// one too, its message in the tab's Output; a refusal opens none.
fn open_query(explorer: &mut DataExplorer, args: &Value) -> (Result<Value, String>, bool) {
    let refused = |err| (Err(err), false);
    let url = match resolve_connection(explorer, args) {
        Ok((_, url)) => url,
        Err(err) => return refused(err),
    };
    let (sql, params, confirm) = match parse_query_args(args) {
        Ok(found) => found,
        Err(err) => return refused(err),
    };
    let run = match explorer.run_query_blocking(&url, sql, params.clone(), confirm) {
        Ok((run, _)) => run,
        Err(err) => return refused(err),
    };
    let (tab, output) = explorer.open_query_with_result(&url, sql, params, run.clone());
    let answer = run
        .map_err(|err| format!("{err} (shown in {tab}'s Output)"))
        .map(|res| {
            let mut out = query_result_json(&res, &output);
            if let Some(obj) = out.as_object_mut() {
                obj.insert("tab".to_string(), json!(tab));
            }
            out
        });
    (answer, true)
}

fn optional_text(args: &Value, field: &str) -> Result<String, String> {
    match args.get(field) {
        None | Some(Value::Null) => Ok(String::new()),
        Some(v) => scalar_to_string(v, field),
    }
}

fn message_lines(lines: &[MessageLine]) -> Vec<String> {
    lines.iter().map(MessageLine::format_line).collect()
}

/// `data.connect`: the Connect dialog without the dialog. The password is
/// read from `args` and never appears in the answer.
fn connect(explorer: &mut DataExplorer, args: &Value) -> Result<Value, String> {
    let kind = args
        .get("kind")
        .and_then(Value::as_str)
        .ok_or("data.connect needs `kind`: sqlite, postgres, mysql, sqlserver or firebird")?;
    let mut form = ConnectForm::default();
    form.set_kind(ConnectKind::parse(kind)?);
    form.name = optional_text(args, "name")?;
    form.file = optional_text(args, "file")?;
    let host = optional_text(args, "host")?;
    if !host.is_empty() {
        form.host = host;
    }
    let port = optional_text(args, "port")?;
    if !port.is_empty() {
        form.port = port;
    }
    form.database = optional_text(args, "database")?;
    form.user = optional_text(args, "user")?;
    form.password = optional_text(args, "password")?;
    form.remember = args
        .get("remember")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let test_only = args
        .get("test_only")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    match explorer.connect_blocking(&form, test_only) {
        Ok((url, lines)) => Ok(json!({
            "name": form.name.trim(),
            "url": url,
            "saved": !test_only,
            "messages": message_lines(&lines),
        })),
        Err(lines) => Err(message_lines(&lines).join("\n")),
    }
}

/// `data.remove_connection`: forgets a saved connection by name.
fn remove_connection(explorer: &mut DataExplorer, args: &Value) -> Result<Value, String> {
    let name = args
        .get("name")
        .and_then(Value::as_str)
        .ok_or("data.remove_connection needs `name`")?;
    let message = explorer.remove_connection(name)?;
    Ok(json!({ "removed": name.trim(), "message": message }))
}
