//! Host state and background worker orchestration for the Data Explorer.
//!
//! Owns discovered connections, schema trees, open table tabs, and pending
//! mutations. All `crawrad-dbprobe` calls run on background worker threads and
//! report back via [`DataExplorer::pump`].

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use crawrad_data_explorer::{
    Change, Command, ConnectionEntry, Filter, FilterOp, GridView, MessageLine, OutputLine, Page,
    Probe, ProcessProbe, QueryProblemView, QueryResult, QueryTab, QueryView, SavedConnection,
    SecretProbe, SqlClass, TableTab, Tone, Tree, TreeRow, TreeRowKind, connections, load_saved,
    probe_next_to_the_ide, sql_highlights,
};
use crawrad_data_explorer::{SqlHighlight, SqlHighlightKind};
use crawrad_ir::Document;
use portadb_core::{Database, dialect_for};

mod connect;

use connect::{ConnectState, default_file_picker};

struct MissingProbe;

impl Probe for MissingProbe {
    fn call(&self, _args: &[&str]) -> Result<String, String> {
        Err(crate::dataset_columns::PROBE_NOT_FOUND.to_string())
    }
}

enum WorkerResult {
    Snapshot {
        url: String,
        result: Result<Tree, String>,
    },
    Page {
        connection: String,
        table: String,
        result: Result<TableTab, String>,
    },
    Save {
        connection: String,
        table: String,
        result: Result<(TableTab, usize), String>,
    },
    Query {
        id: usize,
        result: Result<QueryResult, String>,
    },
    ConnectTest {
        result: Result<usize, String>,
        elapsed_ms: u128,
    },
}

type KeychainStoreFn = Arc<dyn Fn(&str, &str) -> Result<(), String> + Send + Sync>;
type KeychainLoadFn = Arc<dyn Fn(&str) -> Result<Option<String>, String> + Send + Sync>;
type KeychainForgetFn = Arc<dyn Fn(&str) -> Result<(), String> + Send + Sync>;
type FilePickerFn = Arc<dyn Fn(Option<&Path>) -> Option<PathBuf> + Send + Sync>;

#[derive(Clone, Copy)]
enum GroupKind {
    Tables,
    Queries,
}

struct RowTarget {
    kind: TreeRowKind,
    connection: String,
    table: Option<String>,
    group: Option<GroupKind>,
    tab_id: Option<usize>,
}

struct QueryTabState {
    id: usize,
    name: String,
    tab: QueryTab,
    confirm_pending: bool,
    running: bool,
}

enum ExplorerTab {
    Table(TableTab),
    Query(QueryTabState),
}

impl ExplorerTab {
    fn title(&self) -> &str {
        match self {
            Self::Table(t) => &t.table,
            Self::Query(q) => &q.name,
        }
    }

    fn as_table(&self) -> Option<&TableTab> {
        match self {
            Self::Table(t) => Some(t),
            Self::Query(_) => None,
        }
    }

    fn as_table_mut(&mut self) -> Option<&mut TableTab> {
        match self {
            Self::Table(t) => Some(t),
            Self::Query(_) => None,
        }
    }

    fn as_query(&self) -> Option<&QueryTabState> {
        match self {
            Self::Query(q) => Some(q),
            Self::Table(_) => None,
        }
    }

    fn as_query_mut(&mut self) -> Option<&mut QueryTabState> {
        match self {
            Self::Query(q) => Some(q),
            Self::Table(_) => None,
        }
    }
}

/// Outcome of applying a [`Command`] to [`DataExplorer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Applied {
    pub show_grid: bool,
}

/// Host-side state for the Data Explorer side panel and centre table tab.
pub struct DataExplorer {
    probe: Arc<dyn Probe>,
    secrets: Arc<Mutex<BTreeMap<String, String>>>,
    project_dir: Option<PathBuf>,
    last_doc: Document,
    saved: Vec<SavedConnection>,
    added: Vec<String>,
    connections: Vec<ConnectionEntry>,
    trees: BTreeMap<String, Tree>,
    loading_trees: BTreeSet<String>,
    expanded_connections: BTreeSet<String>,
    expanded_groups: BTreeSet<String>,
    expanded_query_groups: BTreeSet<String>,
    expanded_tables: BTreeSet<(String, String)>,
    /// Each table's row count, from its last load WITHOUT filters: the tree
    /// shows the table's size, never the size of a filtered page.
    table_rows: BTreeMap<(String, String), u64>,
    tabs: Vec<ExplorerTab>,
    next_query_number: usize,
    active: Option<usize>,
    connect: Option<ConnectState>,
    keychain_store: KeychainStoreFn,
    keychain_load: KeychainLoadFn,
    keychain_forget: KeychainForgetFn,
    file_picker: FilePickerFn,
    pub last_error: Option<String>,
    waker: Option<fn()>,
    tx: Sender<WorkerResult>,
    rx: Receiver<WorkerResult>,
}

impl Default for DataExplorer {
    fn default() -> Self {
        let probe: Arc<dyn Probe> = match probe_next_to_the_ide() {
            Some(exe) => Arc::new(ProcessProbe::new(exe)),
            None => Arc::new(MissingProbe),
        };
        Self::with_probe(probe)
    }
}

impl DataExplorer {
    /// Creates a [`DataExplorer`] using an injectable [`Probe`].
    pub fn with_probe(probe: Arc<dyn Probe>) -> Self {
        let (tx, rx) = channel();
        let secrets = Arc::new(Mutex::new(BTreeMap::new()));
        let secret_probe: Arc<dyn Probe> = Arc::new(SecretProbe::new(probe, Arc::clone(&secrets)));
        Self {
            probe: secret_probe,
            secrets,
            project_dir: None,
            last_doc: Document::new("form_main", "Form"),
            saved: Vec::new(),
            added: Vec::new(),
            connections: Vec::new(),
            trees: BTreeMap::new(),
            loading_trees: BTreeSet::new(),
            expanded_connections: BTreeSet::new(),
            expanded_groups: BTreeSet::new(),
            expanded_query_groups: BTreeSet::new(),
            expanded_tables: BTreeSet::new(),
            table_rows: BTreeMap::new(),
            tabs: Vec::new(),
            next_query_number: 1,
            active: None,
            connect: None,
            keychain_store: Arc::new(crawrad_os::keychain::store),
            keychain_load: Arc::new(crawrad_os::keychain::load),
            keychain_forget: Arc::new(crawrad_os::keychain::forget),
            file_picker: Arc::new(default_file_picker),
            last_error: None,
            waker: None,
            tx,
            rx,
        }
    }

