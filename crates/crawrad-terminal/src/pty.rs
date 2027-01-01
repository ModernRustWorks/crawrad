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

/// The grid of cells a `Term` keeps -- the screen and the history above it.

#[note("pty-screen")]
type Screen = alacritty_terminal::grid::Grid<alacritty_terminal::term::cell::Cell>;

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

#[note("pty-grab")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Grab {
    /// Exactly the cells dragged over: the plain drag.
    #[default]
    Cells,
    /// A rectangle, which is how a column of numbers is taken out of a table.
    Block,
    /// Out to the ends of the word: the double click.
    Word,
    /// Whole lines, however they wrapped: the triple click.
    Lines,
}

impl Grab {
    /// The grab a press asks for, by its clicks and Alt.
    #[note("pty-grab-of")]
    pub fn of(clicks: u32, block: bool) -> Grab {
        match (block, clicks) {
            (true, _) => Grab::Block,
            (false, 2) => Grab::Word,
            (false, 3..) => Grab::Lines,
            _ => Grab::Cells,
        }
    }

    #[note("pty-grab-kind")]
    fn kind(self) -> alacritty_terminal::selection::SelectionType {
        use alacritty_terminal::selection::SelectionType;
        match self {
            Grab::Cells => SelectionType::Simple,
            Grab::Block => SelectionType::Block,
            Grab::Word => SelectionType::Semantic,
            Grab::Lines => SelectionType::Lines,
        }
    }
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
    /// The shell in a tree that dies with this session (#375): closing the
    /// pseudoconsole alone left a shell closed right after it opened running.
    #[cfg(windows)]
    _shell: Option<crawrad_os::tree::ProcessTree>,
    shell_pid: Option<u32>,
    /// The terminal's side of the pty, to ask what runs in it.
    #[cfg(not(windows))]
    screen: Option<std::fs::File>,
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
        #[cfg(target_os = "windows")]
        let shell_pid = pty.child_watcher().pid().map(std::num::NonZeroU32::get);
        #[cfg(not(target_os = "windows"))]
        let shell_pid = Some(pty.child().id());
        #[cfg(not(windows))]
        let screen = pty.file().try_clone().ok();
        #[cfg(windows)]
        let shell_tree =
            shell_pid.and_then(|pid| crawrad_os::tree::ProcessTree::adopt_pid(pid).ok());
        let term = Arc::new(FairMutex::new(Term::new(Config::default(), &size, Deaf)));
        let loop_ = EventLoop::new(Arc::clone(&term), Deaf, pty, false, false)
            .map_err(|e| format!("the terminal could not be started: {e}"))?;
        let notifier = Notifier(loop_.channel());
        loop_.spawn();
        Ok(Self {
            term,
            notifier,
            size,
            #[cfg(windows)]
            _shell: shell_tree,
            shell_pid,
            #[cfg(not(windows))]
            screen,
        })
    }

    /// Whether the shell runs something now, and does not only wait at its prompt.
    pub fn is_busy(&self) -> bool {
        #[cfg(windows)]
        return self.shell_pid.is_some_and(crawrad_os::tree::has_children);
        #[cfg(not(windows))]
        {
            let now = self
                .screen
                .as_ref()
                .and_then(crawrad_os::console::foreground_group);
            now.is_some_and(|now| Some(now) != self.shell_pid)
        }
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

    /// **How many lines are above the screen**, waiting to be scrolled to.
    ///
    /// It was never zero. `alacritty_terminal`'s own default keeps 10 000
    /// lines of history, so every line that scrolled off has been in memory
    /// all along -- #200 says *"the grid is what fits; what scrolled off is
    /// gone"*, and that was wrong about the cause. Nothing was lost: it was
    /// thrown away on the way to the screen, by `lines`, which reads the
    /// visible rows and no others.
    ///
    /// Measured: a shell with a six-line grid, asked to echo twenty-one
    /// lines, showed none of the first and held 62 in history.

    #[note("pty-live-terminal-scrollback")]
    pub fn scrollback(&self) -> usize {
        use alacritty_terminal::grid::Dimensions as _;
        self.term.lock().grid().history_size()
    }

    /// **The screen as it would look scrolled up by `above` lines.**
    ///
    /// `above` of 0 is [`Self::lines`]; `above` of [`Self::scrollback`] is
    /// the oldest thing the terminal still remembers. More than that is
    /// CLAMPED rather than refused: a scroll gesture that reaches the top
    /// should stop at the top, not fail, and the panel should not have to
    /// know the history's size to ask.

    #[note("pty-live-terminal-lines-from")]
    pub fn lines_from(&self, above: usize) -> Vec<String> {
        let term = self.term.lock();
        let grid = term.grid();
        let above = above.min(Self::history_of(grid)) as i32;
        (0..grid.screen_lines())
            .map(|l| Self::row_text(grid, l as i32 - above))
            .collect()
    }

    /// **The visible grid, one string per line**, with the trailing blanks
    /// taken off -- a panel that draws 120 spaces per line draws nothing
    /// and scrolls forever.
    #[note("pty-live-terminal-lines")]
    pub fn lines(&self) -> Vec<String> {
        let term = self.term.lock();
        let grid = term.grid();
        (0..grid.screen_lines())
            .map(|l| Self::row_text(grid, l as i32))
            .collect()
    }

    /// One row of the grid as text, blanks at the end taken off.
    ///
    /// A NEGATIVE index is a line of history: that is how
    /// `alacritty_terminal` addresses what scrolled off, and it is the whole
    /// reason `lines_from` is three lines rather than a second reader.

    #[note("pty-live-terminal-row-text")]
    fn row_text(grid: &Screen, line: i32) -> String {
        let row = &grid[alacritty_terminal::index::Line(line)];
        let text: String = (0..grid.columns())
            .map(|c| row[alacritty_terminal::index::Column(c)].c)
            .collect();
        text.trim_end().to_string()
    }

    /// How much history the grid holds, without borrowing the lock twice.

    #[note("pty-live-terminal-history-of")]
    fn history_of(grid: &Screen) -> usize {
        use alacritty_terminal::grid::Dimensions as _;
        grid.history_size()
    }

    /// The screen `above` lines up the history, read in one lock.
    #[note("pty-liveterminal-screen")]
    pub fn screen(&self, above: usize) -> crawrad_term_screen::TermScreen {
        let term = self.term.lock();
        let grid = term.grid();
        let history = Self::history_of(grid);
        let above = above.min(history);
        let rows = (0..grid.screen_lines())
            .map(|l| {
                let line = alacritty_terminal::index::Line(l as i32 - above as i32);
                crate::paint::runs_of_row(&grid[line])
                    .into_iter()
                    .map(crate::paint::Run::for_screen)
                    .collect()
            })
            .collect();
        let shown = term
            .mode()
            .contains(alacritty_terminal::term::TermMode::SHOW_CURSOR);
        let at = grid.cursor.point;
        let line = at.line.0 + above as i32;
        let cursor = (shown && line >= 0 && (line as usize) < grid.screen_lines())
            .then_some((line as usize, at.column.0));
        let range = term.selection.as_ref().and_then(|s| s.to_range(&term));
        let selected = range.map_or_else(Vec::new, |r| {
            (0..grid.screen_lines())
                .filter_map(|row| {
                    let line = row as i32 - above as i32;
                    let on = |c: &usize| r.contains(point(line, *c));
                    let first = (0..grid.columns()).find(on)?;
                    let last = (0..grid.columns()).rev().find(on)?;
                    Some((row, first, last + 1))
                })
                .collect()
        });
        crawrad_term_screen::TermScreen {
            rows,
            cursor,
            history,
            selected,
        }
    }

    #[note("pty-liveterminal-painted-lines")]
    pub fn painted_lines(&self) -> Vec<Vec<crate::paint::Run>> {
        let term = self.term.lock();
        let grid = term.grid();
        (0..grid.screen_lines())
            .map(|line| {
                crate::paint::runs_of_row(&grid[alacritty_terminal::index::Line(line as i32)])
            })
            .collect()
    }

    /// Carries out a gesture on the screen; a copy answers its text.
    #[note("pty-liveterminal-apply")]
    pub fn apply(&mut self, gesture: crawrad_term_screen::TermGesture) -> Option<String> {
        use crawrad_term_screen::TermGesture as G;
        match gesture {
            G::Send(bytes) => {
                self.clear_select();
                self.send(&bytes);
            }
            G::Select {
                line,
                column,
                clicks,
                block,
            } => {
                self.start_select(line, column, Grab::of(clicks, block));
            }
            G::Extend { line, column } => self.extend_select(line, column),
            G::Clear => self.clear_select(),
            G::Copy => {
                let text = self.selected();
                self.clear_select();
                return text;
            }
        }
        None
    }

    #[note("pty-liveterminal-start-select")]
    pub fn start_select(&mut self, line: i32, column: usize, grab: Grab) {
        let at = point(line, column);
        self.term.lock().selection = Some(alacritty_terminal::selection::Selection::new(
            grab.kind(),
            at,
            alacritty_terminal::index::Side::Left,
        ));
    }

    #[note("pty-liveterminal-extend-select")]
    pub fn extend_select(&mut self, line: i32, column: usize) {
        let at = point(line, column);
        if let Some(selection) = self.term.lock().selection.as_mut() {
            selection.update(at, alacritty_terminal::index::Side::Right);
        }
    }

    #[note("pty-liveterminal-clear-select")]
    pub fn clear_select(&mut self) {
        self.term.lock().selection = None;
    }

    #[note("pty-liveterminal-selected")]
    pub fn selected(&self) -> Option<String> {
        self.term.lock().selection_to_string()
    }

    #[note("pty-liveterminal-selected-cells")]
    pub fn selected_cells(&self) -> Option<alacritty_terminal::selection::SelectionRange> {
        let term = self.term.lock();
        term.selection.as_ref()?.to_range(&term)
    }

    /// Everything on the screen, as one block of text.
    #[note("pty-live-terminal-text")]
    pub fn text(&self) -> String {
        self.lines().join("\n")
    }

    /// **Tells the shell the grid is a different size now.**
    ///
    /// TWO things are told, and leaving either out is a defect of its own.
    /// The parser is resized so the next line wraps where the panel's edge
    /// actually is, and **the pty is resized too** -- which is the half a
    /// program asks about: `cargo` reads the width to lay out its columns,
    /// and anything full-screen redraws itself from it. A parser resized
    /// alone would wrap text the shell had already wrapped somewhere else.
    ///
    /// A size of zero in either direction is IGNORED rather than passed on.
    /// A panel in the frame before its first layout measures zero, and a
    /// terminal of zero columns is a terminal that cannot be drawn in or
    /// reasoned about -- `alacritty_terminal` clamps it, and the shell on
    /// the other side is told something no real window ever reports.

    #[note("pty-live-terminal-resize")]
    pub fn resize(&mut self, size: GridSize) {
        if size.columns == 0 || size.lines == 0 || size == self.size {
            return;
        }
        self.size = size;
        self.term.lock().resize(size);
        self.notifier
            .0
            .send(Msg::Resize(WindowSize {
                num_lines: size.lines,
                num_cols: size.columns,
                cell_width: 8,
                cell_height: 16,
            }))
            .ok();
    }

    /// The grid this terminal has NOW -- what it started with until
    /// [`Self::resize`] says otherwise.
    #[note("pty-live-terminal-size")]
    pub fn size(&self) -> GridSize {
        self.size
    }
}

#[note("pty-point")]
fn point(line: i32, column: usize) -> alacritty_terminal::index::Point {
    alacritty_terminal::index::Point::new(
        alacritty_terminal::index::Line(line),
        alacritty_terminal::index::Column(column),
    )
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
