//! Plain view-model types shared between `crawrad-host` and the UI widgets.

use std::collections::BTreeSet;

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

/// Which lower pane is shown on a query tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QueryPane {
    #[default]
    Results,
    Output,
}

/// One formatted run-log line in a query tab's Output pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputLineView {
    pub text: String,
    pub error: bool,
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
    pub output: Vec<OutputLineView>,
    pub pane: QueryPane,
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
}
