//! Unit tests for compile-time SQL schema check emission (#154).

use super::*;
use crawrad_ir::{Document, Node, Value};

#[test]
fn dataset_with_table_and_fields_lists_columns() {
    let mut doc = Document::new("form_main", "Form");
    let mut dst = Node::new("dst1", "Dataset");
    dst.props
        .insert("table".into(), Value::Str("contacts".into()));
    doc.add_child("form_main", dst).unwrap();

    for (id, column) in [("field1", "id"), ("field2", "name")] {
        let mut field = Node::new(id, "Field");
        field
            .props
            .insert("field".into(), Value::Str(column.into()));
        doc.add_child("dst1", field).unwrap();
    }

    assert_eq!(checks(&doc), vec!["SELECT id, name FROM contacts"]);
}

#[test]
fn dataset_with_table_and_no_fields_selects_star() {
    let mut doc = Document::new("form_main", "Form");
    let mut dst = Node::new("dst1", "Dataset");
    dst.props
        .insert("table".into(), Value::Str("contacts".into()));
    doc.add_child("form_main", dst).unwrap();

    assert_eq!(checks(&doc), vec!["SELECT * FROM contacts"]);
}

#[test]
fn dataset_sql_wins_over_table_and_escapes_literal() {
    let mut doc = Document::new("form_main", "Form");
    let mut dst = Node::new("dst1", "Dataset");
    dst.props
        .insert("table".into(), Value::Str("ignored_table".into()));
    dst.props.insert(
        "sql".into(),
        Value::Str("SELECT id FROM contacts WHERE kind = \"vip\" AND id = :id".into()),
    );
    doc.add_child("form_main", dst).unwrap();

    let _scope = SchemaCheckScope::new(true);
    let code = checks_code(&doc);
    assert!(
        code.contains("const _: &str = portadb_derive::query!(\"SELECT id FROM contacts WHERE kind = \\\"vip\\\" AND id = :id\");"),
        "unexpected checks_code output:\n{code}"
    );
}

#[test]
fn checks_code_is_empty_when_disabled_or_without_datasets() {
    let mut with_dataset = Document::new("form_main", "Form");
    let mut dst = Node::new("dst1", "Dataset");
    dst.props
        .insert("table".into(), Value::Str("contacts".into()));
    with_dataset.add_child("form_main", dst).unwrap();

    {
        let _off = SchemaCheckScope::new(false);
        assert!(checks_code(&with_dataset).is_empty());
    }

    let empty_doc = Document::new("form_main", "Form");
    {
        let _on = SchemaCheckScope::new(true);
        assert!(checks_code(&empty_doc).is_empty());
    }
}

#[test]
fn scope_restores_previous_value_on_drop() {
    let _outer = SchemaCheckScope::new(false);
    assert!(!schema_check());
    {
        let _inner = SchemaCheckScope::new(true);
        assert!(schema_check());
    }
    assert!(!schema_check());
}

#[test]
fn the_snapshot_file_name_is_portadb_s() {
    assert_eq!(
        SCHEMA_SNAPSHOT_FILE,
        portadb_core::schema_snapshot::SNAPSHOT_FILE
    );
}