    /// Replaces the OS keychain callbacks (used by tests to avoid touching the real keychain).
    pub fn set_keychain(
        &mut self,
        store: KeychainStoreFn,
        load: KeychainLoadFn,
        forget: KeychainForgetFn,
    ) {
        self.keychain_store = store;
        self.keychain_load = load;
        self.keychain_forget = forget;
    }

    /// Replaces the native file picker callback (used by tests).
    pub fn set_file_picker(&mut self, picker: FilePickerFn) {
        self.file_picker = picker;
    }

    /// Registers a UI wake callback invoked from worker threads when results arrive.
    pub fn set_waker(&mut self, waker: fn()) {
        self.waker = Some(waker);
    }

    /// Re-reads database connections from `doc`, saved project connections, and `added` URLs.
    pub fn refresh_connections(&mut self, doc: Option<&Document>, dir: Option<&Path>) {
        self.last_doc = doc
            .cloned()
            .unwrap_or_else(|| Document::new("form_main", "Form"));
        self.project_dir = dir.map(Path::to_path_buf);
        self.saved = dir.map(load_saved).unwrap_or_default();
        self.load_remembered_secrets();
        self.rebuild_connections();
    }

    fn rebuild_connections(&mut self) {
        self.connections = connections(
            &self.last_doc,
            self.project_dir.as_deref(),
            &self.added,
            &self.saved,
        );
    }

    /// Adds a manually entered connection URL.
    pub fn add_connection(&mut self, url: &str) {
        let trimmed = url.trim();
        if trimmed.is_empty() {
            return;
        }
        if !self.added.iter().any(|u| u == trimmed) {
            self.added.push(trimmed.to_string());
        }
    }

    /// Returns the discovered connections.
    pub fn connections(&self) -> &[ConnectionEntry] {
        &self.connections
    }

    /// Returns the loaded schema tree for `connection`, if any.
    pub fn tree(&self, connection: &str) -> Option<&Tree> {
        self.trees.get(connection)
    }

    /// Returns the open tab for `(connection, table)`, if any.
    pub fn tab(&self, connection: &str, table: &str) -> Option<&TableTab> {
        self.tabs
            .iter()
            .filter_map(ExplorerTab::as_table)
            .find(|t| t.connection == connection && t.table == table)
    }

    /// Returns a mutable reference to the open tab for `(connection, table)`, if any.
    pub fn tab_mut(&mut self, connection: &str, table: &str) -> Option<&mut TableTab> {
        self.tabs
            .iter_mut()
            .filter_map(ExplorerTab::as_table_mut)
            .find(|t| t.connection == connection && t.table == table)
    }

    /// Returns the active [`TableTab`], if the active tab is a table tab.
    fn active_table_mut(&mut self) -> Option<&mut TableTab> {
        self.active
            .and_then(|i| self.tabs.get_mut(i))
            .and_then(ExplorerTab::as_table_mut)
    }

    pub fn active_tab(&self) -> Option<&TableTab> {
        self.active
            .and_then(|i| self.tabs.get(i))
            .and_then(ExplorerTab::as_table)
    }

    /// Returns the active table's name, if a table is open.
    pub fn active_table_name(&self) -> Option<&str> {
        self.active_tab().map(|t| t.table.as_str())
    }

    /// Applies a widget [`Command`] to the host state.
    pub fn apply(&mut self, cmd: Command) -> Applied {
        let mut applied = Applied::default();
        match cmd {
            Command::ToggleRow(i) => self.toggle_tree_row(i),
            Command::OpenTable(i) => applied.show_grid = self.open_table_at(i),
            Command::Connect => {
                self.open_connect();
                applied.show_grid = true;
            }
            Command::Refresh => self.refresh(),
            Command::InsertRow => self.insert_row(),
            Command::DeleteRow(r) => self.delete_row(r),
            Command::RemoveFilter(i) => self.remove_filter(i),
            Command::AddFilter {
                column,
                op_index,
                value,
            } => self.add_filter_parts(column, op_index, value),
            Command::Edit { row, column, text } => self.edit(row, &column, &text),
            Command::Save => self.save(),
            Command::Discard => self.discard(),
            Command::SelectTab(i) => self.select_tab(i),
            Command::CloseTab(i) => self.close_tab(i),
            Command::NewQuery { connection } => {
                self.new_query(&connection, None);
                applied.show_grid = true;
            }
            Command::NewQueryRow(i) => applied.show_grid = self.new_query_at(i),
            Command::SelectQueryRow(i) => applied.show_grid = self.select_query_at(i),
            Command::SetSql { sql } => self.set_sql(sql),
            Command::SetParam { name, value } => self.set_param(name, value),
            Command::RunQuery => self.run_active_query(),
            cmd @ (Command::ConnectSetKind(_)
            | Command::ConnectSetField { .. }
            | Command::ConnectSetRemember(_)
            | Command::ConnectBrowse
            | Command::ConnectTest
            | Command::ConnectCancel
            | Command::ConnectSubmit) => self.apply_connect(cmd),
        }
        applied
    }

    /// Expands `connection` and loads its schema tree on a worker thread.
    pub fn expand(&mut self, connection: &str) {
        self.expanded_connections.insert(connection.to_string());
        self.expanded_groups.insert(connection.to_string());
        self.expanded_query_groups.insert(connection.to_string());
        if !self.loading_trees.insert(connection.to_string()) {
            return;
        }
        let probe = Arc::clone(&self.probe);
        let url = connection.to_string();
        let tx = self.tx.clone();
        let waker = self.waker;
        std::thread::spawn(move || {
            let result = Tree::load(&*probe, &url);
            let _ = tx.send(WorkerResult::Snapshot { url, result });
            wake_ui(waker);
        });
    }

