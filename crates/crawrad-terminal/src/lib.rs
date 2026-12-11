#![forbid(unsafe_code)]

pub mod actions;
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
#[derive(Debug, Default)]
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
        self.sessions = vec![TerminalSession::new_welcome()];
        self.active_session_idx = 0;
    }
}

/// **The folder a new shell starts in**: the open file's, else the
/// project's, else the current one.
///
/// # Examples
///
/// ```
/// use std::path::Path;
/// use crawrad_terminal::start_folder;
/// let file = Path::new("proj/src/main.rs");
/// assert_eq!(start_folder(Some(file), Some(Path::new("proj"))), "proj/src");
/// assert_eq!(start_folder(None, Some(Path::new("proj"))), "proj");
/// assert_eq!(start_folder(None, None), ".");
/// ```
pub fn start_folder(
    open_file: Option<&std::path::Path>,
    project: Option<&std::path::Path>,
) -> String {
    open_file
        .and_then(std::path::Path::parent)
        .or(project)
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
            if self.active_session_idx >= self.sessions.len() {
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
