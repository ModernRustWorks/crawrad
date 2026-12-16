//! User commands emitted by the Data Explorer widgets and handled by `crawrad-host`.

/// A user gesture from either the connection tree or the table grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    ToggleRow(usize),
    OpenTable(usize),
    Connect,
    Refresh,
    InsertRow,
    DeleteRow(usize),
    RemoveFilter(usize),
    AddFilter {
        column: String,
        op_index: usize,
        value: String,
    },
    Edit {
        row: usize,
        column: String,
        text: String,
    },
    Save,
    Discard,
}