    /// Opens `(connection, table)` or focuses its existing tab, and loads page 1.
    pub fn open_table(&mut self, connection: &str, table: &str) {
        self.focus_or_insert_tab(connection, table);
        self.refresh();
    }

    fn focus_or_insert_tab(&mut self, connection: &str, table: &str) -> usize {
        if let Some(idx) = self.tabs.iter().position(|t| {
            t.as_table()
                .is_some_and(|tt| tt.connection == connection && tt.table == table)
        }) {
            self.active = Some(idx);
            return idx;
        }
        let tab = TableTab::new(connection, table);
        self.tabs.push(ExplorerTab::Table(tab));
        let idx = self.tabs.len() - 1;
        self.active = Some(idx);
        idx
    }

    /// Opens a new query tab on `connection` (with `SELECT * FROM <first table> LIMIT 100`
    /// when `initial_sql` is `None` and the schema has a table) and returns its tab name.
    pub fn new_query(&mut self, connection: &str, initial_sql: Option<String>) -> String {
        let sql = initial_sql.unwrap_or_else(|| {
            self.trees
                .get(connection)
                .and_then(|t| t.tables.first())
                .map(|t| first_query(connection, &t.name))
                .unwrap_or_default()
        });
        let id = self.next_query_number;
        self.next_query_number += 1;
        let name = format!("Query {id}");
        let mut tab = QueryTab::new(connection, sql);
        if let Some(tree) = self.trees.get(connection) {
            tab.check(&tree.to_schema_snapshot());
        }
        self.tabs.push(ExplorerTab::Query(QueryTabState {
            id,
            name: name.clone(),
            tab,
            confirm_pending: false,
            running: false,
        }));
        self.active = Some(self.tabs.len() - 1);
        self.last_error = None;
        name
    }

    /// Opens a new query tab with pre-populated `params` and `result` (used by `data.open_query`).
    /// Returns `(tab_name, output_line)`.
    pub fn open_query_with_result(
        &mut self,
        connection: &str,
        sql: &str,
        params: BTreeMap<String, String>,
        result: Result<QueryResult, String>,
    ) -> (String, String) {
        let name = self.new_query(connection, Some(sql.to_string()));
        let mut output = String::new();
        if let Some(q) = self
            .active
            .and_then(|i| self.tabs.get_mut(i))
            .and_then(ExplorerTab::as_query_mut)
        {
            q.tab.params = params;
            record_query_run(&mut q.tab, result);
            output = q
                .tab
                .output
                .last()
                .map(OutputLine::format_line)
                .unwrap_or_default();
        }
        (name, output)
    }

    fn set_sql(&mut self, sql: String) {
        let Some(q) = self
            .active
            .and_then(|i| self.tabs.get_mut(i))
            .and_then(ExplorerTab::as_query_mut)
        else {
            return;
        };
        if q.tab.sql == sql {
            return;
        }
        q.tab.sql = sql;
        q.confirm_pending = false;
        if let Some(tree) = self.trees.get(&q.tab.connection) {
            q.tab.check(&tree.to_schema_snapshot());
        } else {
            q.tab.problems.clear();
        }
    }

    fn set_param(&mut self, name: String, value: String) {
        let Some(q) = self
            .active
            .and_then(|i| self.tabs.get_mut(i))
            .and_then(ExplorerTab::as_query_mut)
        else {
            return;
        };
        q.tab.params.insert(name, value);
    }

    fn run_active_query(&mut self) {
        let Some(idx) = self.active else {
            return;
        };
        let Some(conn) = self
            .tabs
            .get(idx)
            .and_then(ExplorerTab::as_query)
            .map(|q| q.tab.connection.clone())
        else {
            return;
        };
        let snapshot = self.trees.get(&conn).map(Tree::to_schema_snapshot);
        let Some(q) = self.tabs.get_mut(idx).and_then(ExplorerTab::as_query_mut) else {
            return;
        };
        if let Some(snap) = &snapshot {
            q.tab.check(snap);
        }
        if !q.tab.problems.is_empty() {
            return;
        }
        if q.tab.needs_confirmation() && !q.confirm_pending {
            q.confirm_pending = true;
            return;
        }
        let confirm = q.confirm_pending;
        q.confirm_pending = false;
        q.running = true;
        self.last_error = None;
        let id = q.id;
        let mut worker_tab = q.tab.clone();
        let probe = Arc::clone(&self.probe);
        let tx = self.tx.clone();
        let waker = self.waker;
        std::thread::spawn(move || {
            let result = worker_tab.run(&*probe, confirm).map(|()| {
                worker_tab.result.unwrap_or(QueryResult {
                    columns: Vec::new(),
                    kinds: Vec::new(),
                    rows: Vec::new(),
                    total: 0,
                    truncated: false,
                    affected: None,
                    elapsed_ms: 0.0,
                })
            });
            let _ = tx.send(WorkerResult::Query { id, result });
            wake_ui(waker);
        });
    }

    /// Loads `url`'s schema tree synchronously if not already cached, updating `self.trees`.
    pub fn ensure_tree_blocking(&mut self, url: &str) -> Result<&Tree, String> {
        if !self.trees.contains_key(url) {
            let result = Tree::load(&*self.probe, url);
            self.apply_snapshot(url.to_string(), result)?;
        }
        Ok(&self.trees[url])
    }

    /// Opens or focuses `(connection, table)` and loads page 1 synchronously through `apply_page`.
    pub fn open_table_blocking(&mut self, connection: &str, table: &str) -> Result<Page, String> {
        let idx = self.focus_or_insert_tab(connection, table);
        let mut worker_tab = self.tabs[idx]
            .as_table()
            .expect("focus_or_insert_tab inserts a table tab")
            .clone();
        let result = worker_tab.load(&*self.probe).map(|()| worker_tab);
        self.apply_page(connection, table, result)?;
        Ok(self.tabs[idx]
            .as_table()
            .expect("table tab remains a table tab")
            .page
            .clone())
    }

