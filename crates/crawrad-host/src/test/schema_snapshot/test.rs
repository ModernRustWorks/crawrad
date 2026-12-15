use super::*;
use crawrad_ir::Node;
use portadb_core::schema_snapshot::{ColumnSnapshot, TableSnapshot};

fn doc_with_connections(urls: &[Option<&str>]) -> Document {
    let mut doc = Document::new("form_main", "Form");
    for (idx, url) in urls.iter().enumerate() {
        let mut node = Node::new(format!("conn{}", idx + 1), "Connection");
        if let Some(u) = url {
            node.props.insert("url".into(), Value::Str((*u).into()));
        }
        doc.add_child("form_main", node).unwrap();
    }
    doc
}

#[test]
fn connection_url_handles_none_one_equal_and_different() {
    let empty_doc = doc_with_connections(&[]);
    assert_eq!(
        connection_url(&empty_doc).unwrap_err(),
        "the form has no Connection with a url"
    );

    let blank_doc = doc_with_connections(&[Some("   "), None]);
    assert_eq!(
        connection_url(&blank_doc).unwrap_err(),
        "the form has no Connection with a url"
    );

    let one_doc = doc_with_connections(&[Some("  sqlite://shop.db  ")]);
    assert_eq!(connection_url(&one_doc).unwrap(), "sqlite://shop.db");

    let two_equal_doc =
        doc_with_connections(&[Some("sqlite://shop.db"), Some(" sqlite://shop.db ")]);
    assert_eq!(connection_url(&two_equal_doc).unwrap(), "sqlite://shop.db");

    let two_different_doc =
        doc_with_connections(&[Some("sqlite://shop.db"), Some("postgres://localhost/crm")]);
    let err = connection_url(&two_different_doc).unwrap_err();
    assert_eq!(
        err,
        "the form has more than one database: sqlite://shop.db, postgres://localhost/crm"
    );
}

#[test]
fn write_handles_error_good_snapshot_and_invalid_text() {
    let dir = std::env::temp_dir().join(format!("crawrad_snapshot_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let err_answer = r#"{"error":"database file not found: shop.db"}"#;
    assert_eq!(
        write(&dir, err_answer).unwrap_err(),
        "database file not found: shop.db"
    );
    assert!(!dir.join(SNAPSHOT_FILE).exists());

    assert!(write(&dir, "not json at all").is_err());
    assert!(!dir.join(SNAPSHOT_FILE).exists());

    let mut snap = SchemaSnapshot::new("sqlite");
    snap.tables.insert(
        "clients".to_string(),
        TableSnapshot {
            columns: vec![ColumnSnapshot {
                name: "id".to_string(),
                kind: "INTEGER".to_string(),
                nullable: true,
            }],
        },
    );
    let good_json = snap.to_json();
    let (written_path, count) = write(&dir, &good_json).unwrap();
    assert_eq!(written_path, dir.join(SNAPSHOT_FILE));
    assert_eq!(count, 1);

    let disk_text = std::fs::read_to_string(&written_path).unwrap();
    assert_eq!(SchemaSnapshot::from_json(&disk_text).unwrap(), snap);

    let _ = std::fs::remove_dir_all(&dir);
}
