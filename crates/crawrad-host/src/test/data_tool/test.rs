use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use crawrad_data_explorer::Probe;
use crawrad_ir::{Document, Node, Value as IrValue};
use serde_json::{Value, json};

use crate::data_explorer::DataExplorer;
use crate::data_tool::{Effect, TOOLS, run};

struct FakeProbe {
    answers: Mutex<VecDeque<Result<String, String>>>,
    calls: Mutex<Vec<Vec<String>>>,
}

impl FakeProbe {
    fn new(answers: Vec<Result<String, String>>) -> Self {
        Self {
            answers: Mutex::new(answers.into()),
            calls: Mutex::new(Vec::new()),
        }
    }

    fn calls(&self) -> Vec<Vec<String>> {
        self.calls.lock().unwrap().clone()
    }
}

impl Probe for FakeProbe {
    fn call(&self, args: &[&str]) -> Result<String, String> {
        self.calls
            .lock()
            .unwrap()
            .push(args.iter().map(|s| (*s).to_string()).collect());
        self.answers
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| Err("no fake probe answer left".to_string()))
    }
}

fn snapshot_json() -> String {
    r#"{
        "dialect": "sqlite",
        "tables": {
            "contacts": {
                "columns": [
                    {"name": "id", "type": "INTEGER", "nullable": false, "primary_key": true},
                    {"name": "name", "type": "TEXT", "nullable": false, "primary_key": false},
                    {"name": "city", "type": "TEXT", "nullable": true, "primary_key": false}
                ]
            },
            "orders": {
                "columns": [
                    {"name": "id", "type": "INTEGER", "nullable": false, "primary_key": true}
                ]
            }
        }
    }"#
    .to_string()
}

fn page_json() -> String {
    r#"{
        "columns": ["id", "name", "city"],
        "kinds": ["INTEGER", "TEXT", "TEXT"],
        "key": ["id"],
        "rows": [["1", "Ada", "London"], ["2", "Linus", "Helsinki"]],
        "total": 2
    }"#
    .to_string()
}

fn call(explorer: &mut DataExplorer, name: &str, args: Value) -> (Result<Value, String>, Effect) {
    run(explorer, None, name, &args).expect("known data.* tool")
}

#[test]
fn every_listed_tool_is_handled_and_unknown_returns_none() {
    let probe = Arc::new(FakeProbe::new(vec![]));
    let mut explorer = DataExplorer::with_probe(probe);
    for name in TOOLS {
        assert!(
            run(&mut explorer, None, name, &json!({})).is_some(),
            "{name}"
        );
    }
    assert!(run(&mut explorer, None, "scm.stage", &json!({})).is_none());
}

#[test]
fn connections_redacts_passwords_and_formats_targets() {
    let probe = Arc::new(FakeProbe::new(vec![]));
    let mut explorer = DataExplorer::with_probe(probe);

    let mut doc = Document::new("form_main", "Form");
    let mut conn_node = Node::new("db_main", "Connection");
    conn_node
        .props
        .insert("name".into(), IrValue::Str("MainDb".into()));
    conn_node.props.insert(
        "url".into(),
        IrValue::Str("sqlite:///C:/work/contacts.db".into()),
    );
    doc.nodes.insert("db_main".into(), conn_node);

    explorer.add_connection("postgres://alice:s3cr3t@db.example.com:5432/appdb?sslmode=require");
    // A password can also travel as a parameter: it must not leak either.
    explorer.add_connection("mssql://db.example.com/crm?user=bob&password=hunter2");
    explorer.refresh_connections(Some(&doc), None);

    let (res, effect) = call(&mut explorer, "data.connections", json!({}));
    assert_eq!(effect, Effect::default());
    let list = res.expect("connections");
    let serialized = list.to_string();
    assert!(!serialized.contains("alice"), "user leaked: {serialized}");
    assert!(
        !serialized.contains("s3cr3t"),
        "password leaked: {serialized}"
    );
    assert!(
        !serialized.contains("hunter2") && !serialized.contains("bob"),
        "a query-string credential leaked: {serialized}"
    );

    let arr = list.as_array().unwrap();
    assert_eq!(arr.len(), 3);
    assert_eq!(arr[0]["name"], "MainDb");
    assert_eq!(arr[0]["kind"], "sqlite");
    assert_eq!(arr[0]["target"], "contacts.db");
    assert_eq!(arr[0]["origin"], "form");

    assert_eq!(arr[1]["name"], "postgres://db.example.com:5432/appdb");
    assert_eq!(arr[1]["kind"], "postgres");
    assert_eq!(arr[1]["target"], "db.example.com:5432/appdb");
    assert_eq!(arr[1]["origin"], "added");
}