    /// Reads a page synchronously without touching open tabs or UI state.
    pub fn read_table_blocking(
        &self,
        connection: &str,
        table: &str,
        filters: Vec<Filter>,
        limit: usize,
        offset: usize,
    ) -> Result<Page, String> {
        let mut tab = TableTab::new(connection, table);
        tab.filters = filters;
        tab.limit = limit;
        tab.offset = offset;
        tab.load(&*self.probe)?;
        Ok(tab.page)
    }

    /// Saves pending changes on `(connection, table)` synchronously through `apply_save`.
    pub fn save_tab_blocking(&mut self, connection: &str, table: &str) -> Result<usize, String> {
        let Some(tab) = self.tab(connection, table).cloned() else {
            return Ok(0);
        };
        if tab.pending.is_empty() {
            return Ok(0);
        }
        let mut worker_tab = tab;
        let result = worker_tab
            .save(&*self.probe)
            .map(|applied| (worker_tab, applied));
        self.apply_save(connection, table, result)
    }

    /// Discards pending changes on `(connection, table)` and returns the count dropped.
    pub fn discard_tab(&mut self, connection: &str, table: &str) -> usize {
        self.last_error = None;
        let Some(tab) = self.tab_mut(connection, table) else {
            return 0;
        };
        let count = tab.pending.len();
        tab.discard();
        count
    }

    /// Checks `sql` against `url`'s schema snapshot and executes it synchronously.
    ///
    /// `Err` is a refusal: nothing reached the database. Otherwise the
    /// database's answer, an error of its own included, and its Output line.
    pub fn run_query_blocking(
        &mut self,
        url: &str,
        sql: &str,
        params: BTreeMap<String, String>,
        confirm: bool,
    ) -> Result<(Result<QueryResult, String>, String), String> {
        let snapshot = self.ensure_tree_blocking(url)?.to_schema_snapshot();
        let mut query = QueryTab::new(url, sql);
        query.params = params;
        query.check(&snapshot);
        if !query.problems.is_empty() {
            return Err(format!(
                "Schema check failed: {}",
                query.problems.join("; ")
            ));
        }
        if query.needs_confirmation() && !confirm {
            return Err(
                "Statement is not a SELECT or WITH and may modify the database. Pass `confirm: true` to execute it."
                    .to_string(),
            );
        }
        // Refusals end above; from here on the database answered, and an
        // error of its own is a result the Output shows, not a refusal.
        let run = query.run(&*self.probe, confirm).map(|()| {
            query.result.take().unwrap_or(QueryResult {
                columns: Vec::new(),
                kinds: Vec::new(),
                rows: Vec::new(),
                total: 0,
                truncated: false,
                affected: None,
                elapsed_ms: 0.0,
            })
        });
        if run.is_ok() && query.defines() {
            let result = Tree::load(&*self.probe, url);
            // The statement ran: a tree that does not load is said in the panel.
            drop(self.apply_snapshot(url.to_string(), result));
        }
        record_query_run(&mut query, run.clone());
        let output = query
            .output
            .last()
            .map(OutputLine::format_line)
            .unwrap_or_default();
        Ok((run, output))
    }

    /// Reloads the active table tab on a worker thread.
    pub fn refresh(&mut self) {
        let Some(tab) = self.active_tab().cloned() else {
            return;
        };
        let probe = Arc::clone(&self.probe);
        let tx = self.tx.clone();
        let waker = self.waker;
        let connection = tab.connection.clone();
        let table = tab.table.clone();
        std::thread::spawn(move || {
            let mut worker_tab = tab;
            let result = worker_tab.load(&*probe).map(|()| worker_tab);
            let _ = tx.send(WorkerResult::Page {
                connection,
                table,
                result,
            });
            wake_ui(waker);
        });
    }

    /// Adds `filter` to the active table tab and reloads page 1.
    pub fn add_filter(&mut self, filter: Filter) {
        let Some(tab) = self.active_table_mut() else {
            return;
        };
        tab.add_filter(filter);
        self.refresh();
    }

    /// Adds a filter by operator index (`0..8`) and reloads page 1.
    pub fn add_filter_parts(&mut self, column: String, op_index: usize, value: String) {
        let op = match op_index {
            0 => FilterOp::Eq,
            1 => FilterOp::Ne,
            2 => FilterOp::Contains,
            3 => FilterOp::Starts,
            4 => FilterOp::Gt,
            5 => FilterOp::Lt,
            6 => FilterOp::IsNull,
            7 => FilterOp::NotNull,
            _ => FilterOp::Eq,
        };
        self.add_filter(Filter::new(column, op, value));
    }

    /// Removes the filter at `index` from the active table tab and reloads page 1.
    pub fn remove_filter(&mut self, index: usize) {
        let Some(tab) = self.active_table_mut() else {
            return;
        };
        tab.remove_filter(index);
        self.refresh();
    }

    /// Records a cell edit on `row` and `column` in the active table tab.
    pub fn edit(&mut self, row: usize, column: &str, text: &str) {
        let Some(tab) = self.active_table_mut() else {
            return;
        };
        let loaded_len = tab.page.rows.len();
        if row < loaded_len {
            if let Err(err) = tab.edit(row, column, text) {
                self.last_error = Some(err);
            } else {
                self.last_error = None;
            }
            return;
        }
        let insert_idx = row - loaded_len;
        let cell = BTreeMap::from([(column.to_string(), Some(text.to_string()))]);
        if let Err(err) = tab.check_values(&cell) {
            self.last_error = Some(err);
            return;
        }
        if let Some(Change::Insert { values }) = tab
            .pending
            .iter_mut()
            .filter(|c| matches!(c, Change::Insert { .. }))
            .nth(insert_idx)
        {
            values.insert(column.to_string(), Some(text.to_string()));
            self.last_error = None;
        }
    }

