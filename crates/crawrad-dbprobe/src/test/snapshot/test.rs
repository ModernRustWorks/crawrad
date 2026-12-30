use super::*;
use portadb_core::schema_snapshot::SchemaSnapshot;

#[test]
fn snapshot_and_answer_read_tables_and_columns_in_order() {
    let db_path =
        std::env::temp_dir().join(format!("test_probe_snapshot_{}.db", std::process::id()));
    let _ = std::fs::remove_file(&db_path);
    let url = format!("sqlite://{}", db_path.to_string_lossy());

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let engine = portadb::Engine::connect(&portadb::ConnectOptions::new(&url))
            .await
            .unwrap();
        for sql in [
            "CREATE TABLE clients (id INTEGER PRIMARY KEY, name TEXT NOT NULL, active INTEGER);",
            "CREATE TABLE orders (id INTEGER PRIMARY KEY, client_id INTEGER NOT NULL, total REAL);",
        ] {
            engine.execute(sql, &portadb::params![]).await.unwrap();
        }
    });

    let snap = snapshot(&url).unwrap();
    assert_eq!(snap.dialect, "sqlite");
    assert_eq!(snap.tables.len(), 2);

    let clients = snap.table("clients").unwrap();
    let client_cols: Vec<(&str, &str, bool)> = clients
        .columns
        .iter()
        .map(|c| (c.name.as_str(), c.kind.as_str(), c.nullable))
        .collect();
    assert_eq!(
        client_cols,
        vec![
            ("id", "INTEGER", true),
            ("name", "TEXT", false),
            ("active", "INTEGER", true),
        ]
    );

    let orders = snap.table("orders").unwrap();
    let order_cols: Vec<(&str, &str, bool)> = orders
        .columns
        .iter()
        .map(|c| (c.name.as_str(), c.kind.as_str(), c.nullable))
        .collect();
    assert_eq!(
        order_cols,
        vec![
            ("id", "INTEGER", true),
            ("client_id", "INTEGER", false),
            ("total", "REAL", true),
        ]
    );

    let (code, json) = answer(&["--url".to_string(), url.clone(), "--snapshot".to_string()]);
    assert_eq!(code, 0, "{json}");
    let parsed = SchemaSnapshot::from_json(&json).unwrap();
    assert_eq!(parsed, snap);

    let _ = std::fs::remove_file(&db_path);
}

#[test]
fn snapshot_allows_an_empty_database() {
    let db_path = std::env::temp_dir().join(format!(
        "test_probe_snapshot_empty_{}.db",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&db_path);
    let url = format!("sqlite://{}", db_path.to_string_lossy());

    // An empty file is an empty SQLite database; the probe refuses a MISSING
    // one on purpose, so it never creates a database in the user's project.
    std::fs::write(&db_path, b"").unwrap();

    let snap = snapshot(&url).unwrap();
    assert_eq!(snap.dialect, "sqlite");
    assert!(snap.tables.is_empty());

    let _ = std::fs::remove_file(&db_path);
}

/// The snapshot's dialect follows the url's scheme for every engine the
/// probe reaches: a `mariadb://` url is MySQL's syntax, an `mssql://` or
/// `sqlserver://` one is SQL Server's (#288).
#[test]
fn the_dialect_follows_every_scheme() {
    for (url, dialect) in [
        ("sqlite://shop.db", "sqlite"),
        ("postgres://h/db", "postgres"),
        ("postgresql://h/db", "postgres"),
        ("mysql://h/db", "mysql"),
        ("mariadb://h/db", "mysql"),
        ("mssql://h/db", "mssql"),
        ("sqlserver://h/db", "mssql"),
        ("firebird://h/db", "firebird"),
        ("redis://h", ""),
    ] {
        assert_eq!(dialect_from_url(url), dialect, "{url}");
    }
}
