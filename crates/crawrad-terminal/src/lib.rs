#![forbid(unsafe_code)]

pub mod actions;
pub mod agent;
pub mod layout;
pub mod paint;
pub mod pty;
pub mod run;
pub mod session;

pub use actions::{TerminalAction, TerminalCatalog, TerminalSnippet};
use crawrad_note::note;
pub use layout::{PaneLayout, SplitMode, TerminalPane};
pub use session::{ShellType, TerminalSession};

#[note("terminalmodel")]
#[derive(Debug)]
pub struct TerminalModel {
    pub sessions: Vec<TerminalSession>,
    /// **The shells that are actually running**, one per session that has
    /// one, by the session's id (#168).
    ///
    /// Not every session has one: the Welcome tab is a page, not a shell.
    /// It lives in the MODEL and not in the IDE because the pty, the
    /// parser and the grid are this crate's, and because a test can then
    /// drive a tab without a window.
    live: std::collections::HashMap<String, pty::LiveTerminal>,
    pub active_session_idx: usize,
    pub layout: PaneLayout,
    pub actions: Vec<TerminalAction>,
    pub snippets: Vec<TerminalSnippet>,
    pub ai_drawer_open: bool,
    pub actions_panel_open: bool,
    pub snippets_panel_open: bool,
    pub search_open: bool,
    pub search_query: String,
    /// The shell shown BESIDE the active one, by session id: a split.
    pub split: Option<String>,
    /// The commands the agent runs (#258), listed after the shells.
    pub agent: agent::AgentTerminals,
    /// The agent terminal on show, read-only, instead of a shell.
    pub showing_agent: Option<String>,
    /// The terminal Run opened for a program of the console, by session id.
    program: Option<String>,
}

/// The same as [`TerminalModel::new`]: with the Welcome page. An empty list of tabs kept
/// the first terminal open for good, as the last tab never closes.
impl Default for TerminalModel {
    fn default() -> Self {
        Self::fresh()
    }
}

impl TerminalModel {
    fn fresh() -> Self {
        Self {
            sessions: vec![TerminalSession::new_welcome()],
            live: std::collections::HashMap::new(),
            active_session_idx: 0,
            layout: PaneLayout::default(),
            actions: TerminalCatalog::default_actions(),
            snippets: TerminalCatalog::default_snippets(),
            ai_drawer_open: false,
            actions_panel_open: false,
            snippets_panel_open: false,
            search_open: false,
            search_query: String::new(),
            split: None,
            agent: agent::AgentTerminals::default(),
            showing_agent: None,
            program: None,
        }
    }
}

impl TerminalModel {
    /// **Closes every shell**, leaving only the welcome page.
    ///
    /// # Examples
    ///
    /// ```
    /// let mut t = crawrad_terminal::TerminalModel::default();
    /// t.close_all();
    /// assert_eq!(t.sessions.len(), 1);
    /// assert_eq!(t.active_session_idx, 0);
    /// ```
    pub fn close_all(&mut self) {
        // The shells go with their tabs: Kill All used to drop the list and
        // keep every process running, unseen.
        self.live.clear();
        self.split = None;
        self.sessions = vec![TerminalSession::new_welcome()];
        self.active_session_idx = 0;
    }

    /// The open shells, as the session list shows them: the Welcome page is
    /// not one. A name used twice is numbered, `pwsh`, `pwsh (2)`.
    pub fn shell_rows(&self) -> Vec<ShellRow> {
        let mut seen = std::collections::HashMap::new();
        self.shell_indices()
            .into_iter()
            .map(|i| {
                let s = &self.sessions[i];
                let n = seen.entry(s.title.clone()).or_insert(0);
                *n += 1;
                let title = match *n {
                    1 => s.title.clone(),
                    n => format!("{} ({n})", s.title),
                };
                let split = self.split.as_deref() == Some(s.id.as_str());
                ShellRow {
                    title,
                    cwd: s.cwd.clone(),
                    active: i == self.active_session_idx,
                    split,
                }
            })
            .collect()
    }

