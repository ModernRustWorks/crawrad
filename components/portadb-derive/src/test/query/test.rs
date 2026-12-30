use super::*;
use portadb_core::schema_snapshot::{ColumnSnapshot, SchemaSnapshot, TableSnapshot};
use proc_macro2::Span;

fn contacts_json() -> String {
    let mut snapshot = SchemaSnapshot::new("sqlite");
    snapshot.tables.insert(
        "contacts".to_owned(),
        TableSnapshot {
            columns: vec![
                ColumnSnapshot {
                    name: "id".to_owned(),
                    kind: "INTEGER".to_owned(),
                    nullable: false,
                },
                ColumnSnapshot {
                    name: "name".to_owned(),
                    kind: "TEXT".to_owned(),
                    nullable: true,
                },
            ],
        },
    );
    snapshot.to_json()
}

#[test]
fn valid_query_expands_to_block_with_include_bytes_and_literal() {
    let sql = LitStr::new(
        "SELECT id, name FROM contacts WHERE id = :id",
        Span::call_site(),
    );
    let output = expand_query(&sql, Ok(contacts_json())).to_string();
    assert!(output.contains("include_bytes"), "got: {output}");
    assert!(
        output.contains("SELECT id, name FROM contacts WHERE id = :id"),
        "got: {output}"
    );
}

#[test]
fn missing_snapshot_emits_no_schema_snapshot_error() {
    let sql = LitStr::new("SELECT id FROM contacts", Span::call_site());
    let output = expand_query(
        &sql,
        Err("no schema snapshot at /tmp/portadb-schema.json: take one in the IDE with Project > Refresh Schema Snapshot".to_owned()),
    )
    .to_string();
    assert!(output.contains("no schema snapshot"), "got: {output}");
}

#[test]
fn unknown_column_emits_mismatch_error_naming_column() {
    let sql = LitStr::new("SELECT phone FROM contacts", Span::call_site());
    let output = expand_query(&sql, Ok(contacts_json())).to_string();
    assert!(
        output.contains("the SQL does not match the schema snapshot"),
        "got: {output}"
    );
    assert!(output.contains("phone"), "got: {output}");
    assert!(!output.contains("\\n"), "in one line, got: {output}");
}
