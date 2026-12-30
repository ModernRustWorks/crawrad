use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crawrad_data_explorer::{Command, Filter, FilterOp, OutputLine, Probe, Tone, TreeRowKind};

use crate::data_explorer::{DataExplorer, build_query_messages};

static WAKER_CALLS: AtomicUsize = AtomicUsize::new(0);

fn test_waker() {
    WAKER_CALLS.fetch_add(1, Ordering::SeqCst);
}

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

/// The worker hands over its result and THEN wakes the window, so a fast
/// reader can be between the two: wait for the call instead of racing it.
fn wait_for_wake_after(before: usize) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while WAKER_CALLS.load(Ordering::SeqCst) <= before {
        assert!(
            std::time::Instant::now() < deadline,
            "the window was never woken"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

fn wait_pump(explorer: &mut DataExplorer) {
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        if explorer.pump() {
            return;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("timed out waiting for DataExplorer worker result");
}

#[test]
fn open_edit_save_reload_and_error_keeps_pending_and_wakes_ui() {
    let snapshot_json = r#"{
        "dialect": "sqlite",
        "tables": {
            "contacts": {
                "columns": [
                    {"name": "id", "type": "INTEGER", "nullable": false, "primary_key": true},
                    {"name": "name", "type": "TEXT", "nullable": false, "primary_key": false},
                    {"name": "city", "type": "TEXT", "nullable": true, "primary_key": false}
                ]
            }
        }
    }"#;
    let page1_json = r#"{
        "columns": ["id", "name", "city"],
        "kinds": ["INTEGER", "TEXT", "TEXT"],
        "key": ["id"],
        "rows": [["1", "Ada", "London"], ["2", "Linus", "Helsinki"]],
        "total": 2
    }"#;
    let page1_after_save = r#"{
        "columns": ["id", "name", "city"],
        "kinds": ["INTEGER", "TEXT", "TEXT"],
        "key": ["id"],
        "rows": [["1", "Ada", "Lisbon"], ["2", "Linus", "Helsinki"]],
        "total": 2
    }"#;

    let probe = Arc::new(FakeProbe::new(vec![
        Ok(snapshot_json.to_string()),
        Ok(page1_json.to_string()),
        Err("disk full".to_string()),
        Ok(r#"{"applied": 1}"#.to_string()),
        Ok(page1_after_save.to_string()),
    ]));

    let wakes_before = WAKER_CALLS.load(Ordering::SeqCst);
    let mut explorer = DataExplorer::with_probe(probe);
    explorer.set_waker(test_waker);
    explorer.add_connection("sqlite://contacts.db");
    explorer.refresh_connections(None, None);
    assert_eq!(explorer.connections().len(), 1);

    explorer.expand("sqlite://contacts.db");
    wait_pump(&mut explorer);
    wait_for_wake_after(wakes_before);
    let rows = explorer.tree_rows();
    assert_eq!(rows[0].kind, TreeRowKind::Connection);
    assert_eq!(rows[1].kind, TreeRowKind::Group);
    assert_eq!(rows[2].kind, TreeRowKind::Table);
    assert_eq!(rows[2].label, "contacts");

    let applied = explorer.apply(Command::OpenTable(2));
    assert!(applied.show_grid);
    assert_eq!(explorer.active_table_name(), Some("contacts"));
    wait_pump(&mut explorer);
    let grid = explorer.grid_view();
    assert_eq!(grid.rows.len(), 2);
    assert_eq!(grid.pending_count, 0);

    explorer.apply(Command::Edit {
        row: 0,
        column: "city".into(),
        text: "Lisbon".into(),
    });
    let grid = explorer.grid_view();
    assert_eq!(grid.pending_count, 1);
    assert_eq!(grid.rows[0][2].as_deref(), Some("Lisbon"));
    assert!(grid.pending_cells.contains(&(0, 2)));
    assert!(grid.pending_rows.contains(&0));

    // Failed save keeps last_error and preserves pending edits.
    explorer.apply(Command::Save);
    wait_pump(&mut explorer);
    assert_eq!(explorer.last_error.as_deref(), Some("disk full"));
    assert_eq!(explorer.active_tab().unwrap().pending_count(), 1);

    // Successful save clears pending edits and reloads the page.
    explorer.apply(Command::Save);
    wait_pump(&mut explorer);
    assert_eq!(explorer.last_error, None);
    let grid = explorer.grid_view();
    assert_eq!(grid.pending_count, 0);
    assert_eq!(grid.rows[0][2].as_deref(), Some("Lisbon"));
}

#[test]
fn apply_insert_filter_and_discard() {
    let page1_json = r#"{
        "columns": ["id", "name"],
        "kinds": ["INTEGER", "TEXT"],
        "key": ["id"],
        "rows": [["1", "Ada"]],
        "total": 1
    }"#;
    let filtered_json = r#"{
        "columns": ["id", "name"],
        "kinds": ["INTEGER", "TEXT"],
        "key": ["id"],
        "rows": [],
        "total": 0
    }"#;

    let probe = Arc::new(FakeProbe::new(vec![
        Ok(page1_json.to_string()),
        Ok(filtered_json.to_string()),
    ]));
    let mut explorer = DataExplorer::with_probe(probe);
    explorer.open_table("sqlite://contacts.db", "contacts");
    wait_pump(&mut explorer);

    explorer.apply(Command::InsertRow);
    explorer.apply(Command::Edit {
        row: 1,
        column: "name".into(),
        text: "Grace".into(),
    });
    let grid = explorer.grid_view();
    assert_eq!(grid.rows.len(), 2);
    assert_eq!(grid.rows[1][1].as_deref(), Some("Grace"));
    assert_eq!(grid.pending_count, 1);

    explorer.apply(Command::Discard);
    let grid = explorer.grid_view();
    assert_eq!(grid.rows.len(), 1);
    assert_eq!(grid.pending_count, 0);

    explorer.add_filter(Filter::new("name", FilterOp::Eq, "Grace"));
    wait_pump(&mut explorer);
    let grid = explorer.grid_view();
    assert_eq!(grid.footer, "0 of 0 rows · filtered");
}