    /// Shows the `row`-th open shell.
    pub fn show_shell(&mut self, row: usize) {
        if let Some(&i) = self.shell_indices().get(row) {
            self.active_session_idx = i;
            if self.split.as_deref() == Some(self.sessions[i].id.as_str()) {
                self.split = None;
            }
        }
    }

    /// Closes the `row`-th open shell, and its process with it.
    pub fn close_shell(&mut self, row: usize) {
        if let Some(&i) = self.shell_indices().get(row) {
            self.close_session(i);
        }
    }

    /// Opens another shell of the same kind, in the same folder, BESIDE the
    /// `row`-th one, which stays the active one.
    pub fn split_shell(&mut self, row: usize) {
        let Some(&i) = self.shell_indices().get(row) else {
            return;
        };
        let (shell, cwd) = (self.sessions[i].shell, self.sessions[i].cwd.clone());
        let Some(shell) = shell else {
            return;
        };
        let new = self.open_live_shell(shell, &cwd);
        self.split = Some(self.sessions[new].id.clone());
        self.active_session_idx = i;
    }

    /// The shell shown beside the active one, when there is a split.
    pub fn split_live_mut(&mut self) -> Option<&mut pty::LiveTerminal> {
        let id = self.split.clone()?;
        self.live.get_mut(&id)
    }

    /// **What `view.get_terminal` answers** (#258): the open shells as the
    /// session list shows them, the agent's terminals, and the text on the
    /// shown shell's screen -- so an agent reads the panel instead of a
    /// screenshot of it.
    pub fn snapshot(&self) -> serde_json::Value {
        let sessions: Vec<_> = self.shell_rows().into_iter().enumerate().map(|(row, r)| {
            serde_json::json!({ "row": row, "title": r.title, "cwd": r.cwd, "active": r.active, "split": r.split })
        }).collect();
        let agent: Vec<_> = self
            .agent
            .rows()
            .into_iter()
            .map(|a| serde_json::json!({ "id": a.id, "command": a.command, "done": a.done }))
            .collect();
        let screen = self
            .active_live()
            .map(|l| l.lines().join("\n").trim_end().to_string());
        let hint = screen
            .is_none()
            .then_some("no shell is open: terminal.new opens one");
        serde_json::json!({ "sessions": sessions, "agent_terminals": agent, "screen": screen, "hint": hint })
    }

    /// **What `terminal.send` does** (#258): types `text` into the shell on
    /// show -- or into session `row`, shown first -- and presses Enter
    /// unless `enter` is false. Read the answer with `view.get_terminal`.
    pub fn send_json(&mut self, args: &serde_json::Value) -> serde_json::Value {
        let text = args.get("text").and_then(|t| t.as_str()).unwrap_or("");
        if let Some(row) = args.get("row").and_then(|r| r.as_u64()) {
            if row as usize >= self.shell_indices().len() {
                return serde_json::json!({ "sent": false, "error": format!("no session row {row}: view.get_terminal lists them") });
            }
            self.showing_agent = None;
            self.show_shell(row as usize);
        }
        let to = self
            .active_session()
            .map(|s| s.title.clone())
            .unwrap_or_default();
        let Some(live) = self.active_live() else {
            return serde_json::json!({ "sent": false, "error": "no shell is open: terminal.new opens one" });
        };
        match args.get("enter").and_then(|e| e.as_bool()).unwrap_or(true) {
            true => live.send_line(text),
            false => live.send(text),
        }
        serde_json::json!({ "sent": true, "to": to })
    }

    /// Why the shell just opened has none running: the words it put on its
    /// own tab, for the status bar. `None` when it is running.
    pub fn refused(&self) -> Option<String> {
        let tab = self.active_session().filter(|s| !s.is_welcome)?;
        match self.active_live() {
            Some(_) => None,
            None => tab.buffer.last().cloned(),
        }
    }

    /// Closes the shell on show, as VS Code's trash does; the others stay.
    pub fn close_active(&mut self) {
        if self.active_session().is_some_and(|s| !s.is_welcome) {
            self.close_session(self.active_session_idx);
        }
    }

