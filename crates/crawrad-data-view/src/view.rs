//! Plain view-model types shared between `crawrad-host` and the UI widgets.

use std::collections::BTreeSet;

/// Kind of row in the Data Explorer connection tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeRowKind {
    Connection,
    Group,
    Table,
    Column { pk: bool, not_null: bool },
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
}