    /// Appends an empty pending insert row to the active table tab.
    pub fn insert_row(&mut self) {
        let Some(tab) = self.active_table_mut() else {
            return;
        };
        tab.insert(BTreeMap::new());
        self.last_error = None;
    }

    /// Marks `row` for deletion (or removes a pending insert row) in the active tab.
    pub fn delete_row(&mut self, row: usize) {
        let Some(tab) = self.active_table_mut() else {
            return;
        };
        let loaded_len = tab.page.rows.len();
        if row < loaded_len {
            if let Err(err) = tab.delete(row) {
                self.last_error = Some(err);
            } else {
                self.last_error = None;
            }
            return;
        }
        let insert_idx = row - loaded_len;
        if let Some((pos, _)) = tab
            .pending
            .iter()
            .enumerate()
            .filter(|(_, c)| matches!(c, Change::Insert { .. }))
            .nth(insert_idx)
        {
            tab.pending.remove(pos);
            self.last_error = None;
        }
    }

    /// Saves all pending changes in the active tab on a worker thread.
    pub fn save(&mut self) {
        let Some(tab) = self.active_tab().cloned() else {
            return;
        };
        if tab.pending.is_empty() {
            return;
        }
        let probe = Arc::clone(&self.probe);
        let tx = self.tx.clone();
        let waker = self.waker;
        let connection = tab.connection.clone();
        let table = tab.table.clone();
        std::thread::spawn(move || {
            let mut worker_tab = tab;
            let result = worker_tab
                .save(&*probe)
                .map(|applied| (worker_tab, applied));
            let _ = tx.send(WorkerResult::Save {
                connection,
                table,
                result,
            });
            wake_ui(waker);
        });
    }

    /// Discards all pending changes in the active tab.
    pub fn discard(&mut self) {
        if let Some(tab) = self
            .active
            .and_then(|i| self.tabs.get_mut(i))
            .and_then(ExplorerTab::as_table_mut)
        {
            tab.discard();
        }
        self.last_error = None;
    }

    fn apply_snapshot(&mut self, url: String, result: Result<Tree, String>) -> Result<(), String> {
        self.loading_trees.remove(&url);
        match result {
            Ok(tree) => {
                let snapshot = tree.to_schema_snapshot();
                let queries = self.tabs.iter_mut().filter_map(ExplorerTab::as_query_mut);
                for query in queries.filter(|query| query.tab.connection == url) {
                    query.tab.check(&snapshot);
                }
                self.trees.insert(url, tree);
                self.last_error = None;
                Ok(())
            }
            Err(err) => {
                self.last_error = Some(err.clone());
                Err(err)
            }
        }
    }

    fn apply_page(
        &mut self,
        connection: &str,
        table: &str,
        result: Result<TableTab, String>,
    ) -> Result<(), String> {
        match result {
            Ok(loaded) => {
                let unfiltered = loaded.filters.is_empty().then_some(loaded.page.total);
                if let Some(tab) = self.tab_mut(connection, table) {
                    tab.page = loaded.page;
                    tab.filters = loaded.filters;
                    tab.offset = loaded.offset;
                }
                if let Some(total) = unfiltered {
                    self.table_rows
                        .insert((connection.to_string(), table.to_string()), total);
                }
                self.last_error = None;
                Ok(())
            }
            Err(err) => {
                self.last_error = Some(err.clone());
                Err(err)
            }
        }
    }

    fn apply_save(
        &mut self,
        connection: &str,
        table: &str,
        result: Result<(TableTab, usize), String>,
    ) -> Result<usize, String> {
        match result {
            Ok((saved, applied)) => {
                if let Some(tab) = self.tab_mut(connection, table) {
                    tab.page = saved.page;
                    tab.pending = saved.pending;
                }
                self.last_error = None;
                Ok(applied)
            }
            Err(err) => {
                self.last_error = Some(err.clone());
                Err(err)
            }
        }
    }

    fn apply_query_result(&mut self, id: usize, result: Result<QueryResult, String>) {
        if let Some(q) = self
            .tabs
            .iter_mut()
            .filter_map(ExplorerTab::as_query_mut)
            .find(|q| q.id == id)
        {
            q.running = false;
            q.confirm_pending = false;
            let changed = result.is_ok() && q.tab.defines();
            record_query_run(&mut q.tab, result);
            if changed {
                let connection = q.tab.connection.clone();
                self.expand(&connection);
            }
        }
    }

    /// Collects completed background probe results; returns `true` if state changed.
    pub fn pump(&mut self) -> bool {
        let mut changed = false;
        while let Ok(msg) = self.rx.try_recv() {
            changed = true;
            match msg {
                WorkerResult::Snapshot { url, result } => {
                    let _ = self.apply_snapshot(url, result);
                }
                WorkerResult::Page {
                    connection,
                    table,
                    result,
                } => {
                    let _ = self.apply_page(&connection, &table, result);
                }
                WorkerResult::Save {
                    connection,
                    table,
                    result,
                } => {
                    let _ = self.apply_save(&connection, &table, result);
                }
                WorkerResult::Query { id, result } => {
                    self.apply_query_result(id, result);
                }
                WorkerResult::ConnectTest { result, elapsed_ms } => {
                    self.apply_connect_test(result, elapsed_ms);
                }
            }
        }
        changed
    }

