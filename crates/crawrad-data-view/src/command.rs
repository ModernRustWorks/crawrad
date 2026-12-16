//! User commands emitted by the Data Explorer widgets and handled by `crawrad-host`.

use crate::view::QueryPane;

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
    /// Show the table or query tab at this index.
    SelectTab(usize),
    /// Close the table or query tab at this index; refused while a table tab holds unsaved changes.
    CloseTab(usize),
    /// Open a new query tab on `connection`.
    NewQuery {
        connection: String,
    },
    /// Open a new query tab for the connection at tree row `usize`.
    NewQueryRow(usize),
    /// Select the query tab at tree row `usize`.
    SelectQueryRow(usize),
    /// Update the active query tab's SQL text.
    SetSql {
        sql: String,
    },
    /// Update a parameter value on the active query tab.
    SetParam {
        name: String,
        value: String,
    },
    /// Execute the active query tab's SQL (or arm/confirm non-SELECT confirmation).
    RunQuery,
    /// Switch the active query tab's lower pane between Results and Output.
    ShowQueryPane {
        pane: QueryPane,
    },
}