#[test]
fn one_tab_per_table_and_a_tab_with_unsaved_changes_refuses_to_close() {
    let page = |table: &str| {
        format!(
            r#"{{"columns": ["id", "{table}_name"], "kinds": ["INTEGER", "TEXT"],
                "key": ["id"], "rows": [["1", "x"]], "total": 1}}"#
        )
    };
    let probe = Arc::new(FakeProbe::new(vec![
        Ok(page("contacts")),
        Ok(page("orders")),
    ]));
    let mut explorer = DataExplorer::with_probe(probe);
    explorer.open_table("sqlite://c.db", "contacts");
    wait_pump(&mut explorer);
    explorer.open_table("sqlite://c.db", "orders");
    wait_pump(&mut explorer);
    // Opening an open table focuses its tab: no third tab, no reload.
    explorer.open_table("sqlite://c.db", "contacts");
    let grid = explorer.grid_view();
    assert_eq!(grid.tabs, ["contacts", "orders"]);
    assert_eq!(grid.active_tab, 0);

    explorer.apply(Command::SelectTab(1));
    assert_eq!(explorer.grid_view().columns, ["id", "orders_name"]);

    explorer.apply(Command::SelectTab(0));
    explorer.apply(Command::Edit {
        row: 0,
        column: "contacts_name".into(),
        text: "y".into(),
    });
    explorer.apply(Command::SelectTab(1));
    assert!(explorer.grid_view().dirty_tabs.contains(&0));

    explorer.apply(Command::CloseTab(0));
    let grid = explorer.grid_view();
    assert_eq!(grid.tabs.len(), 2, "unsaved changes keep the tab open");
    assert_eq!(grid.active_tab, 0, "and the refused tab comes to the front");
    assert!(grid.last_error.unwrap().contains("unsaved changes"));

    explorer.apply(Command::Discard);
    explorer.apply(Command::CloseTab(0));
    let grid = explorer.grid_view();
    assert_eq!(grid.tabs, ["orders"]);
    assert_eq!(grid.active_tab, 0);
    assert_eq!(grid.last_error, None);

    explorer.apply(Command::CloseTab(0));
    assert!(explorer.grid_view().tabs.is_empty());
}