    fn build_tree(&self) -> (Vec<TreeRow>, Vec<RowTarget>) {
        let active_target = self
            .active_tab()
            .map(|t| (t.connection.as_str(), t.table.as_str()));
        let active_query_id = self
            .active
            .and_then(|i| self.tabs.get(i))
            .and_then(ExplorerTab::as_query)
            .map(|q| q.id);
        let mut rows = Vec::new();
        let mut targets = Vec::new();
        for conn in &self.connections {
            let conn_open = self.expanded_connections.contains(&conn.url);
            let tree = self.trees.get(&conn.url);
            rows.push(TreeRow {
                depth: 0,
                label: conn.name.clone(),
                detail: connection_detail(&conn.url, tree),
                kind: TreeRowKind::Connection,
                expanded: conn_open,
                selected: false,
            });
            targets.push(RowTarget {
                kind: TreeRowKind::Connection,
                connection: conn.url.clone(),
                table: None,
                group: None,
                tab_id: None,
            });
            if !conn_open {
                continue;
            }
            let Some(tree) = tree else {
                continue;
            };
            let group_open = self.expanded_groups.contains(&conn.url);
            rows.push(TreeRow {
                depth: 1,
                label: format!("Tables ({})", tree.tables.len()),
                detail: String::new(),
                kind: TreeRowKind::Group,
                expanded: group_open,
                selected: false,
            });
            targets.push(RowTarget {
                kind: TreeRowKind::Group,
                connection: conn.url.clone(),
                table: None,
                group: Some(GroupKind::Tables),
                tab_id: None,
            });
            if group_open {
                for table in &tree.tables {
                    let table_open = self
                        .expanded_tables
                        .contains(&(conn.url.clone(), table.name.clone()));
                    let selected = active_target == Some((conn.url.as_str(), table.name.as_str()));
                    let row_count = self
                        .table_rows
                        .get(&(conn.url.clone(), table.name.clone()))
                        .map(|&n| rows_label(n))
                        .unwrap_or_default();
                    rows.push(TreeRow {
                        depth: 2,
                        label: table.name.clone(),
                        detail: row_count,
                        kind: TreeRowKind::Table,
                        expanded: table_open,
                        selected,
                    });
                    targets.push(RowTarget {
                        kind: TreeRowKind::Table,
                        connection: conn.url.clone(),
                        table: Some(table.name.clone()),
                        group: None,
                        tab_id: None,
                    });
                    if !table_open {
                        continue;
                    }
                    for col in &table.columns {
                        let detail = if col.nullable {
                            col.kind.clone()
                        } else if col.kind.is_empty() {
                            "NOT NULL".to_string()
                        } else {
                            format!("{} NOT NULL", col.kind)
                        };
                        let kind = TreeRowKind::Column {
                            pk: col.pk,
                            not_null: !col.nullable,
                        };
                        rows.push(TreeRow {
                            depth: 3,
                            label: col.name.clone(),
                            detail,
                            kind,
                            expanded: false,
                            selected: false,
                        });
                        targets.push(RowTarget {
                            kind,
                            connection: conn.url.clone(),
                            table: Some(table.name.clone()),
                            group: None,
                            tab_id: None,
                        });
                    }
                }
            }

            let queries_open = self.expanded_query_groups.contains(&conn.url);
            rows.push(TreeRow {
                depth: 1,
                label: "Queries".to_string(),
                detail: String::new(),
                kind: TreeRowKind::Group,
                expanded: queries_open,
                selected: false,
            });
            targets.push(RowTarget {
                kind: TreeRowKind::Group,
                connection: conn.url.clone(),
                table: None,
                group: Some(GroupKind::Queries),
                tab_id: None,
            });
            if queries_open {
                for q in self.tabs.iter().filter_map(ExplorerTab::as_query) {
                    if q.tab.connection != conn.url {
                        continue;
                    }
                    rows.push(TreeRow {
                        depth: 2,
                        label: q.name.clone(),
                        detail: String::new(),
                        kind: TreeRowKind::Query,
                        expanded: false,
                        selected: active_query_id == Some(q.id),
                    });
                    targets.push(RowTarget {
                        kind: TreeRowKind::Query,
                        connection: conn.url.clone(),
                        table: None,
                        group: None,
                        tab_id: Some(q.id),
                    });
                }
                rows.push(TreeRow {
                    depth: 2,
                    label: "+ New query".to_string(),
                    detail: String::new(),
                    kind: TreeRowKind::NewQuery,
                    expanded: false,
                    selected: false,
                });
                targets.push(RowTarget {
                    kind: TreeRowKind::NewQuery,
                    connection: conn.url.clone(),
                    table: None,
                    group: None,
                    tab_id: None,
                });
            }
        }
        (rows, targets)
    }

    /// Builds the flattened tree rows for the Data Explorer side panel.
    pub fn tree_rows(&self) -> Vec<TreeRow> {
        self.build_tree().0
    }

    /// Toggles expand/collapse for the tree row at `index`.
    pub fn toggle_tree_row(&mut self, index: usize) {
        let (_, targets) = self.build_tree();
        let Some(row) = targets.get(index) else {
            return;
        };
        match row.kind {
            TreeRowKind::Connection => {
                if self.expanded_connections.contains(&row.connection) {
                    self.expanded_connections.remove(&row.connection);
                } else {
                    self.expand(&row.connection);
                }
            }
            TreeRowKind::Group => {
                let set = match row.group {
                    Some(GroupKind::Tables) => &mut self.expanded_groups,
                    Some(GroupKind::Queries) => &mut self.expanded_query_groups,
                    None => return,
                };
                if !set.remove(&row.connection) {
                    set.insert(row.connection.clone());
                }
            }
            TreeRowKind::Table => {
                if let Some(table) = &row.table {
                    let key = (row.connection.clone(), table.clone());
                    if !self.expanded_tables.remove(&key) {
                        self.expanded_tables.insert(key);
                    }
                }
            }
            TreeRowKind::Column { .. } | TreeRowKind::Query | TreeRowKind::NewQuery => {}
        }
    }

    /// Opens the table at tree row `index` if it is a table row; returns `true` if opened.
    pub fn open_table_at(&mut self, index: usize) -> bool {
        let (_, targets) = self.build_tree();
        let Some(row) = targets.get(index) else {
            return false;
        };
        if row.kind == TreeRowKind::Table
            && let Some(table) = &row.table
        {
            self.open_table(&row.connection, table);
            return true;
        }
        false
    }

    fn new_query_at(&mut self, index: usize) -> bool {
        let (_, targets) = self.build_tree();
        let Some(row) = targets.get(index) else {
            return false;
        };
        if row.kind == TreeRowKind::NewQuery {
            self.new_query(&row.connection, None);
            return true;
        }
        false
    }