#[test]
fn tree_read_and_open_table_answers_and_side_effects() {
    let probe = Arc::new(FakeProbe::new(vec![
        Ok(snapshot_json()),
        Ok(page_json()),
        Ok(page_json()),
    ]));
    let mut explorer = DataExplorer::with_probe(probe.clone());
    explorer.add_connection("sqlite://contacts.db");
    explorer.refresh_connections(None, None);

    // data.tree
    let (tree_res, effect) = call(
        &mut explorer,
        "data.tree",
        json!({ "connection": "sqlite://contacts.db" }),
    );
    assert_eq!(effect, Effect::default());
    let tree = tree_res.expect("tree");
    assert_eq!(tree["dialect"], "sqlite");
    assert_eq!(tree["tables"][0]["name"], "contacts");
    assert_eq!(tree["tables"][0]["columns"][0]["name"], "id");
    assert_eq!(tree["tables"][0]["columns"][0]["type"], "INTEGER");
    assert_eq!(tree["tables"][0]["columns"][0]["nullable"], false);
    assert_eq!(tree["tables"][0]["columns"][0]["pk"], true);

    // data.read does not open tabs
    let (read_res, effect) = call(
        &mut explorer,
        "data.read",
        json!({
            "connection": "sqlite://contacts.db",
            "table": "contacts",
            "filters": [{ "column": "name", "op": "eq", "value": "Ada" }],
            "limit": 50,
            "offset": 0
        }),
    );
    assert_eq!(effect, Effect::default());
    assert_eq!(explorer.active_table_name(), None);
    let page = read_res.expect("read");
    assert_eq!(page["columns"], json!(["id", "name", "city"]));
    assert_eq!(page["key"], json!(["id"]));
    assert_eq!(page["total"], 2);

    // limit > 500 is refused
    let (bad_limit, _) = call(
        &mut explorer,
        "data.read",
        json!({ "connection": "sqlite://contacts.db", "table": "contacts", "limit": 501 }),
    );
    assert!(bad_limit.unwrap_err().contains("500"));

    // data.open_table opens tab and requests DataGrid + repaint
    let (open_res, effect) = call(
        &mut explorer,
        "data.open_table",
        json!({ "connection": "sqlite://contacts.db", "table": "contacts" }),
    );
    assert_eq!(
        effect,
        Effect {
            show_grid: true,
            repaint: true
        }
    );
    assert_eq!(explorer.active_table_name(), Some("contacts"));
    assert_eq!(
        open_res.expect("open_table")["rows"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn edit_insert_delete_pending_discard_and_save_sends_one_apply() {
    let page_after_save = r#"{
        "columns": ["id", "name", "city"],
        "kinds": ["INTEGER", "TEXT", "TEXT"],
        "key": ["id"],
        "rows": [["1", "Ada", "Lisbon"], ["2", "Linus", "Helsinki"]],
        "total": 2
    }"#;
    let probe = Arc::new(FakeProbe::new(vec![
        Ok(page_json()),                     // auto-open on data.edit
        Ok(r#"{"applied": 1}"#.to_string()), // data.save --apply
        Ok(page_after_save.to_string()),     // reload after save
    ]));
    let mut explorer = DataExplorer::with_probe(probe.clone());
    explorer.add_connection("sqlite://contacts.db");
    explorer.refresh_connections(None, None);

    let (edit_res, effect) = call(
        &mut explorer,
        "data.edit",
        json!({
            "connection": "sqlite://contacts.db",
            "table": "contacts",
            "key": { "id": "1" },
            "set": { "city": "Lisbon" }
        }),
    );
    assert!(effect.repaint);
    assert_eq!(edit_res.expect("edit")["pending_count"], 1);

    let (ins_res, _) = call(
        &mut explorer,
        "data.insert",
        json!({
            "connection": "sqlite://contacts.db",
            "table": "contacts",
            "values": { "id": "3", "name": "Grace", "city": "NYC" }
        }),
    );
    assert_eq!(ins_res.expect("insert")["pending_count"], 2);

    let (del_res, _) = call(
        &mut explorer,
        "data.delete",
        json!({
            "connection": "sqlite://contacts.db",
            "table": "contacts",
            "key": { "id": "2" }
        }),
    );
    assert_eq!(del_res.expect("delete")["pending_count"], 3);

    let (pend_res, _) = call(
        &mut explorer,
        "data.pending",
        json!({ "connection": "sqlite://contacts.db", "table": "contacts" }),
    );
    assert_eq!(pend_res.expect("pending")["pending_count"], 3);

    let (disc_res, effect) = call(
        &mut explorer,
        "data.discard",
        json!({ "connection": "sqlite://contacts.db", "table": "contacts" }),
    );
    assert!(effect.repaint);
    let disc = disc_res.expect("discard");
    assert_eq!(disc["discarded"], 3);
    assert_eq!(disc["pending_count"], 0);

    // Edit again and save -> sends ONE --apply
    call(
        &mut explorer,
        "data.edit",
        json!({
            "connection": "sqlite://contacts.db",
            "table": "contacts",
            "key": { "id": "1" },
            "set": { "city": "Lisbon" }
        }),
    )
    .0
    .expect("edit");

    let (save_res, effect) = call(
        &mut explorer,
        "data.save",
        json!({ "connection": "sqlite://contacts.db", "table": "contacts" }),
    );
    assert!(effect.repaint);
    assert_eq!(save_res.expect("save"), json!({ "applied": 1 }));

    let apply_calls: Vec<_> = probe
        .calls()
        .into_iter()
        .filter(|c| c.iter().any(|a| a == "--apply"))
        .collect();
    assert_eq!(apply_calls.len(), 1, "expected exactly ONE --apply call");
    assert_eq!(explorer.grid_view().pending_count, 0);
}

#[test]
fn query_checks_snapshot_and_requires_confirmation_for_writes() {
    let run_select = r#"{
        "columns": ["id", "name"],
        "kinds": ["INTEGER", "TEXT"],
        "rows": [["1", "Ada"]],
        "total": 1,
        "truncated": false
    }"#;
    let run_delete = r#"{
        "columns": [],
        "kinds": [],
        "rows": [],
        "total": 0,
        "truncated": false,
        "affected": 1
    }"#;
    let probe = Arc::new(FakeProbe::new(vec![
        Ok(snapshot_json()),
        Ok(run_select.to_string()),
        Ok(run_delete.to_string()),
    ]));
    let mut explorer = DataExplorer::with_probe(probe.clone());
    explorer.add_connection("sqlite://contacts.db");
    explorer.refresh_connections(None, None);

    // Unknown column refused by schema snapshot without calling --run
    let (bad_col, _) = call(
        &mut explorer,
        "data.query",
        json!({
            "connection": "sqlite://contacts.db",
            "sql": "SELECT bogus FROM contacts"
        }),
    );
    let err = bad_col.expect_err("unknown column must be refused");
    assert!(err.contains("bogus"), "{err}");

    // Valid SELECT runs
    let (ok_sel, _) = call(
        &mut explorer,
        "data.query",
        json!({
            "connection": "sqlite://contacts.db",
            "sql": "SELECT id, name FROM contacts"
        }),
    );
    assert_eq!(ok_sel.expect("select")["rows"][0][1], "Ada");

    // Non-SELECT without confirm: true is refused with how to confirm
    let (no_confirm, _) = call(
        &mut explorer,
        "data.query",
        json!({
            "connection": "sqlite://contacts.db",
            "sql": "DELETE FROM contacts WHERE id = 1"
        }),
    );
    let err = no_confirm.expect_err("DELETE without confirm must be refused");
    assert!(err.contains("confirm: true"), "{err}");

    // Non-SELECT with confirm: true executes
    let (ok_del, _) = call(
        &mut explorer,
        "data.query",
        json!({
            "connection": "sqlite://contacts.db",
            "sql": "DELETE FROM contacts WHERE id = 1",
            "confirm": true
        }),
    );
    assert_eq!(ok_del.expect("confirmed delete")["affected"], 1);
}

#[test]
fn unknown_connection_and_table_teach_the_known_ones() {
    let probe = Arc::new(FakeProbe::new(vec![Ok(snapshot_json())]));
    let mut explorer = DataExplorer::with_probe(probe);
    explorer.add_connection("postgres://u:secret@db.local:5432/app");
    explorer.refresh_connections(None, None);

    let (bad_conn, _) = call(&mut explorer, "data.tree", json!({ "connection": "nope" }));
    let err = bad_conn.expect_err("unknown connection");
    assert!(err.contains("postgres://db.local:5432/app"), "{err}");
    assert!(!err.contains("secret"), "password leaked in error: {err}");

    // Load tree, then ask for an unknown table
    call(
        &mut explorer,
        "data.tree",
        json!({ "connection": "postgres://db.local:5432/app" }),
    )
    .0
    .expect("tree");

    let (bad_table, _) = call(
        &mut explorer,
        "data.read",
        json!({ "connection": "postgres://db.local:5432/app", "table": "missing" }),
    );
    let err = bad_table.expect_err("unknown table");
    assert!(err.contains("contacts") && err.contains("orders"), "{err}");
}

#[test]
fn open_query_opens_tab_shows_grid_and_enforces_checks_and_confirmation() {
    let run_select = r#"{
        "columns": ["id", "name"],
        "kinds": ["INTEGER", "TEXT"],
        "rows": [["1", "Ada"]],
        "total": 1,
        "truncated": false
    }"#;
    let run_delete = r#"{
        "columns": [],
        "kinds": [],
        "rows": [],
        "total": 0,
        "truncated": false,
        "affected": 1
    }"#;
    let probe = Arc::new(FakeProbe::new(vec![
        Ok(snapshot_json()),
        Ok(run_select.to_string()),
        Ok(run_delete.to_string()),
    ]));
    let mut explorer = DataExplorer::with_probe(probe);
    explorer.add_connection("sqlite://contacts.db");
    explorer.refresh_connections(None, None);

    // Unknown column refused without opening a tab or showing grid.
    let (bad_col, fx) = call(
        &mut explorer,
        "data.open_query",
        json!({
            "connection": "sqlite://contacts.db",
            "sql": "SELECT bogus FROM contacts"
        }),
    );
    assert!(!fx.show_grid);
    assert!(bad_col.unwrap_err().contains("bogus"));
    assert!(explorer.grid_view().tabs.is_empty());

    // Valid SELECT opens Query 1, shows grid, and returns {tab, ...}.
    let (ok_sel, fx) = call(
        &mut explorer,
        "data.open_query",
        json!({
            "connection": "sqlite://contacts.db",
            "sql": "SELECT id, name FROM contacts"
        }),
    );
    assert!(fx.show_grid);
    assert!(fx.repaint);
    let val = ok_sel.expect("open_query select");
    assert_eq!(val["tab"], "Query 1");
    assert_eq!(val["rows"][0][1], "Ada");
    assert!(val["output"].as_str().unwrap().contains("1 row · "));
    assert_eq!(explorer.grid_view().tabs, ["Query 1"]);

    // Non-SELECT without confirm: true is refused.
    let (no_confirm, fx) = call(
        &mut explorer,
        "data.open_query",
        json!({
            "connection": "sqlite://contacts.db",
            "sql": "DELETE FROM contacts WHERE id = 1"
        }),
    );
    assert!(!fx.show_grid);
    assert!(no_confirm.unwrap_err().contains("confirm: true"));

    // Non-SELECT with confirm: true opens Query 2 and executes.
    let (ok_del, fx) = call(
        &mut explorer,
        "data.open_query",
        json!({
            "connection": "sqlite://contacts.db",
            "sql": "DELETE FROM contacts WHERE id = 1",
            "confirm": true
        }),
    );
    assert!(fx.show_grid);
    let val = ok_del.expect("open_query confirmed delete");
    assert_eq!(val["tab"], "Query 2");
    assert_eq!(val["affected"], 1);
    assert_eq!(explorer.grid_view().tabs, ["Query 1", "Query 2"]);
}