#[test]
fn query_tab_tree_recheck_run_confirmation_and_close() {
    let snapshot_json = r#"{
        "dialect": "sqlite",
        "tables": {
            "contacts": {
                "columns": [
                    {"name": "id", "type": "INTEGER", "nullable": false, "primary_key": true},
                    {"name": "name", "type": "TEXT", "nullable": false, "primary_key": false},
                    {"name": "city", "type": "TEXT", "nullable": true, "primary_key": false}
                ]
            }
        }
    }"#;
    let select_json = r#"{
        "columns": ["id", "name"],
        "kinds": ["INTEGER", "TEXT"],
        "rows": [["1", "Ada"], ["2", "Linus"]],
        "total": 2,
        "truncated": false
    }"#;
    let update_json = r#"{
        "columns": [],
        "kinds": [],
        "rows": [],
        "total": 0,
        "truncated": false,
        "affected": 1
    }"#;

    let probe = Arc::new(FakeProbe::new(vec![
        Ok(snapshot_json.to_string()),
        Ok(select_json.to_string()),
        Ok(update_json.to_string()),
        Err("no such table: contactz".to_string()),
    ]));
    let mut explorer = DataExplorer::with_probe(probe);
    explorer.add_connection("sqlite://contacts.db");
    explorer.refresh_connections(None, None);
    explorer.expand("sqlite://contacts.db");
    wait_pump(&mut explorer);

    // Tree has Queries group with "+ New query" at the end.
    let rows = explorer.tree_rows();
    let new_query_idx = rows
        .iter()
        .position(|r| r.kind == TreeRowKind::NewQuery)
        .expect("+ New query row");
    assert_eq!(rows[new_query_idx].label, "+ New query");

    let applied = explorer.apply(Command::NewQueryRow(new_query_idx));
    assert!(applied.show_grid);
    let grid = explorer.grid_view();
    assert_eq!(grid.tabs, ["Query 1"]);
    let q = grid.query.as_ref().expect("active query view");
    assert_eq!(q.sql, "SELECT * FROM contacts LIMIT 100");
    assert!(q.problems.is_empty());
    assert!(q.messages.is_empty());

    // Query tab appears in the tree under Queries.
    let rows = explorer.tree_rows();
    assert!(
        rows.iter()
            .any(|r| r.kind == TreeRowKind::Query && r.label == "Query 1" && r.selected)
    );

    // SetSql re-checks against snapshot without calling probe, shows CHECK in Messages,
    // and Run is refused while problems exist.
    explorer.apply(Command::SetSql {
        sql: "SELECT c.phone FROM contacts c".to_string(),
    });
    let grid = explorer.grid_view();
    let q = grid.query.as_ref().unwrap();
    assert_eq!(q.problems.len(), 1);
    assert_eq!(&q.sql[q.problems[0].start..q.problems[0].end], "c.phone");
    assert_eq!(q.messages.len(), 1);
    assert_eq!(q.messages[0].at, "");
    assert_eq!(q.messages[0].verb, "CHECK");
    assert_eq!(q.messages[0].tone, Tone::Error);
    assert!(
        q.messages[0]
            .text
            .contains("checked against the schema snapshot, before running")
    );
    explorer.apply(Command::RunQuery);
    assert!(!explorer.grid_view().query.as_ref().unwrap().running);

    // Fixing the SQL clears the CHECK message, and valid SELECT runs asynchronously on worker.
    explorer.apply(Command::SetSql {
        sql: "SELECT id, name FROM contacts WHERE city = :city".to_string(),
    });
    assert!(
        explorer
            .grid_view()
            .query
            .as_ref()
            .unwrap()
            .messages
            .is_empty()
    );
    explorer.apply(Command::SetParam {
        name: "city".to_string(),
        value: "London".to_string(),
    });
    assert_eq!(
        explorer.grid_view().query.as_ref().unwrap().params,
        vec![("city".to_string(), "London".to_string())]
    );
    explorer.apply(Command::RunQuery);
    wait_pump(&mut explorer);
    let grid = explorer.grid_view();
    assert_eq!(grid.columns, ["id", "name"]);
    assert_eq!(grid.rows.len(), 2);
    assert_eq!(grid.last_error, None);
    let q = grid.query.as_ref().unwrap();
    assert_eq!(q.messages.len(), 1);
    assert_eq!(q.messages[0].tone, Tone::Normal);
    assert_eq!(q.messages[0].verb, "SELECT");
    assert!(q.messages[0].text.contains("2 rows · "));

    // Editing SQL cancels pending confirmation.
    explorer.apply(Command::SetSql {
        sql: "UPDATE contacts SET city = 'Paris' WHERE id = 1".to_string(),
    });
    let q = explorer.grid_view().query.unwrap();
    assert_eq!(q.confirm_keyword, None);

    // Confirmation needs two Runs, shows CONFIRM in Messages, and a refused run logs nothing.
    explorer.apply(Command::RunQuery);
    let q = explorer.grid_view().query.unwrap();
    assert_eq!(q.confirm_keyword.as_deref(), Some("UPDATE"));
    assert_eq!(q.messages.len(), 2);
    assert_eq!(q.messages[1].at, "");
    assert_eq!(q.messages[1].verb, "CONFIRM");
    assert_eq!(q.messages[1].tone, Tone::Warning);
    assert_eq!(
        q.messages[1].text,
        "This statement changes data. Press Run again to run it."
    );
    explorer.apply(Command::SetSql {
        sql: "UPDATE contacts SET city = 'Rome' WHERE id = 1".to_string(),
    });
    let q = explorer.grid_view().query.unwrap();
    assert_eq!(q.confirm_keyword, None);
    assert_eq!(q.messages.len(), 1);

    // Arm confirmation, then press Run again to execute -> logs affected.
    explorer.apply(Command::RunQuery);
    assert_eq!(
        explorer
            .grid_view()
            .query
            .unwrap()
            .confirm_keyword
            .as_deref(),
        Some("UPDATE")
    );
    explorer.apply(Command::RunQuery);
    wait_pump(&mut explorer);
    let q = explorer.grid_view().query.unwrap();
    assert_eq!(q.confirm_keyword, None);
    assert_eq!(q.messages.len(), 2);
    assert_eq!(q.messages[1].tone, Tone::Normal);
    assert_eq!(q.messages[1].verb, "UPDATE");
    assert!(q.messages[1].text.contains("1 affected · "));

    // Failing run logs the error and leaves GridView::last_error empty.
    explorer.apply(Command::SetSql {
        sql: "SELECT * FROM contacts".to_string(),
    });
    explorer.apply(Command::RunQuery);
    wait_pump(&mut explorer);
    let grid = explorer.grid_view();
    assert_eq!(grid.last_error, None);
    let q = grid.query.unwrap();
    assert_eq!(q.messages.len(), 3);
    assert_eq!(q.messages[2].tone, Tone::Error);
    assert!(q.messages[2].text.contains("no such table: contactz"));

    // Closing a query tab needs no confirmation.
    explorer.apply(Command::CloseTab(0));
    assert!(explorer.grid_view().tabs.is_empty());
}

