//! **The colour the shell wrote**, kept instead of thrown away (#200).
//!
//! `cargo` writes in colour: the warnings are yellow, the errors red, the
//! file:line underlined. `alacritty_terminal` reads every bit of it — each
//! cell carries its foreground, its background and its attributes — and
//! [`crate::pty::LiveTerminal::lines`] reads `cell.c` and drops the rest. That
//! is the difference between reading a build and squinting at one.
//!
//! This module is the other half of that read. It turns a row of cells into
//! **runs**: stretches of text drawn one way. A screen of `cargo` output is a
//! few dozen runs, not four thousand cells, and a drawer that paints runs
//! paints the line in a handful of calls.
//!
//! # What is resolved here, and what is left to the scheme
//!
//! `inverse` and `hidden` are **resolved**: inverse swaps the ink and the
//! paper, hidden makes the ink the paper. They are resolved because a drawer
//! that forgets to swap shows the wrong thing, and this is the one place that
//! knows. Neither survives as a flag, so there is nothing left to forget.
//!
//! `bold` and `dim` are **not** resolved. Whether bold also brightens one of
//! the sixteen slots is a property of the colour scheme — `alacritty` itself
//! makes it a setting — and deciding it here would take the choice away from
//! the theme.
//!
//! A slot is a SLOT and not a pixel. `Ink::Slot(1)` is "what this scheme
//! calls red", which is the only honest answer a parser can give.

use alacritty_terminal::grid::Row;
use alacritty_terminal::index::Column;
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::vte::ansi::{Color, NamedColor};
use crawrad_note::note;

#[note("paint-foreground")]
const FOREGROUND: usize = NamedColor::Foreground as usize;

#[note("paint-background")]
const BACKGROUND: usize = NamedColor::Background as usize;

#[note("paint-ink")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    /// The panel's own text colour.
    Foreground,
    /// The panel's own background.
    Background,
    /// One of the SIXTEEN the colour scheme names, by its slot. Not a pixel:
    /// slot 1 is whatever the person's scheme calls red.
    Slot(u8),
    /// An exact colour, which the scheme has no say over.
    Rgb { red: u8, green: u8, blue: u8 },
}

impl Ink {
    #[note("paint-ink-of-index")]
    pub fn of_index(index: u8) -> Ink {
        match index {
            0..=15 => Ink::Slot(index),
            16..=231 => {
                let cube = u32::from(index) - 16;
                Ink::Rgb {
                    red: step(cube / 36),
                    green: step((cube % 36) / 6),
                    blue: step(cube % 6),
                }
            }
            232..=255 => {
                let grey = 8 + (u32::from(index) - 232) * 10;
                let grey = u8::try_from(grey).unwrap_or(u8::MAX);
                Ink::Rgb {
                    red: grey,
                    green: grey,
                    blue: grey,
                }
            }
        }
    }

    #[note("paint-ink-of-colour")]
    fn of_colour(colour: Color) -> Ink {
        match colour {
            Color::Spec(rgb) => Ink::Rgb {
                red: rgb.r,
                green: rgb.g,
                blue: rgb.b,
            },
            Color::Indexed(index) => Ink::of_index(index),
            Color::Named(named) => match named as usize {
                index @ 0..=15 => Ink::Slot(u8::try_from(index).unwrap_or(0)),
                FOREGROUND => Ink::Foreground,
                BACKGROUND => Ink::Background,
                // The cursor's own colour, and the renderer's dim and bright
                // slots, cannot be named by an SGR sequence, so no cell
                // carries one. They fall to the foreground rather than get a
                // variant for something nothing produces.
                _ => Ink::Foreground,
            },
        }
    }
}

#[note("paint-step")]
fn step(sixth: u32) -> u8 {
    match sixth {
        0 => 0,
        other => u8::try_from(55 + other * 40).unwrap_or(u8::MAX),
    }
}

#[note("paint-underline")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Underline {
    /// Nothing under the text.
    #[default]
    None,
    /// One straight line.
    Single,
    /// Two straight lines.
    Double,
    /// A wave, which is how a mistake is marked.
    Curl,
    Dotted,
    Dashed,
}

