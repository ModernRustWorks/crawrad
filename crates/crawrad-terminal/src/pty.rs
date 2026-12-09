//! **A terminal that stays alive** (#168).
//!
//! `run::run_once` starts a shell, runs one command and lets it die. That
//! is honest, and it is not a terminal: `cd` does not stick, a variable
//! does not survive, and nothing that asks a question can be answered.
//!
//! This is the real thing — a pseudo-terminal with the shell living inside
//! it, the bytes it writes parsed by `alacritty_terminal`, and a grid of
//! characters to draw. The IDE draws the grid; everything up to the grid
//! is here, where it can be driven without a window.

use std::sync::Arc;

use alacritty_terminal::event::{Event, EventListener, WindowSize};
use alacritty_terminal::event_loop::{EventLoop, Msg, Notifier};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::tty;
use crawrad_note::note;

use crate::session::ShellType;

/// The size of the grid, in cells.
///
/// The pixel sizes are what a pty is told so that a program asking "how
/// wide am I" gets an answer; nothing here draws, so they are a plausible
/// cell and not a measurement.
#[note("pty-grid-size")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridSize {
    pub columns: u16,
    pub lines: u16,
}

impl Default for GridSize {
    fn default() -> Self {
        Self {
            columns: 120,
            lines: 30,
        }
    }
}

impl Dimensions for GridSize {
    fn total_lines(&self) -> usize {
        self.lines as usize
    }
    fn screen_lines(&self) -> usize {
        self.lines as usize
    }
    fn columns(&self) -> usize {
        self.columns as usize
    }
}

/// The terminal's events, which this crate does not need yet.
///
/// A listener is required by the type; dropping every event is a decision
/// and not an oversight -- the IDE polls the grid when it draws, so there
/// is nothing to wake up. Title changes and the bell arrive here when they
/// are wanted.
#[derive(Clone, Copy, Default)]
struct Deaf;

impl EventListener for Deaf {
    fn send_event(&self, _event: Event) {}
}

/// **A shell living in a pseudo-terminal.**
///
/// Dropping it closes the pty, which ends the shell: a panel that forgets
/// a tab must not leave a process behind.
#[note("pty-live-terminal")]
pub struct LiveTerminal {
    term: Arc<FairMutex<Term<Deaf>>>,
    notifier: Notifier,
    size: GridSize,
}

impl LiveTerminal {
    /// **Starts `shell` in `cwd`**, with a grid of `size`.
    ///
    /// # Errors
    ///
    /// A phrase for the panel: the shell could not be started.
    #[note("pty-live-terminal-start")]
    pub fn start(shell: ShellType, cwd: &str, size: GridSize) -> Result<Self, String> {
        // **Before the shell exists**, because the flag is inherited at
        // creation: a child that starts with Ctrl+C ignored ignores the
        // panel's interrupt for the rest of its life.
        crawrad_os::console::let_ctrl_c_reach_children();
        let options = tty::Options {
            shell: Some(tty::Shell::new(shell.executable().to_string(), Vec::new())),
            working_directory: match cwd.trim().is_empty() {
                true => None,
                false => Some(std::path::PathBuf::from(cwd)),
            },
            drain_on_exit: false,
            env: std::collections::HashMap::new(),
            #[cfg(target_os = "windows")]
            escape_args: true,
        };
        let window = WindowSize {
            num_lines: size.lines,
            num_cols: size.columns,
            cell_width: 8,
            cell_height: 16,
        };
        let pty = tty::new(&options, window, 0)
            .map_err(|e| format!("{} could not be started: {e}", shell.display_name()))?;
        let term = Arc::new(FairMutex::new(Term::new(Config::default(), &size, Deaf)));
        let loop_ = EventLoop::new(Arc::clone(&term), Deaf, pty, false, false)
            .map_err(|e| format!("the terminal could not be started: {e}"))?;
        let notifier = Notifier(loop_.channel());
        loop_.spawn();
        Ok(Self {
            term,
            notifier,
            size,
        })
    }

    /// **Types into the shell**, exactly as a keyboard would.
    #[note("pty-live-terminal-send")]
    pub fn send(&self, text: &str) {
        let bytes: Vec<u8> = text.as_bytes().to_vec();
        self.notifier.0.send(Msg::Input(bytes.into())).ok();
    }

    /// **Types a line and presses Enter.**
    #[note("pty-live-terminal-send-line")]
    pub fn send_line(&self, command: &str) {
        self.send(&format!("{command}\r"));
    }

    /// **Stops what is running**, as Ctrl+C does at a terminal.
    ///
    /// One byte, `ETX`. It is not a message to the shell: the pty's own
    /// line discipline reads it and signals the FOREGROUND process group,
    /// which is why it reaches a `cargo run` the panel started and not just
    /// the shell sitting behind it.
    ///
    /// **On Windows the byte alone is not enough**, and that was measured:
    /// the pseudo-console does raise the event, but a process can have
    /// Ctrl+C ignored and the flag is INHERITED by every child it creates,
    /// so everything in the pty ignored it. `start` clears the flag before
    /// the shell exists, through
    /// `crawrad_os::console::let_ctrl_c_reach_children`.
    ///
    /// This is the first thing #200 asks for, and the reason it is first is
    /// written there: a panel that starts what it cannot stop is a defect,
    /// not a missing feature.
    #[note("pty-live-terminal-interrupt")]
    pub fn interrupt(&self) {
        self.send("\u{3}");
    }

    /// **The visible grid, one string per line**, with the trailing blanks
    /// taken off -- a panel that draws 120 spaces per line draws nothing
    /// and scrolls forever.
    #[note("pty-live-terminal-lines")]
    pub fn lines(&self) -> Vec<String> {
        let term = self.term.lock();
        let grid = term.grid();
        (0..grid.screen_lines())
            .map(|l| {
                let row = &grid[alacritty_terminal::index::Line(l as i32)];
                let text: String = (0..grid.columns())
                    .map(|c| row[alacritty_terminal::index::Column(c)].c)
                    .collect();
                text.trim_end().to_string()
            })
            .collect()
    }

    /// Everything on the screen, as one block of text.
    #[note("pty-live-terminal-text")]
    pub fn text(&self) -> String {
        self.lines().join("\n")
    }

    /// The grid this terminal was started with.
    #[note("pty-live-terminal-size")]
    pub fn size(&self) -> GridSize {
        self.size
    }
}

impl std::fmt::Debug for LiveTerminal {
    /// Prints the grid's size, never the screen: a terminal's contents are
    /// whatever the person was doing, and a log is not the place for it.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LiveTerminal")
            .field("columns", &self.size.columns)
            .field("lines", &self.size.lines)
            .finish_non_exhaustive()
    }
}

impl Drop for LiveTerminal {
    fn drop(&mut self) {
        self.notifier.0.send(Msg::Shutdown).ok();
    }
}

#[cfg(test)]
#[path = "test/pty/test.rs"]
mod test;