#[test]
fn messages_composition_orders_log_problems_and_confirmation() {
    assert!(build_query_messages(&[], &[], false).is_empty());

    let log = vec![
        OutputLine {
            at: "10:00:01".to_string(),
            verb: "SELECT".to_string(),
            text: "8 rows · 47 ms".to_string(),
            error: false,
        },
        OutputLine {
            at: "10:00:05".to_string(),
            verb: "SELECT".to_string(),
            text: "no such table: missing".to_string(),
            error: true,
        },
    ];
    let log_only = build_query_messages(&log, &[], false);
    assert_eq!(log_only.len(), 2);
    assert_eq!(log_only[0].tone, Tone::Normal);
    assert_eq!(
        log_only[0].format_line(),
        "10:00:01  SELECT   8 rows · 47 ms"
    );
    assert_eq!(log_only[1].tone, Tone::Error);

    let with_problem = build_query_messages(&log, &["no column `x`".to_string()], false);
    assert_eq!(with_problem.len(), 3);
    assert_eq!(with_problem[2].at, "");
    assert_eq!(with_problem[2].verb, "CHECK");
    assert_eq!(with_problem[2].tone, Tone::Error);
    assert_eq!(
        with_problem[2].text,
        "no column `x` — checked against the schema snapshot, before running"
    );

    let with_confirm = build_query_messages(&log, &[], true);
    assert_eq!(with_confirm.len(), 3);
    assert_eq!(with_confirm[2].at, "");
    assert_eq!(with_confirm[2].verb, "CONFIRM");
    assert_eq!(with_confirm[2].tone, Tone::Warning);
    assert_eq!(
        with_confirm[2].text,
        "This statement changes data. Press Run again to run it."
    );
}

