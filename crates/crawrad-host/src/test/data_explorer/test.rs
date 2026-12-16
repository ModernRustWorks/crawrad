use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crawrad_data_explorer::{Filter, FilterOp, Probe};

use crate::data_explorer::{DataExplorer, TreeRowKind};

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
fn open_edit_save_reload_and_error_keeps_pending() {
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

    let mut explorer = DataExplorer::with_probe(probe);
    explorer.add_connection("sqlite://contacts.db");
    explorer.refresh_connections(None, None);
    assert_eq!(explorer.connections().len(), 1);

    explorer.expand("sqlite://contacts.db");
    wait_pump(&mut explorer);
    let rows = explorer.tree_rows();
    assert_eq!(rows[0].kind, TreeRowKind::Connection);
    assert_eq!(rows[1].kind, TreeRowKind::Group);
    assert_eq!(rows[2].kind, TreeRowKind::Table);
    assert_eq!(rows[2].label, "contacts");

    explorer.open_table("sqlite://contacts.db", "contacts");
    wait_pump(&mut explorer);
    let grid = explorer.grid_view_data().unwrap();
    assert_eq!(grid.rows.len(), 2);
    assert_eq!(grid.pending_count, 0);

    explorer.edit(0, "city", "Lisbon");
    let grid = explorer.grid_view_data().unwrap();
    assert_eq!(grid.pending_count, 1);
    assert_eq!(grid.rows[0][2].as_deref(), Some("Lisbon"));
    assert!(grid.pending_cells.contains(&(0, 2)));
    assert!(grid.pending_rows.contains(&0));

    // Failed save keeps last_error and preserves pending edits.
    explorer.save();
    wait_pump(&mut explorer);
    assert_eq!(explorer.last_error.as_deref(), Some("disk full"));
    assert_eq!(explorer.active_tab().unwrap().pending_count(), 1);

    // Successful save clears pending edits and reloads the page.
    explorer.save();
    wait_pump(&mut explorer);
    assert_eq!(explorer.last_error, None);
    let grid = explorer.grid_view_data().unwrap();
    assert_eq!(grid.pending_count, 0);
    assert_eq!(grid.rows[0][2].as_deref(), Some("Lisbon"));
}

#[test]
fn insert_row_and_filter_and_discard() {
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

    explorer.insert_row();
    explorer.edit(1, "name", "Grace");
    let grid = explorer.grid_view_data().unwrap();
    assert_eq!(grid.rows.len(), 2);
    assert_eq!(grid.rows[1][1].as_deref(), Some("Grace"));
    assert_eq!(grid.pending_count, 1);

    explorer.discard();
    let grid = explorer.grid_view_data().unwrap();
    assert_eq!(grid.rows.len(), 1);
    assert_eq!(grid.pending_count, 0);

    explorer.add_filter(Filter::new("name", FilterOp::Eq, "Grace"));
    wait_pump(&mut explorer);
    let grid = explorer.grid_view_data().unwrap();
    assert_eq!(grid.footer, "0 of 0 rows · filtered");
}
