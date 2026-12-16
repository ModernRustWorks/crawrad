//! Plain view-model types shared between `crawrad-host` and the UI widgets.

use std::collections::BTreeSet;

use crate::command::ConnectKindView;

/// Kind of row in the Data Explorer connection tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeRowKind {
    Connection,
    Group,
    Table,
    Column { pk: bool, not_null: bool },
    Query,
    NewQuery,
}

/// One schema-check problem on a query tab, with byte offsets into `sql`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryProblemView {
    pub message: String,
    pub start: usize,
    pub end: usize,
}

/// Token classification for SQL syntax highlighting in a query tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SqlHighlightKind {
    Keyword,
    Parameter,
}

/// One syntax-highlighted span in a query tab's SQL, by byte offsets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SqlHighlight {
    pub start: usize,
    pub end: usize,
    pub kind: SqlHighlightKind,
}

/// Visual tone of a line in the query tab's Messages pane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Normal,
    Error,
    Warning,
}

/// One line in a query tab's Messages pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageLine {
    pub at: String,
    pub verb: String,
    pub text: String,
    pub tone: Tone,
}

impl MessageLine {
    /// Formats the line with aligned time, verb, and text columns.
    pub fn format_line(&self) -> String {
        format!("{:<8}  {:<8} {}", self.at, self.verb, self.text)
    }
}

/// Plain snapshot of the active query tab for the Data Grid widget.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QueryView {
    pub sql: String,
    pub connection_label: String,
    pub highlights: Vec<SqlHighlight>,
    pub problems: Vec<QueryProblemView>,
    /// `(name, value)` in first-appearance order.
    pub params: Vec<(String, String)>,
    /// First keyword when confirmation is pending before execution.
    pub confirm_keyword: Option<String>,
    /// Formatted `portadb_derive::query!(...)` string for Copy-as-macro.
    pub macro_text: String,
    pub running: bool,
    pub messages: Vec<MessageLine>,
}

/// One flattened row in the Data Explorer tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRow {
    pub depth: u8,
    pub label: String,
    pub detail: String,
    pub kind: TreeRowKind,
    pub expanded: bool,
    pub selected: bool,
}

/// Plain snapshot of the Connect-to-database modal dialog.
///
/// Never carries the password itself — only whether one has been entered.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConnectView {
    pub kind: ConnectKindView,
    pub name: String,
    pub file: String,
    pub host: String,
    pub port: String,
    pub database: String,
    pub user: String,
    pub password_set: bool,
    pub remember: bool,
    pub url_preview: String,
    pub note: String,
    pub messages: Vec<MessageLine>,
    pub busy: bool,
}

/// Plain snapshot of the active table tab for the Data Grid widget.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridView {
    pub columns: Vec<String>,
    pub key: Vec<String>,
    pub rows: Vec<Vec<Option<String>>>,
    pub pending_cells: BTreeSet<(usize, usize)>,
    pub pending_rows: BTreeSet<usize>,
    pub deleted_rows: BTreeSet<usize>,
    pub filters: Vec<(String, usize, String)>,
    pub pending_count: usize,
    pub footer: String,
    pub last_error: Option<String>,
    /// One tab per open table, by name, in the order they were opened.
    pub tabs: Vec<String>,
    /// The tab shown.
    pub active_tab: usize,
    /// The tabs holding changes not saved yet.
    pub dirty_tabs: BTreeSet<usize>,
    /// Present when the active tab is a query tab rather than a table tab.
    pub query: Option<QueryView>,
    /// Present when the Connect-to-database modal is open.
    pub connect: Option<ConnectView>,
}