#[test]
fn open_query_database_error_opens_the_tab_and_logs_it_in_output() {
    let probe = Arc::new(FakeProbe::new(vec![
        Ok(snapshot_json()),
        Ok(r#"{"error": "no such function: nosuchfn"}"#.to_string()),
    ]));
    let mut explorer = DataExplorer::with_probe(probe);
    explorer.add_connection("sqlite://contacts.db");
    explorer.refresh_connections(None, None);

    let (answer, fx) = call(
        &mut explorer,
        "data.open_query",
        json!({
            "connection": "sqlite://contacts.db",
            "sql": "SELECT name FROM contacts"
        }),
    );
    let err = answer.unwrap_err();
    assert!(err.contains("no such function: nosuchfn"), "{err}");
    assert!(err.contains("Query 1's Output"), "{err}");
    assert!(fx.show_grid);
    let view = explorer.grid_view();
    assert_eq!(view.tabs, ["Query 1"]);
    let q = view.query.expect("the query tab is active");
    assert_eq!(q.messages.len(), 1);
    assert_eq!(q.messages[0].tone, crawrad_data_explorer::Tone::Error);
}

#[test]
fn edit_and_insert_refuse_a_value_the_column_type_cannot_hold() {
    let probe = Arc::new(FakeProbe::new(vec![Ok(page_json())]));
    let mut explorer = DataExplorer::with_probe(probe);
    explorer.add_connection("sqlite://contacts.db");
    explorer.refresh_connections(None, None);

    let (edit_res, _) = call(
        &mut explorer,
        "data.edit",
        json!({
            "connection": "sqlite://contacts.db",
            "table": "contacts",
            "key": { "id": "1" },
            "set": { "id": "one" }
        }),
    );
    let err = edit_res.unwrap_err();
    assert!(err.contains("`id` is INTEGER"), "{err}");

    let (insert_res, _) = call(
        &mut explorer,
        "data.insert",
        json!({
            "connection": "sqlite://contacts.db",
            "table": "contacts",
            "values": { "id": "3", "phone": "555" }
        }),
    );
    let err = insert_res.unwrap_err();
    assert!(err.contains("no column `phone`"), "{err}");

    let tab = explorer.tab("sqlite://contacts.db", "contacts").unwrap();
    assert_eq!(tab.pending_count(), 0);
}