    fn select_query_at(&mut self, index: usize) -> bool {
        let (_, targets) = self.build_tree();
        let Some(tab_id) = targets.get(index).and_then(|r| r.tab_id) else {
            return false;
        };
        if let Some(pos) = self
            .tabs
            .iter()
            .position(|t| t.as_query().is_some_and(|q| q.id == tab_id))
        {
            self.select_tab(pos);
            return true;
        }
        false
    }

    /// Builds the grid view data for the active tab (empty default if none is open).
    pub fn grid_view(&self) -> GridView {
        GridView {
            connect: self.connect_view(),
            ..self.tabs_grid_view()
        }
    }

    fn tabs_grid_view(&self) -> GridView {
        let tabs: Vec<String> = self
            .tabs
            .iter()
            .map(ExplorerTab::title)
            .map(str::to_string)
            .collect();
        let active_tab = self.active.unwrap_or(0);
        let dirty_tabs: BTreeSet<usize> = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(_, t)| t.as_table().is_some_and(|tt| tt.pending_count() > 0))
            .map(|(i, _)| i)
            .collect();

        let Some(active) = self.active.and_then(|i| self.tabs.get(i)) else {
            return GridView::default();
        };

        let tab = match active {
            ExplorerTab::Table(t) => t,
            ExplorerTab::Query(q) => {
                let columns = q
                    .tab
                    .result
                    .as_ref()
                    .map(|r| r.columns.clone())
                    .unwrap_or_default();
                let rows = q
                    .tab
                    .result
                    .as_ref()
                    .map(|r| r.rows.clone())
                    .unwrap_or_default();
                let params = q
                    .tab
                    .parameters()
                    .into_iter()
                    .map(|name| {
                        let val = q.tab.params.get(&name).cloned().unwrap_or_default();
                        (name, val)
                    })
                    .collect();
                let problems = q
                    .tab
                    .problem_spans()
                    .into_iter()
                    .map(|p| QueryProblemView {
                        message: p.message,
                        start: p.start,
                        end: p.end,
                    })
                    .collect();
                let confirm_keyword = if q.confirm_pending {
                    q.tab.first_keyword().or_else(|| Some("SQL".to_string()))
                } else {
                    None
                };
                let messages =
                    build_query_messages(&q.tab.output, &q.tab.problems, q.confirm_pending);
                let connection_label = self.connection_label(&q.tab.connection);
                return GridView {
                    columns,
                    key: Vec::new(),
                    rows,
                    pending_cells: BTreeSet::new(),
                    pending_rows: BTreeSet::new(),
                    deleted_rows: BTreeSet::new(),
                    filters: Vec::new(),
                    pending_count: 0,
                    footer: "Read-only result: edit rows from a table tab".to_string(),
                    last_error: None,
                    tabs,
                    active_tab,
                    dirty_tabs,
                    query: Some(QueryView {
                        sql: q.tab.sql.clone(),
                        connection_label,
                        highlights: sql_highlights(&q.tab.sql)
                            .into_iter()
                            .map(|(start, end, cls)| SqlHighlight {
                                start,
                                end,
                                kind: match cls {
                                    SqlClass::Keyword => SqlHighlightKind::Keyword,
                                    SqlClass::Parameter => SqlHighlightKind::Parameter,
                                },
                            })
                            .collect(),
                        problems,
                        params,
                        confirm_keyword,
                        macro_text: q.tab.as_query_macro(),
                        running: q.running,
                        messages,
                    }),
                    connect: None,
                };
            }
        };
        let cols = &tab.page.columns;
        let loaded_len = tab.page.rows.len();
        let mut rows = Vec::with_capacity(loaded_len);
        let mut pending_cells = BTreeSet::new();
        let mut pending_rows = BTreeSet::new();
        let mut deleted_rows = BTreeSet::new();

        for (r, raw_row) in tab.page.rows.iter().enumerate() {
            let row_key = row_key_opt(tab, r);
            if let Some(key) = &row_key
                && tab
                    .pending
                    .iter()
                    .any(|c| matches!(c, Change::Delete { key: k } if k == key))
            {
                deleted_rows.insert(r);
            }
            let pending_set = row_key.as_ref().and_then(|key| {
                tab.pending.iter().rev().find_map(|c| match c {
                    Change::Update { key: k, set } if k == key => Some(set),
                    _ => None,
                })
            });
            if pending_set.is_some() {
                pending_rows.insert(r);
            }
            let mut cells = Vec::with_capacity(cols.len());
            for (c, col_name) in cols.iter().enumerate() {
                if let Some(set) = pending_set
                    && let Some(val) = set.get(col_name)
                {
                    pending_cells.insert((r, c));
                    cells.push(val.clone());
                } else {
                    cells.push(raw_row.get(c).cloned().flatten());
                }
            }
            rows.push(cells);
        }

        for change in &tab.pending {
            let Change::Insert { values } = change else {
                continue;
            };
            let r = rows.len();
            pending_rows.insert(r);
            let mut cells = Vec::with_capacity(cols.len());
            for (c, col_name) in cols.iter().enumerate() {
                if let Some(val) = values.get(col_name) {
                    pending_cells.insert((r, c));
                    cells.push(val.clone());
                } else {
                    cells.push(None);
                }
            }
            rows.push(cells);
        }

