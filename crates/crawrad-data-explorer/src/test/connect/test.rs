use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crawrad_ir::Document;

use crate::{
    ConnectForm, ConnectKind, ConnectionOrigin, Probe, SavedConnection, SecretProbe, connections,
    load_saved, save_saved, strip_url_password, with_url_password,
};

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "crawrad-connect-{tag}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn server_form(kind: ConnectKind) -> ConnectForm {
    let mut form = ConnectForm::default();
    form.set_kind(kind);
    form.name = "crm".to_string();
    form.database = "crm".to_string();
    form.user = "app".to_string();
    form.password = "s3cr:t@x".to_string();
    form
}

#[test]
fn url_and_dial_url_per_kind() {
    let pg = server_form(ConnectKind::Postgres);
    assert_eq!(pg.url(), "postgres://app@localhost:5432/crm");
    assert_eq!(
        pg.dial_url(),
        "postgres://app:s3cr%3At%40x@localhost:5432/crm"
    );
    assert_eq!(
        server_form(ConnectKind::MySql).url(),
        "mysql://app@localhost:3306/crm"
    );
    assert_eq!(
        server_form(ConnectKind::SqlServer).url(),
        "mssql://app@localhost:1433/crm"
    );
    let mut firebird = server_form(ConnectKind::Firebird);
    firebird.database = "C:/data/crm.fdb".to_string();
    assert_eq!(
        firebird.url(),
        "firebird://app@localhost:3050/C:/data/crm.fdb"
    );
    firebird.database = "/data/crm.fdb".to_string();
    assert_eq!(firebird.url(), "firebird://app@localhost:3050/data/crm.fdb");
    assert!(firebird.note().contains("an alias or a path"));
}

#[test]
fn url_without_user_and_with_unsafe_user() {
    let mut form = server_form(ConnectKind::Postgres);
    form.user = String::new();
    form.password = String::new();
    assert_eq!(form.url(), "postgres://localhost:5432/crm");
    form.user = "dom\\me".to_string();
    assert_eq!(form.url(), "postgres://dom%5Cme@localhost:5432/crm");
}

#[test]
fn sqlite_url_keeps_a_relative_file_and_never_a_password() {
    let form = ConnectForm {
        name: "contacts".to_string(),
        file: "data/contacts.db".to_string(),
        password: "ignored".to_string(),
        ..ConnectForm::default()
    };
    assert_eq!(form.url(), "sqlite://data/contacts.db");
    assert_eq!(form.dial_url(), "sqlite://data/contacts.db");
    assert_eq!(form.note(), "Saved in the project.");
}

#[test]
fn kind_change_replaces_only_a_default_port() {
    let mut form = ConnectForm::default();
    form.set_kind(ConnectKind::Postgres);
    assert_eq!(form.port, "5432");
    form.set_kind(ConnectKind::MySql);
    assert_eq!(form.port, "3306");
    form.port = "6000".to_string();
    form.set_kind(ConnectKind::SqlServer);
    assert_eq!(form.port, "6000");
}

#[test]
fn check_reports_the_first_problem() {
    let existing = vec!["CRM".to_string()];
    let mut form = server_form(ConnectKind::Postgres);
    form.name = " ".to_string();
    assert_eq!(form.check(&[]), Err("Name is required.".to_string()));
    form.name = "crm".to_string();
    assert_eq!(
        form.check(&existing),
        Err("A connection named \"crm\" already exists.".to_string())
    );
    form.host = String::new();
    assert_eq!(form.check(&[]), Err("Host is required.".to_string()));
    form.host = "db".to_string();
    for bad in ["", "0", "70000", "abc"] {
        form.port = bad.to_string();
        assert_eq!(
            form.check(&[]),
            Err("Port must be a number from 1 to 65535.".to_string()),
            "{bad}"
        );
    }
    form.port = "5432".to_string();
    form.database = String::new();
    assert_eq!(form.check(&[]), Err("Database is required.".to_string()));
    form.database = "crm".to_string();
    assert_eq!(form.check(&[]), Ok(()));

    let lite = ConnectForm {
        name: "x".to_string(),
        ..ConnectForm::default()
    };
    assert_eq!(lite.check(&[]), Err("File is required.".to_string()));
}

