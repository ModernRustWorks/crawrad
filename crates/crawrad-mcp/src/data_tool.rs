//! The Data Explorer tools' catalogue entries.
//!
//! Execution lives in `crawrad_host::data_tool`; this crate defines the MCP
//! schemas and maps answers/refusals to [`ToolCallResult`].

use serde_json::{Value, json};

use crate::protocol::{ToolCallResult, ToolDefinition};

/// The arguments of a tool that names one table of one connection.
fn table_args() -> Value {
    json!({
        "type": "object",
        "properties": { "connection": conn_prop(), "table": table_prop() },
        "required": ["connection", "table"]
    })
}

fn conn_prop() -> Value {
    json!({
        "type": "string",
        "description": "Connection name as returned by data.connections"
    })
}

fn table_prop() -> Value {
    json!({
        "type": "string",
        "description": "Table name as returned by data.tree"
    })
}

/// The catalogue entries for all `data.*` tools.
pub fn definitions() -> Vec<ToolDefinition> {
    let def = ToolDefinition::new;
    vec![
        def(
            "data.connections",
            "[Operation: Read] Lists configured database connections with `{name, kind, target, origin}`. Credentials are stripped from `target` and `name`.",
            json!({ "type": "object", "properties": {} }),
        ),
        def(
            "data.tree",
            "[Operation: Read] Loads and returns a connection's tables and columns `{name, type, nullable, pk}`.",
            json!({
                "type": "object",
                "properties": { "connection": conn_prop() },
                "required": ["connection"]
            }),
        ),
        def(
            "data.open_table",
            "[Operation: Write] Opens or focuses the table tab in the IDE's Data Grid panel and returns its first page `{columns, key, rows, total}`.",
            table_args(),
        ),
        def(
            "data.read",
            "[Operation: Read] Reads a page of rows `{columns, key, rows, total}` without touching the UI or open tabs.",
            json!({
                "type": "object",
                "properties": {
                    "connection": conn_prop(),
                    "table": table_prop(),
                    "filters": {
                        "type": "array",
                        "description": "Optional filter list",
                        "items": {
                            "type": "object",
                            "properties": {
                                "column": { "type": "string" },
                                "op": {
                                    "type": "string",
                                    "enum": ["eq", "ne", "contains", "starts", "gt", "lt", "is_null", "not_null"]
                                },
                                "value": { "type": "string" }
                            },
                            "required": ["column", "op"]
                        }
                    },
                    "limit": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": 500,
                        "description": "Maximum rows to return (<= 500, default 100)"
                    },
                    "offset": {
                        "type": "integer",
                        "minimum": 0,
                        "description": "Row offset for pagination (default 0)"
                    }
                },
                "required": ["connection", "table"]
            }),
        ),
        def(
            "data.edit",
            "[Operation: Write] Records a pending row update on the table's tab (opening it if needed). Call data.save to commit or data.discard to drop.",
            json!({
                "type": "object",
                "properties": {
                    "connection": conn_prop(),
                    "table": table_prop(),
                    "key": {
                        "type": "object",
                        "description": "Primary key column-value map identifying the row"
                    },
                    "set": {
                        "type": "object",
                        "description": "Column-value map of fields to update (null sets SQL NULL)"
                    }
                },
                "required": ["connection", "table", "key", "set"]
            }),
        ),
        def(
            "data.insert",
            "[Operation: Write] Records a pending row insert on the table's tab (opening it if needed). Call data.save to commit or data.discard to drop.",
            json!({
                "type": "object",
                "properties": {
                    "connection": conn_prop(),
                    "table": table_prop(),
                    "values": {
                        "type": "object",
                        "description": "Column-value map for the new row"
                    }
                },
                "required": ["connection", "table", "values"]
            }),
        ),
        def(
            "data.delete",
            "[Operation: Write] Records a pending row deletion on the table's tab (opening it if needed). Call data.save to commit or data.discard to drop.",
            json!({
                "type": "object",
                "properties": {
                    "connection": conn_prop(),
                    "table": table_prop(),
                    "key": {
                        "type": "object",
                        "description": "Primary key column-value map identifying the row to delete"
                    }
                },
                "required": ["connection", "table", "key"]
            }),
        ),
        def(
            "data.pending",
            "[Operation: Read] Returns the pending edits, inserts, and deletes on the table's tab.",
            table_args(),
        ),
        def(
            "data.save",
            "[Operation: Write] Commits all pending changes on the table's tab in one transaction and returns `{applied}`.",
            table_args(),
        ),
        def(
            "data.discard",
            "[Operation: Write] Drops all pending changes on the table's tab without touching the database.",
            table_args(),
        ),
        def(
            "data.query",
            "[Operation: Write] Checks SQL against the connection's schema snapshot and executes it. Non-SELECT/WITH statements require `confirm: true`.",
            json!({
                "type": "object",
                "properties": {
                    "connection": conn_prop(),
                    "sql": { "type": "string", "description": "SQL statement to check and run" },
                    "params": { "type": "object", "description": "Optional named :param values" },
                    "confirm": { "type": "boolean", "description": "Must be true to run non-SELECT/WITH statements" }
                },
                "required": ["connection", "sql"]
            }),
        ),
        def(
            "data.open_query",
            "[Operation: Write] Opens a QUERY tab in the IDE's Data Grid panel, checks SQL against the connection's schema snapshot, executes it, and returns `{tab, columns, kinds, rows, total, truncated, affected}`. Non-SELECT/WITH statements require `confirm: true`.",
            json!({
                "type": "object",
                "properties": {
                    "connection": conn_prop(),
                    "sql": { "type": "string", "description": "SQL statement to open, check, and run" },
                    "params": { "type": "object", "description": "Optional named :param values" },
                    "confirm": { "type": "boolean", "description": "Must be true to run non-SELECT/WITH statements" }
                },
                "required": ["connection", "sql"]
            }),
        ),
        def(
            "data.connect",
            "[Operation: Write] Adds a database connection to the project, as the Data Explorer's + Connect dialog does: checks the fields, tests the connection, then saves it in `.crawrad/connections.json` WITHOUT the password (with `remember: true` the password goes to the OS keychain). `test_only: true` tests and saves nothing. Returns `{name, url, saved, messages}`; the password is never returned.",
            json!({
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "enum": ["sqlite", "postgres", "mysql", "sqlserver", "firebird"] },
                    "name": { "type": "string", "description": "Connection name, unique in the project" },
                    "file": { "type": "string", "description": "SQLite only: database file, relative to the project or absolute" },
                    "host": { "type": "string", "description": "Server host (default localhost)" },
                    "port": { "type": "string", "description": "Server port (default per kind: 5432, 3306, 1433, 3050)" },
                    "database": { "type": "string", "description": "Its name; for Firebird an alias or a path on the server" },
                    "user": { "type": "string" },
                    "password": { "type": "string", "description": "Used to connect; never saved in the project nor returned" },
                    "remember": { "type": "boolean", "description": "Keep the password in the OS keychain" },
                    "test_only": { "type": "boolean", "description": "Only test the connection" }
                },
                "required": ["kind", "name"]
            }),
        ),
        def(
            "data.remove_connection",
            "[Operation: Write] Removes a connection saved in the project (and its keychain password). A form's Connection component is refused: delete the component instead.",
            json!({
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "Connection name as `data.connections` lists it" }
                },
                "required": ["name"]
            }),
        ),
    ]
}

/// Maps a `data.*` tool answer to an MCP [`ToolCallResult`] and audit outcome.
pub fn result(answer: Result<Value, String>) -> (ToolCallResult, &'static str) {
    match answer {
        Ok(data) => (ToolCallResult::success_read_json(data), "applied"),
        Err(why) => (ToolCallResult::error_text("data-refused", why), "error"),
    }
}

#[cfg(test)]
#[path = "test/data_tool/test.rs"]
mod tests;
