//! User commands emitted by the Data Explorer widgets and handled by `crawrad-host`.

/// Database kind selectable in the Connect dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConnectKindView {
    #[default]
    Sqlite,
    Postgres,
    MySql,
    SqlServer,
    Firebird,
}

/// Editable text field in the Connect dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectField {
    Name,
    File,
    Host,
    Port,
    Database,
    User,
    Password,
}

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
    /// Select a database kind in the Connect dialog.
    ConnectSetKind(ConnectKindView),
    /// Update one text field in the Connect dialog.
    ConnectSetField {
        field: ConnectField,
        value: String,
    },
    /// Toggle whether the Connect dialog remembers the password in the OS keychain.
    ConnectSetRemember(bool),
    /// Open the native file picker for a SQLite database file.
    ConnectBrowse,
    /// Test the connection configured in the Connect dialog.
    ConnectTest,
    /// Close the Connect dialog and discard its form.
    ConnectCancel,
    /// Save and open the connection configured in the Connect dialog.
    ConnectSubmit,
}