#[test]
fn password_strip_and_inject_round_trip() {
    assert_eq!(
        strip_url_password("postgres://app:pw@h:1/d"),
        "postgres://app@h:1/d"
    );
    assert_eq!(strip_url_password("postgres://:pw@h/d"), "postgres://h/d");
    assert_eq!(strip_url_password("sqlite://a:b@c.db"), "sqlite://a:b@c.db");
    assert_eq!(
        with_url_password("postgres://app@h:1/d", "p w"),
        "postgres://app:p%20w@h:1/d"
    );
    assert_eq!(with_url_password("sqlite://x.db", "pw"), "sqlite://x.db");
}

#[test]
fn saved_connections_never_reach_the_disk_with_a_password() {
    let dir = scratch("save");
    let list = vec![SavedConnection {
        name: "crm".to_string(),
        url: "postgres://app:topsecret@localhost:5432/crm".to_string(),
        remember: true,
    }];
    save_saved(&dir, &list).unwrap();
    let text = std::fs::read_to_string(dir.join(".crawrad").join("connections.json")).unwrap();
    assert!(!text.contains("topsecret"), "{text}");
    let back = load_saved(&dir);
    assert_eq!(back[0].url, "postgres://app@localhost:5432/crm");
    assert!(back[0].remember);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn load_saved_of_a_missing_or_corrupt_file_is_empty() {
    let dir = scratch("load");
    assert!(load_saved(&dir).is_empty());
    std::fs::create_dir_all(dir.join(".crawrad")).unwrap();
    std::fs::write(dir.join(".crawrad").join("connections.json"), "{ not json").unwrap();
    assert!(load_saved(&dir).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn saved_connections_join_the_list_with_their_origin() {
    let doc = Document::new("form_main", "Form");
    let project = std::path::Path::new("/work/app");
    let saved = vec![
        SavedConnection {
            name: "contacts".to_string(),
            url: "sqlite://contacts.db".to_string(),
            remember: false,
        },
        SavedConnection {
            name: "crm".to_string(),
            url: "postgres://app@localhost:5432/crm".to_string(),
            remember: true,
        },
    ];
    let added = vec!["postgres://app@localhost:5432/crm".to_string()];
    let list = connections(&doc, Some(project), &added, &saved);
    assert_eq!(list.len(), 2, "the added duplicate is dropped");
    assert_eq!(list[0].name, "contacts");
    assert_eq!(list[0].url, "sqlite:///work/app/contacts.db");
    assert_eq!(list[0].origin, ConnectionOrigin::Saved);
    assert_eq!(list[1].name, "crm");
    assert_eq!(list[1].origin, ConnectionOrigin::Saved);
}

struct Echo(Mutex<Vec<Vec<String>>>);

impl Probe for Echo {
    fn call(&self, args: &[&str]) -> Result<String, String> {
        self.0
            .lock()
            .unwrap()
            .push(args.iter().map(|a| (*a).to_string()).collect());
        Ok(String::new())
    }
}

#[test]
fn secret_probe_swaps_only_the_known_url() {
    let echo = Arc::new(Echo(Mutex::new(Vec::new())));
    let secrets = Arc::new(Mutex::new(BTreeMap::from([(
        "postgres://app@h/d".to_string(),
        "postgres://app:pw@h/d".to_string(),
    )])));
    let probe = SecretProbe::new(echo.clone(), secrets);
    probe
        .call(&["snapshot", "postgres://app@h/d", "postgres://other@h/d"])
        .unwrap();
    assert_eq!(
        echo.0.lock().unwrap()[0],
        vec![
            "snapshot".to_string(),
            "postgres://app:pw@h/d".to_string(),
            "postgres://other@h/d".to_string()
        ]
    );
}
