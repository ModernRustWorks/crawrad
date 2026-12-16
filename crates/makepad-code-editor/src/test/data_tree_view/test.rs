use crate::data_tree_view::{DataTreeRow, DataTreeRowKind, row_layout};

#[test]
fn connection_row_is_bold_with_dot_detail() {
    let row = DataTreeRow {
        depth: 0,
        label: "conn1".into(),
        detail: "SQLite · contacts.db".into(),
        kind: DataTreeRowKind::Connection,
        expanded: true,
        selected: false,
    };
    let layout = row_layout(&row);
    assert!(layout.bold);
    assert!(!layout.mono);
    assert!(layout.show_chevron);
    assert!(!layout.show_pk);
    assert_eq!(layout.detail_text, "· SQLite · contacts.db");
    assert_eq!(layout.indent, 0.0);
}

#[test]
fn column_row_shows_pk_and_is_monospace() {
    let row = DataTreeRow {
        depth: 3,
        label: "id".into(),
        detail: "INTEGER NOT NULL".into(),
        kind: DataTreeRowKind::Column {
            pk: true,
            not_null: true,
        },
        expanded: false,
        selected: false,
    };
    let layout = row_layout(&row);
    assert!(layout.mono);
    assert!(!layout.bold);
    assert!(!layout.show_chevron);
    assert!(layout.show_pk);
    assert_eq!(layout.detail_text, "INTEGER NOT NULL");
    assert_eq!(layout.indent, 52.0);
}

#[test]
fn group_and_table_indents() {
    let group = DataTreeRow {
        depth: 1,
        label: "Tables (2)".into(),
        detail: String::new(),
        kind: DataTreeRowKind::Group,
        expanded: true,
        selected: false,
    };
    assert_eq!(row_layout(&group).indent, 16.0);

    let table = DataTreeRow {
        depth: 2,
        label: "contacts".into(),
        detail: "8 rows".into(),
        kind: DataTreeRowKind::Table,
        expanded: false,
        selected: true,
    };
    let layout = row_layout(&table);
    assert!(layout.selected_table);
    assert_eq!(layout.detail_text, "· 8 rows");
    assert_eq!(layout.indent, 32.0);
}