    /// The session list as the view draws it: a label and whether shown.
    pub fn session_list(&self) -> Vec<(String, bool)> {
        let showing = self.showing_agent.as_deref();
        let rows = self.shell_rows().into_iter();
        let shells = rows.map(|r| {
            let label = crawrad_term_screen::row_label(&r.title, &r.cwd);
            (label, r.active && showing.is_none())
        });
        let agent = self.agent.rows().into_iter().map(|a| {
            let state = if a.done { "done" } else { "running" };
            (
                format!("agent  {} ({state})", a.command),
                showing == Some(a.id.as_str()),
            )
        });
        shells.chain(agent).collect()
    }

    /// The agent terminal a session row stands for, past the shells.
    fn agent_row(&self, row: usize) -> Option<String> {
        let at = row.checked_sub(self.shell_indices().len())?;
        self.agent.rows().into_iter().nth(at).map(|a| a.id)
    }

    /// Whether the terminal has something to show: a shell, or an agent's.
    pub fn has_screen(&self) -> bool {
        self.active_live().is_some() || self.showing_agent.is_some()
    }

    /// Answers what a row of the session list was asked.
    pub fn on_row(&mut self, ask: crawrad_term_screen::SessionAsk) {
        use crawrad_term_screen::SessionAsk as A;
        let agent = self.agent_row(match ask {
            A::Show(r) | A::Split(r) | A::Close(r) => r,
        });
        match (ask, agent) {
            (A::Show(_), Some(id)) => self.showing_agent = Some(id),
            (A::Close(_), Some(id)) => {
                self.agent.forget(&id);
                if self.showing_agent.as_deref() == Some(id.as_str()) {
                    self.showing_agent = None;
                }
            }
            (A::Split(_), Some(_)) => {}
            (A::Show(row), None) => {
                self.showing_agent = None;
                self.show_shell(row);
            }
            (A::Split(row), None) => self.split_shell(row),
            (A::Close(row), None) => self.close_shell(row),
        }
    }

    /// The shell a view types into: the shown one, or the one `beside` it.
    pub fn live_for(&mut self, beside: bool) -> Option<&mut pty::LiveTerminal> {
        if !beside && self.showing_agent.is_some() {
            return None; // an agent's terminal is read, not typed into
        }
        match beside {
            true => self.split_live_mut(),
            false => self.active_live_mut(),
        }
    }

    /// One frame of a view: tells its shell the grid the view measured,
    /// and answers the screen to draw, `above` lines up the history.
    pub fn frame(
        &mut self,
        beside: bool,
        grid: Option<(u16, u16)>,
        above: usize,
    ) -> Option<crawrad_term_screen::TermScreen> {
        if let (false, Some(id)) = (beside, self.showing_agent.clone()) {
            let lines = grid.map_or(24, |(_, l)| usize::from(l));
            return Some(agent::screen_of_text(&self.agent.text(&id)?, lines));
        }
        let live = self.live_for(beside)?;
        if let Some((columns, lines)) = grid {
            live.resize(pty::GridSize { columns, lines });
        }
        Some(live.screen(above))
    }

    /// How many shells are running: one process per session that has one.
    pub fn running(&self) -> usize {
        self.live.len()
    }

    fn shell_indices(&self) -> Vec<usize> {
        (0..self.sessions.len())
            .filter(|i| !self.sessions[*i].is_welcome)
            .collect()
    }
}

/// One open shell, as the session list draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellRow {
    pub title: String,
    pub cwd: String,
    /// The one the terminal shows.
    pub active: bool,
    /// Shown beside the active one.
    pub split: bool,
}