        GridView {
            columns: tab.page.columns.clone(),
            key: tab.page.key.clone(),
            rows,
            pending_cells,
            pending_rows,
            deleted_rows,
            filters: tab
                .filters
                .iter()
                .map(|f| (f.column.clone(), filter_op_index(f.op), f.value.clone()))
                .collect(),
            pending_count: tab.pending_count(),
            footer: tab.footer(),
            last_error: self.last_error.clone(),
            tabs,
            active_tab,
            dirty_tabs,
            query: None,
            connect: None,
        }
    }

    fn connection_label(&self, url: &str) -> String {
        let name = self
            .connections
            .iter()
            .find(|c| c.url == url)
            .map(|c| c.name.as_str())
            .unwrap_or(url);
        let dialect = dialect_label(url, self.trees.get(url));
        format!("{name} · {dialect}")
    }

    /// Shows the table or query tab at `index`.
    pub fn select_tab(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.active = Some(index);
            self.last_error = None;
        }
    }

    /// Closes the tab at `index`. A table tab holding unsaved changes stays
    /// open and says why: closing it would lose them without a word.
    /// Query tabs close without confirmation.
    pub fn close_tab(&mut self, index: usize) {
        let Some(tab) = self.tabs.get(index) else {
            return;
        };
        if let Some(table_tab) = tab.as_table()
            && table_tab.pending_count() > 0
        {
            self.active = Some(index);
            self.last_error = Some(format!(
                "{} has unsaved changes: Save or Discard them before closing",
                table_tab.table
            ));
            return;
        }
        self.tabs.remove(index);
        self.last_error = None;
        self.active = match self.active {
            _ if self.tabs.is_empty() => None,
            Some(a) if a > index => Some(a - 1),
            Some(a) => Some(a.min(self.tabs.len() - 1)),
            None => None,
        };
    }
}

fn wake_ui(waker: Option<fn()>) {
    if let Some(w) = waker {
        w();
    }
    crawrad_os::tasks::wake();
}

fn filter_op_index(op: FilterOp) -> usize {
    match op {
        FilterOp::Eq => 0,
        FilterOp::Ne => 1,
        FilterOp::Contains => 2,
        FilterOp::Starts => 3,
        FilterOp::Gt => 4,
        FilterOp::Lt => 5,
        FilterOp::IsNull => 6,
        FilterOp::NotNull => 7,
    }
}

fn row_key_opt(tab: &TableTab, row: usize) -> Option<BTreeMap<String, String>> {
    if tab.page.key.is_empty() {
        return None;
    }
    let row_cells = tab.page.rows.get(row)?;
    let mut key = BTreeMap::new();
    for pk_col in &tab.page.key {
        let col_idx = tab.page.columns.iter().position(|c| c == pk_col)?;
        let val = row_cells.get(col_idx)?.as_ref()?;
        key.insert(pk_col.clone(), val.clone());
    }
    Some(key)
}

fn dialect_label<'a>(url: &str, tree: Option<&'a Tree>) -> &'a str {
    match tree.map(|t| t.dialect.as_str()).filter(|d| !d.is_empty()) {
        Some("sqlite") => "SQLite",
        Some("postgres") | Some("postgresql") => "PostgreSQL",
        Some("mysql") => "MySQL",
        Some("mssql") => "SQL Server",
        Some("firebird") => "Firebird",
        Some(other) => other,
        None => {
            if url.starts_with("sqlite") {
                "SQLite"
            } else if url.starts_with("postgres") {
                "PostgreSQL"
            } else if url.starts_with("mysql") {
                "MySQL"
            } else if url.starts_with("mssql") || url.starts_with("sqlserver") {
                "SQL Server"
            } else if url.starts_with("firebird") {
                "Firebird"
            } else {
                "DB"
            }
        }
    }
}

fn connection_detail(url: &str, tree: Option<&Tree>) -> String {
    let dialect = dialect_label(url, tree);
    let target = url
        .split("://")
        .nth(1)
        .unwrap_or(url)
        .rsplit('/')
        .next()
        .unwrap_or(url);
    format!("{dialect} · {target}")
}

/// "1 row", "8 rows".
pub fn rows_label(n: u64) -> String {
    if n == 1 {
        "1 row".to_string()
    } else {
        format!("{n} rows")
    }
}

/// Said after a schema problem: no query reached the database.
const SNAPSHOT_NOTE: &str = "checked against the schema snapshot, before running";

/// Composes the Messages pane lines for a query tab:
/// 1. the run log (`output`),
/// 2. current schema problems (`CHECK`),
/// 3. pending non-SELECT confirmation (`CONFIRM`).
pub fn build_query_messages(
    output: &[OutputLine],
    problems: &[String],
    confirm_pending: bool,
) -> Vec<MessageLine> {
    let mut messages =
        Vec::with_capacity(output.len() + problems.len() + usize::from(confirm_pending));
    for line in output {
        messages.push(MessageLine {
            at: line.at.clone(),
            verb: line.verb.clone(),
            text: line.text.clone(),
            tone: if line.error {
                Tone::Error
            } else {
                Tone::Normal
            },
        });
    }
    for problem in problems {
        messages.push(MessageLine {
            at: String::new(),
            verb: "CHECK".to_string(),
            text: format!("{problem} — {SNAPSHOT_NOTE}"),
            tone: Tone::Error,
        });
    }
    if confirm_pending {
        messages.push(MessageLine {
            at: String::new(),
            verb: "CONFIRM".to_string(),
            text: "This statement changes data. Press Run again to run it.".to_string(),
            tone: Tone::Warning,
        });
    }
    messages
}

/// A query of the first rows of `table`, as the database at `url` writes it. A name is quoted
/// only when it needs to be.
fn first_query(url: &str, table: &str) -> String {
    let database = Database::from_url(url).unwrap_or(Database::Sqlite);
    let dialect = dialect_for(database);
    // Firebird keeps a plain name in capitals, and the others in small letters or as it is.
    let plain = |c: char| match database {
        Database::Firebird => c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_',
        _ => c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_',
    };
    let begins = table.starts_with(|c: char| c.is_ascii_alphabetic());
    let name = if begins && table.chars().all(plain) {
        table.to_string()
    } else {
        dialect.quote_identifier(table)
    };
    format!(
        "SELECT * FROM {name}{}",
        dialect.page(Some(100), None, false)
    )
}

fn record_query_run(tab: &mut QueryTab, result: Result<QueryResult, String>) {
    let at = crawrad_os::clock::local_hh_mm_ss();
    tab.log_run(&at, &result);
    if let Ok(res) = result {
        tab.result = Some(res);
    }
}
