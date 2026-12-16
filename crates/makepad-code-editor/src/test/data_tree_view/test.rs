use crawrad_data_view::{TreeRow, TreeRowKind};

use crate::data_tree_view::row_layout;

#[test]
fn connection_row_is_bold_with_dot_detail() {
    let row = TreeRow {
        depth: 0,
        label: "conn1".into(),
        detail: "SQLite · contacts.db".into(),
        kind: TreeRowKind::Connection,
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
    let row = TreeRow {
        depth: 3,
        label: "id".into(),
        detail: "INTEGER NOT NULL".into(),
        kind: TreeRowKind::Column {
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
    let group = TreeRow {
        depth: 1,
        label: "Tables (2)".into(),
        detail: String::new(),
        kind: TreeRowKind::Group,
        expanded: true,
        selected: false,
    };
    assert_eq!(row_layout(&group).indent, 16.0);

    let table = TreeRow {
        depth: 2,
        label: "contacts".into(),
        detail: "8 rows".into(),
        kind: TreeRowKind::Table,
        expanded: false,
        selected: true,
    };
    let layout = row_layout(&table);
    assert!(layout.selected_table);
    assert_eq!(layout.detail_text, "· 8 rows");
    assert_eq!(layout.indent, 32.0);
}

#[test]
fn every_column_of_a_table_shares_the_width_of_its_longest_name() {
    use crate::data_tree_view::{CODE_CHAR_WIDTH, column_name_widths};
    let row = |label: &str, kind: TreeRowKind| TreeRow {
        depth: if matches!(kind, TreeRowKind::Column { .. }) {
            3
        } else {
            2
        },
        label: label.into(),
        detail: String::new(),
        kind,
        expanded: false,
        selected: false,
    };
    let col = |label: &str| {
        row(
            label,
            TreeRowKind::Column {
                pk: false,
                not_null: false,
            },
        )
    };
    let rows = vec![
        row("contacts", TreeRowKind::Table),
        col("id"),
        col("email_address"),
        col("city"),
        row("orders", TreeRowKind::Table),
        col("id"),
        col("total"),
    ];
    let w = column_name_widths(&rows);
    assert_eq!(w[0], 0.0, "a table row has no name column");
    assert_eq!(w[1], w[2]);
    assert_eq!(w[2], w[3]);
    assert!(w[2] >= 13.0 * CODE_CHAR_WIDTH, "fits the longest name");
    assert!(w[5] < w[1], "each table measures its own columns");
    assert_eq!(w[5], w[6]);
}
