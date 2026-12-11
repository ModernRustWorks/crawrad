//! **What a terminal screen shows** (#200): rows of styled runs, and a cursor.
//!
//! The terminal engine is GPL and the view that draws it ships inside user
//! apps under MIT/Apache. The engine writes a screen in these types and the
//! view draws them; neither knows the other, and nothing has to translate
//! between them. No dependencies, on purpose: both sides can take it.

#![forbid(unsafe_code)]

/// An ink as a terminal names it: the scheme decides the colour of all but `Rgb`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TermInk {
    /// The view's own text colour.
    Foreground,
    /// The view's own background.
    Background,
    /// One of the sixteen colours of the scheme, by its slot.
    Slot(u8),
    /// An exact colour, which the scheme has no say over.
    Rgb(u8, u8, u8),
}

/// A stretch of a row drawn one way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TermRun {
    pub text: String,
    pub ink: TermInk,
    pub paper: TermInk,
    pub bold: bool,
    pub dim: bool,
    pub underline: bool,
}

/// One frame of a terminal.
///
/// # Examples
///
/// ```
/// use crawrad_term_screen::{TermInk, TermRun, TermScreen};
/// let prompt = TermRun {
///     text: "PS> ".into(),
///     ink: TermInk::Foreground,
///     paper: TermInk::Background,
///     bold: false,
///     dim: false,
///     underline: false,
/// };
/// let screen = TermScreen { rows: vec![vec![prompt]], cursor: Some((0, 4)), history: 0, selected: vec![] };
/// assert_eq!(screen.cursor, Some((0, 4)));
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct TermScreen {
    /// The rows on screen, each in runs of one style.
    pub rows: Vec<Vec<TermRun>>,
    /// The cursor as (row, column) on this screen, `None` when hidden or
    /// scrolled out of view.
    pub cursor: Option<(usize, usize)>,
    /// How many lines of history lie above the live screen.
    pub history: usize,
    /// What is selected, as (row, first column, column past the last).
    pub selected: Vec<(usize, usize, usize)>,
}

/// **A gesture on a terminal's screen**, in its cells, for the engine to
/// carry out: what the person typed or pointed at, nothing drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TermGesture {
    /// These bytes, typed into the shell.
    Send(String),
    /// A press at (line, column): two clicks take the word, three the
    /// line, `block` a rectangle. `line` is the grid's: 0 is the live
    /// screen's top, negative is history -- the view scrolled up says so.
    Select {
        line: i32,
        column: usize,
        clicks: u32,
        block: bool,
    },
    /// The selection drawn on to (line, column).
    Extend { line: i32, column: usize },
    /// A click that selected nothing.
    Clear,
    /// The selection, to the clipboard.
    Copy,
}

/// What a row of a terminal's session list was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionAsk {
    Show(usize),
    Split(usize),
    Close(usize),
}

/// A session row's text: the shell's name and its folder's last two parts
/// -- enough to tell `app\src` from `lib\src` without full paths.
///
/// # Examples
///
/// ```
/// use crawrad_term_screen::row_label;
/// assert_eq!(row_label("pwsh", r"E:\work\app\src"), r"pwsh  app\src");
/// assert_eq!(row_label("cmd", ""), "cmd");
/// ```
pub fn row_label(title: &str, folder: &str) -> String {
    let parts: Vec<&str> = folder
        .split(['\\', '/'])
        .filter(|p| !p.is_empty())
        .collect();
    let tail = parts[parts.len().saturating_sub(2)..].join("\\");
    match tail.is_empty() {
        true => title.to_string(),
        false => format!("{title}  {tail}"),
    }
}
