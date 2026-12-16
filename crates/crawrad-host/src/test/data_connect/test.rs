use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crawrad_data_explorer::{Command, ConnectField, ConnectKindView, Probe, Tone};
use serde_json::json;

use crate::data_explorer::DataExplorer;
use crate::data_tool;

const PASSWORD: &str = "hunter2-secret";

const SNAPSHOT: &str = r#"{
    "dialect": "postgres",
    "tables": {
        "a": { "columns": [{"name": "id", "type": "INTEGER", "nullable": false, "primary_key": true}] },
        "b": { "columns": [{"name": "id", "type": "INTEGER", "nullable": false, "primary_key": true}] }
    }
}"#;

/// Answers every call with the snapshot, or with an error when `fail`.
struct FakeProbe {
    fail: bool,
    calls: Mutex<Vec<Vec<String>>>,
}

impl Probe for FakeProbe {
    fn call(&self, args: &[&str]) -> Result<String, String> {
        self.calls
            .lock()
            .unwrap()
            .push(args.iter().map(|a| (*a).to_string()).collect());
        if self.fail {
            Err("password authentication failed".to_string())
        } else {
            Ok(SNAPSHOT.to_string())
        }
    }
}

type Stored = Arc<Mutex<Vec<(String, String)>>>;

struct Rig {
    explorer: DataExplorer,
    probe: Arc<FakeProbe>,
    stored: Stored,
    forgotten: Arc<Mutex<Vec<String>>>,
    dir: PathBuf,
}