impl TerminalModel {
    /// **Runs the console program `package` of the workspace `root`** in a terminal of its
    /// own, on show: what it says is seen, it reads what is typed, and the arrow up brings
    /// the line back, to run it with arguments. Answers what to tell the person.
    ///
    /// The terminal of the run before goes, and what still ran in it.
    pub fn run_program(&mut self, package: &str, root: &str) -> String {
        self.end_program();
        let shell = ShellType::here();
        let at = self.open_live_shell(shell, &shell.cwd_for(root));
        self.showing_agent = None;
        self.sessions[at].title = package.to_string();
        self.program = Some(self.sessions[at].id.clone());
        if let Some(why) = self.refused() {
            return format!("built, but could not run {package}: {why}");
        }
        self.send_line(&format!("cargo run -q -p {package}"));
        format!("built — {package} runs in the Terminal")
    }

    /// Ends the program of the last run when it still runs: Windows does not let it be
    /// built again meanwhile. What a program that ended said stays on its screen.
    pub fn free_program(&mut self) {
        if self.running_program().is_some() {
            self.end_program();
        }
    }

    fn end_program(&mut self) {
        let id = self.program.take();
        let at = self
            .sessions
            .iter()
            .position(|s| Some(&s.id) == id.as_ref());
        if let Some(at) = at {
            self.close_session(at);
        }
    }

    /// The terminal of the program Run started, while it runs.
    pub fn running_program(&self) -> Option<&pty::LiveTerminal> {
        let live = self.live.get(self.program.as_ref()?)?;
        live.is_busy().then_some(live)
    }

    /// Stops the program Run started, as Ctrl+C does, and leaves what it said on the
    /// screen. Answers whether there was one.
    pub fn stop_program(&self) -> bool {
        let live = self.running_program();
        if let Some(live) = live {
            live.interrupt();
        }
        live.is_some()
    }
}

/// **The folder a new shell starts in**: the project's, else the open
/// file's, else the current one.
///
/// The project first, as Build and Run use it (and as VS Code's New
/// Terminal does): starting in the open file's folder put a shell in
/// another member's `src/`, where `cargo run -p <member>` still works but
/// every relative path the person types is wrong.
///
/// # Examples
///
/// ```
/// use std::path::Path;
/// use crawrad_terminal::start_folder;
/// let file = Path::new("proj/src/main.rs");
/// assert_eq!(start_folder(Some(file), Some(Path::new("proj"))), "proj");
/// assert_eq!(start_folder(Some(file), None), "proj/src");
/// assert_eq!(start_folder(None, Some(Path::new("proj"))), "proj");
/// assert_eq!(start_folder(None, None), ".");
/// ```
pub fn start_folder(
    open_file: Option<&std::path::Path>,
    project: Option<&std::path::Path>,
) -> String {
    project
        .or_else(|| open_file.and_then(std::path::Path::parent))
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| ".".to_string())
}

impl TerminalModel {
    pub fn new() -> Self {
        Self::fresh()
    }

    /// **Opens a tab with a SHELL RUNNING in it** (#168).
    ///
    /// The tab appears either way: a shell that refuses to start says so
    /// on its own screen, which is where a person is looking, instead of
    /// leaving a tab that does nothing and explains nothing.
    #[note("terminalmodel-open-live-shell")]
    pub fn open_live_shell(&mut self, shell: ShellType, cwd: &str) -> usize {
        let index = self.open_shell(shell, cwd);
        let id = self.sessions[index].id.clone();
        match pty::LiveTerminal::start(shell, cwd, pty::GridSize::default()) {
            Ok(live) => {
                self.live.insert(id, live);
            }
            Err(why) => self.sessions[index].buffer.push(why),
        }
        index
    }

    /// **Types a line into the active tab's shell.**
    ///
    /// Nothing happens on a tab without one, and that is deliberate: the
    /// Welcome page is not a shell and must not pretend to accept input.
    #[note("terminalmodel-send-line")]
    pub fn send_line(&self, command: &str) {
        if let Some(live) = self.active_live() {
            live.send_line(command);
        }
    }

    /// **Stops what the active tab is running.**
    ///
    /// Answers whether there was a shell to tell. A panel that reports
    /// "stopped" over a tab with no shell has lied to the person about the
    /// one thing they pressed the key for.
    #[note("terminalmodel-interrupt")]
    pub fn interrupt(&self) -> bool {
        match self.active_live() {
            Some(live) => {
                live.interrupt();
                true
            }
            None => false,
        }
    }