/// A `CREATE TABLE` runs, though the table is in no snapshot, and the tree then has it.
#[test]
fn a_table_that_a_query_makes_is_in_the_tree() {
    let empty = r#"{ "dialect": "firebird", "tables": {} }"#;
    let made = r#"{ "affected": 0 }"#;
    let after = r#"{ "dialect": "firebird", "tables": { "SHOPS": { "columns": [
        { "name": "ID", "type": "INTEGER", "nullable": false, "primary_key": true } ] } } }"#;
    let answers = [empty, made, after].map(|answer| Ok(answer.to_string()));
    let mut explorer = DataExplorer::with_probe(Arc::new(FakeProbe::new(answers.into())));
    let url = "firebird://localhost/shop";
    let sql = "CREATE TABLE shops (id INTEGER PRIMARY KEY)";
    let (run, _) = explorer
        .run_query_blocking(url, sql, BTreeMap::new(), true)
        .expect("not refused");
    assert_eq!(run.expect("it ran").affected, Some(0));
    let tree = explorer.ensure_tree_blocking(url).expect("loaded");
    assert_eq!(tree.tables[0].name, "SHOPS");
}

/// The query a new tab begins with is one that its database reads.
#[test]
fn a_new_query_is_written_for_its_database() {
    for (url, table, sql) in [
        ("sqlite://a.db", "shops", "SELECT * FROM shops LIMIT 100"),
        (
            "sqlite://a.db",
            "Shops",
            "SELECT * FROM \"Shops\" LIMIT 100",
        ),
        (
            "firebird://localhost/shop",
            "SHOPS",
            "SELECT * FROM SHOPS OFFSET 0 ROWS FETCH NEXT 100 ROWS ONLY",
        ),
        (
            "firebird://localhost/shop",
            "shops",
            "SELECT * FROM \"shops\" OFFSET 0 ROWS FETCH NEXT 100 ROWS ONLY",
        ),
        (
            "mssql://localhost/shop",
            "Order Items",
            "SELECT * FROM [Order Items] ORDER BY (SELECT NULL) OFFSET 0 ROWS FETCH NEXT 100 ROWS ONLY",
        ),
    ] {
        let snapshot = serde_json::json!({ "dialect": "", "tables": { table: { "columns": [] } } });
        let probe = FakeProbe::new(vec![Ok(snapshot.to_string())]);
        let mut explorer = DataExplorer::with_probe(Arc::new(probe));
        explorer.ensure_tree_blocking(url).expect("loaded");
        explorer.new_query(url, None);
        assert_eq!(explorer.grid_view().query.expect("a query").sql, sql);
    }
}