#[note("paint-style")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    /// The colour of the glyphs.
    pub ink: Ink,
    /// The colour behind them.
    pub paper: Ink,
    /// Whether the scheme should draw it heavier. Whether it also brightens
    /// the slot is the scheme's call and not decided here.
    pub bold: bool,
    /// Whether the scheme should draw it fainter.
    pub dim: bool,
    pub italic: bool,
    /// Which of the five lines goes under it.
    pub underline: Underline,
    pub struck_through: bool,
}

impl Default for Style {
    fn default() -> Self {
        Style {
            ink: Ink::Foreground,
            paper: Ink::Background,
            bold: false,
            dim: false,
            italic: false,
            underline: Underline::None,
            struck_through: false,
        }
    }
}

impl Style {
    #[note("paint-style-of-cell")]
    pub fn of_cell(cell: &Cell) -> Style {
        let flags = cell.flags;
        let mut ink = Ink::of_colour(cell.fg);
        let mut paper = Ink::of_colour(cell.bg);

        if flags.contains(Flags::INVERSE) {
            std::mem::swap(&mut ink, &mut paper);
        }
        // Hidden text is still THERE -- it is selectable and it is copied --
        // so the cell keeps its character and loses only its contrast.
        if flags.contains(Flags::HIDDEN) {
            ink = paper;
        }

        Style {
            ink,
            paper,
            bold: flags.contains(Flags::BOLD),
            dim: flags.contains(Flags::DIM),
            italic: flags.contains(Flags::ITALIC),
            underline: underline_of(flags),
            struck_through: flags.contains(Flags::STRIKEOUT),
        }
    }
}

#[note("paint-underline-of")]
fn underline_of(flags: Flags) -> Underline {
    for (flag, underline) in [
        (Flags::UNDERCURL, Underline::Curl),
        (Flags::DOTTED_UNDERLINE, Underline::Dotted),
        (Flags::DASHED_UNDERLINE, Underline::Dashed),
        (Flags::DOUBLE_UNDERLINE, Underline::Double),
        (Flags::UNDERLINE, Underline::Single),
    ] {
        if flags.contains(flag) {
            return underline;
        }
    }
    Underline::None
}

#[note("paint-run")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// The characters, in the order they are on the line.
    pub text: String,
    /// How all of them are drawn.
    pub style: Style,
}

impl Run {
    /// This run in the screen's terms, the ones the view draws.
    #[note("paint-run-for-screen")]
    pub fn for_screen(self) -> crawrad_term_screen::TermRun {
        let ink = |i: Ink| match i {
            Ink::Foreground => crawrad_term_screen::TermInk::Foreground,
            Ink::Background => crawrad_term_screen::TermInk::Background,
            Ink::Slot(n) => crawrad_term_screen::TermInk::Slot(n),
            Ink::Rgb { red, green, blue } => crawrad_term_screen::TermInk::Rgb(red, green, blue),
        };
        crawrad_term_screen::TermRun {
            ink: ink(self.style.ink),
            paper: ink(self.style.paper),
            bold: self.style.bold,
            dim: self.style.dim,
            underline: self.style.underline != Underline::None,
            text: self.text,
        }
    }
}

#[note("paint-runs-of-row")]
pub fn runs_of_row(row: &Row<Cell>) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();

    for column in 0..row.len() {
        let cell = &row[Column(column)];
        // The second half of a wide character is a placeholder the grid keeps
        // so the columns line up. Reading it would double the character.
        if cell
            .flags
            .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
        {
            continue;
        }
        let style = Style::of_cell(cell);
        match runs.last_mut() {
            Some(run) if run.style == style => run.text.push(cell.c),
            _ => runs.push(Run {
                text: cell.c.to_string(),
                style,
            }),
        }
    }

    trim_blank(&mut runs);
    runs
}

#[note("paint-trim-blank")]
fn trim_blank(runs: &mut Vec<Run>) {
    while let Some(run) = runs.last_mut() {
        let blank = run.style.paper == Ink::Background
            && run.style.underline == Underline::None
            && !run.style.struck_through;
        if !blank {
            return;
        }
        let kept = run.text.trim_end_matches(' ');
        if kept.len() == run.text.len() {
            return;
        }
        if kept.is_empty() {
            runs.pop();
            continue;
        }
        run.text.truncate(kept.len());
        return;
    }
}

#[cfg(test)]
#[path = "test/paint/test.rs"]
mod test;