    /// **What the active tab's screen shows right now.**
    ///
    /// `None` on a tab with no shell, so the panel can tell the difference
    /// between an empty terminal and no terminal at all.
    #[note("terminalmodel-active-text")]
    pub fn active_text(&self) -> Option<String> {
        self.active_live().map(pty::LiveTerminal::text)
    }

    /// **Tells the active tab's shell that the panel is a different size.**
    ///
    /// Answers whether there was a shell to tell. Nothing happens on a tab
    /// without one, and that is not a failure: the Welcome page has no
    /// shell whose idea of the edge could be wrong.
    ///
    /// Called on every frame the panel's measurement changes, so it has to
    /// be cheap when nothing changed -- which is why the comparison lives
    /// in [`pty::LiveTerminal::resize`] and not in the caller: one place
    /// decides, and the caller cannot forget to ask.

    #[note("terminalmodel-resize")]
    pub fn resize(&mut self, size: pty::GridSize) -> bool {
        match self.active_live_mut() {
            Some(live) => {
                live.resize(size);
                true
            }
            None => false,
        }
    }

    /// The shell of the active tab, when it has one.
    #[note("terminalmodel-active-live")]
    pub fn active_live(&self) -> Option<&pty::LiveTerminal> {
        let id = &self.sessions.get(self.active_session_idx)?.id;
        self.live.get(id)
    }

    /// The shell of the active tab, when it has one, to be told something.

    #[note("terminalmodel-active-live-mut")]
    pub fn active_live_mut(&mut self) -> Option<&mut pty::LiveTerminal> {
        let id = self.sessions.get(self.active_session_idx)?.id.clone();
        self.live.get_mut(&id)
    }

    pub fn open_shell(&mut self, shell: ShellType, cwd: &str) -> usize {
        let session = TerminalSession::new_shell(shell, cwd);
        self.sessions.push(session);
        self.active_session_idx = self.sessions.len() - 1;
        self.active_session_idx
    }

    pub fn close_session(&mut self, index: usize) {
        if self.sessions.len() > 1 && index < self.sessions.len() {
            // The shell goes with the tab: dropping the `LiveTerminal`
            // closes its pty, and a panel that forgets a tab must not
            // leave a process behind (#168).
            let gone = self.sessions.remove(index);
            self.live.remove(&gone.id);
            if self.split.as_deref() == Some(gone.id.as_str()) {
                self.split = None;
            }
            // A tab before the active one moves it down a place; closing
            // the active one shows its neighbour, else the last.
            if index < self.active_session_idx {
                self.active_session_idx -= 1;
            }
            if self.active_session_idx >= self.sessions.len() {
                self.active_session_idx = self.sessions.len() - 1;
            }
            // Never the Welcome page while a shell is still open.
            if self.sessions[self.active_session_idx].is_welcome {
                self.active_session_idx = self.sessions.len() - 1;
            }
        }
    }

    pub fn active_session(&self) -> Option<&TerminalSession> {
        self.sessions.get(self.active_session_idx)
    }

    pub fn active_session_mut(&mut self) -> Option<&mut TerminalSession> {
        self.sessions.get_mut(self.active_session_idx)
    }

    pub fn toggle_ai_drawer(&mut self) {
        self.ai_drawer_open = !self.ai_drawer_open;
    }

    pub fn toggle_actions(&mut self) {
        self.actions_panel_open = !self.actions_panel_open;
        if self.actions_panel_open {
            self.snippets_panel_open = false;
        }
    }

    pub fn toggle_snippets(&mut self) {
        self.snippets_panel_open = !self.snippets_panel_open;
        if self.snippets_panel_open {
            self.actions_panel_open = false;
        }
    }

    pub fn toggle_search(&mut self) {
        self.search_open = !self.search_open;
    }
}

#[cfg(test)]
#[path = "test/terminal/test.rs"]
mod test;