fn rig(tag: &str, fail: bool) -> Rig {
    let dir = std::env::temp_dir()
        .join(format!("crawrad-host-connect-{tag}-{}", std::process::id()))
        .join("shop");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let probe = Arc::new(FakeProbe {
        fail,
        calls: Mutex::new(Vec::new()),
    });
    let mut explorer = DataExplorer::with_probe(probe.clone());
    let stored: Stored = Arc::new(Mutex::new(Vec::new()));
    let forgotten = Arc::new(Mutex::new(Vec::new()));
    let (s, f) = (stored.clone(), forgotten.clone());
    explorer.set_keychain(
        Arc::new(move |account, password| {
            s.lock()
                .unwrap()
                .push((account.to_string(), password.to_string()));
            Ok(())
        }),
        Arc::new(|_| Ok(None)),
        Arc::new(move |account| {
            f.lock().unwrap().push(account.to_string());
            Ok(())
        }),
    );
    explorer.set_file_picker(Arc::new(|_| None));
    explorer.refresh_connections(None, Some(&dir));
    Rig {
        explorer,
        probe,
        stored,
        forgotten,
        dir,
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
    panic!("timed out waiting for the worker");
}

fn fill_postgres(explorer: &mut DataExplorer, port: &str) {
    explorer.apply(Command::ConnectSetKind(ConnectKindView::Postgres));
    for (field, value) in [
        (ConnectField::Name, "crm"),
        (ConnectField::Port, port),
        (ConnectField::Database, "crm"),
        (ConnectField::User, "app"),
        (ConnectField::Password, PASSWORD),
    ] {
        explorer.apply(Command::ConnectSetField {
            field,
            value: value.to_string(),
        });
    }
}

fn json_file(dir: &Path) -> String {
    std::fs::read_to_string(dir.join(".crawrad").join("connections.json")).unwrap_or_default()
}

#[test]
fn connect_opens_the_dialog_on_the_grid_and_cancel_drops_the_form() {
    let mut r = rig("cancel", false);
    assert!(r.explorer.apply(Command::Connect).show_grid);
    fill_postgres(&mut r.explorer, "5432");
    let view = r.explorer.grid_view().connect.expect("dialog open");
    assert_eq!(view.url_preview, "postgres://app@localhost:5432/crm");
    assert!(view.password_set);
    assert!(!format!("{view:?}").contains(PASSWORD));
    r.explorer.apply(Command::ConnectCancel);
    assert!(r.explorer.grid_view().connect.is_none());
    r.explorer.apply(Command::Connect);
    let fresh = r.explorer.grid_view().connect.unwrap();
    assert!(!fresh.password_set);
    assert_eq!(fresh.name, "");
}

#[test]
fn test_writes_its_result_in_the_messages_strip() {
    let mut ok = rig("test-ok", false);
    ok.explorer.apply(Command::Connect);
    fill_postgres(&mut ok.explorer, "5432");
    ok.explorer.apply(Command::ConnectTest);
    assert!(ok.explorer.grid_view().connect.unwrap().busy);
    wait_pump(&mut ok.explorer);
    let view = ok.explorer.grid_view().connect.unwrap();
    assert!(!view.busy);
    let line = view.messages.last().unwrap();
    assert_eq!(line.verb, "TEST");
    assert!(
        line.text.starts_with("connected · 2 tables · "),
        "{}",
        line.text
    );
    let calls = ok.probe.calls.lock().unwrap().clone();
    assert!(
        calls[0].iter().any(|a| a.contains(PASSWORD)),
        "the probe dials with the password"
    );
    assert!(json_file(&ok.dir).is_empty(), "a test saves nothing");

    let mut bad = rig("test-bad", true);
    bad.explorer.apply(Command::Connect);
    fill_postgres(&mut bad.explorer, "5432");
    bad.explorer.apply(Command::ConnectTest);
    wait_pump(&mut bad.explorer);
    let line = bad.explorer.grid_view().connect.unwrap().messages[0].clone();
    assert_eq!(line.tone, Tone::Error);
    assert_eq!(line.text, "password authentication failed");
}

#[test]
fn a_bad_port_leaves_the_dialog_open_with_a_check_line() {
    let mut r = rig("bad-port", false);
    r.explorer.apply(Command::Connect);
    fill_postgres(&mut r.explorer, "port");
    r.explorer.apply(Command::ConnectSubmit);
    let view = r.explorer.grid_view().connect.expect("still open");
    let line = view.messages.last().unwrap();
    assert_eq!(line.verb, "CHECK");
    assert_eq!(line.text, "Port must be a number from 1 to 65535.");
    assert_eq!(line.tone, Tone::Error);
    assert!(r.probe.calls.lock().unwrap().is_empty());
}

#[test]
fn connect_saves_without_the_password_and_keeps_it_in_the_keychain() {
    let mut r = rig("save", false);
    r.explorer.apply(Command::Connect);
    fill_postgres(&mut r.explorer, "5432");
    r.explorer.apply(Command::ConnectSetRemember(true));
    r.explorer.apply(Command::ConnectSubmit);
    assert!(r.explorer.grid_view().connect.is_none(), "dialog closed");
    let text = json_file(&r.dir);
    assert!(text.contains("postgres://app@localhost:5432/crm"), "{text}");
    assert!(!text.contains(PASSWORD), "{text}");
    assert_eq!(
        r.stored.lock().unwrap().clone(),
        vec![("shop/crm".to_string(), PASSWORD.to_string())]
    );
    let entry = r
        .explorer
        .connections()
        .iter()
        .find(|c| c.name == "crm")
        .cloned()
        .expect("in the tree");
    assert_eq!(entry.url, "postgres://app@localhost:5432/crm");
    wait_pump(&mut r.explorer);
    assert!(r.explorer.tree(&entry.url).is_some(), "expanded and loaded");
    let calls = r.probe.calls.lock().unwrap().clone();
    assert!(calls[0].iter().any(|a| a.contains(PASSWORD)));
}

#[test]
fn a_duplicate_name_is_refused_after_a_reload() {
    let mut r = rig("dup", false);
    r.explorer.apply(Command::Connect);
    fill_postgres(&mut r.explorer, "5432");
    r.explorer.apply(Command::ConnectSubmit);
    let dir = r.dir.clone();
    r.explorer.refresh_connections(None, Some(&dir));
    r.explorer.apply(Command::Connect);
    fill_postgres(&mut r.explorer, "5432");
    r.explorer.apply(Command::ConnectSubmit);
    let line = r.explorer.grid_view().connect.unwrap().messages[0].clone();
    assert_eq!(line.text, "A connection named \"crm\" already exists.");
}

#[test]
fn mcp_connect_tests_saves_and_removes_without_showing_the_password() {
    let mut r = rig("mcp", false);
    let args = json!({
        "kind": "postgres", "name": "crm", "database": "crm", "user": "app",
        "password": PASSWORD, "remember": true, "test_only": true
    });
    let (answer, _) = data_tool::run(&mut r.explorer, None, "data.connect", &args).unwrap();
    let value = answer.unwrap();
    assert_eq!(value["saved"], false);
    assert!(!value.to_string().contains(PASSWORD));
    assert!(json_file(&r.dir).is_empty());

    let mut args = args;
    args["test_only"] = json!(false);
    let (answer, _) = data_tool::run(&mut r.explorer, None, "data.connect", &args).unwrap();
    let value = answer.unwrap();
    assert_eq!(value["url"], "postgres://app@localhost:5432/crm");
    assert!(!value.to_string().contains(PASSWORD));
    assert!(!json_file(&r.dir).contains(PASSWORD));

    let (list, _) = data_tool::run(&mut r.explorer, None, "data.connections", &json!({})).unwrap();
    assert!(list.unwrap().to_string().contains("\"saved\""));

    let (removed, _) = data_tool::run(
        &mut r.explorer,
        None,
        "data.remove_connection",
        &json!({ "name": "crm" }),
    )
    .unwrap();
    assert!(removed.is_ok());
    assert_eq!(r.forgotten.lock().unwrap().clone(), vec!["shop/crm"]);
    assert!(!json_file(&r.dir).contains("crm"));
}

#[test]
fn mcp_connect_refuses_a_failed_test_and_a_bad_field() {
    let mut r = rig("mcp-bad", true);
    let args =
        json!({ "kind": "postgres", "name": "crm", "database": "crm", "password": PASSWORD });
    let (answer, _) = data_tool::run(&mut r.explorer, None, "data.connect", &args).unwrap();
    let why = answer.unwrap_err();
    assert!(why.contains("password authentication failed"), "{why}");
    assert!(!why.contains(PASSWORD));
    assert!(json_file(&r.dir).is_empty());

    let args = json!({ "kind": "oracle", "name": "x" });
    let (answer, _) = data_tool::run(&mut r.explorer, None, "data.connect", &args).unwrap();
    assert!(answer.unwrap_err().contains("Unknown connection kind"));
}

#[test]
fn mcp_remove_refuses_a_form_connection() {
    let mut r = rig("mcp-form", false);
    let mut doc = crawrad_ir::Document::new("form_main", "Form");
    let node = crawrad_ir::Node::new("conn1", "Connection")
        .with_prop("url", crawrad_ir::Value::Str("sqlite://contacts.db".into()));
    doc.nodes.insert("conn1".to_string(), node);
    let dir = r.dir.clone();
    let (answer, _) = data_tool::run(
        &mut r.explorer,
        Some((Some(&doc), Some(dir.as_path()))),
        "data.remove_connection",
        &json!({ "name": "conn1" }),
    )
    .unwrap();
    assert!(answer.unwrap_err().contains("delete the component"));
}

#[test]
fn a_second_connection_to_the_same_database_is_refused() {
    let mut r = rig("same-db", false);
    let doc = crawrad_ir::Document::new("form_main", "Form");
    let node = crawrad_ir::Node::new("conn1", "Connection")
        .with_prop("url", crawrad_ir::Value::Str("sqlite://contacts.db".into()));
    let mut doc = doc;
    doc.nodes.insert("conn1".to_string(), node);
    let dir = r.dir.clone();
    r.explorer.refresh_connections(Some(&doc), Some(&dir));
    r.explorer.apply(Command::Connect);
    for (field, value) in [
        (ConnectField::Name, "contacts2"),
        (ConnectField::File, "contacts.db"),
    ] {
        r.explorer.apply(Command::ConnectSetField {
            field,
            value: value.to_string(),
        });
    }
    r.explorer.apply(Command::ConnectSubmit);
    let view = r.explorer.grid_view().connect.expect("still open");
    assert_eq!(
        view.messages.last().unwrap().text,
        "This database is already connected as \"conn1\"."
    );
    assert!(json_file(&r.dir).is_empty());
}

#[test]
fn a_saved_entry_hidden_behind_a_form_connection_can_still_be_removed() {
    let mut r = rig("shadowed", false);
    std::fs::create_dir_all(r.dir.join(".crawrad")).unwrap();
    std::fs::write(
        r.dir.join(".crawrad").join("connections.json"),
        r#"[{"name":"old","url":"sqlite://contacts.db","remember":false}]"#,
    )
    .unwrap();
    let mut doc = crawrad_ir::Document::new("form_main", "Form");
    doc.nodes.insert(
        "conn1".to_string(),
        crawrad_ir::Node::new("conn1", "Connection")
            .with_prop("url", crawrad_ir::Value::Str("sqlite://contacts.db".into())),
    );
    let dir = r.dir.clone();
    r.explorer.refresh_connections(Some(&doc), Some(&dir));
    assert!(r.explorer.connections().iter().all(|c| c.name != "old"));
    assert!(r.explorer.remove_connection("old").is_ok());
    assert!(!json_file(&r.dir).contains("old"));
    assert!(r.explorer.connections().iter().any(|c| c.name == "conn1"));
}
