//! **The colour the shell wrote** (#200), proven two ways: against rows built
//! by hand, and against a REAL `alacritty_terminal` fed real escape
//! sequences. The second kind is what says the sequences mean what I think.

use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::grid::Row;
use alacritty_terminal::index::Line;
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::{Color, NamedColor, Processor};

use crate::paint::{Ink, Run, Style, Underline, runs_of_row};
use crate::pty::GridSize;

/// The terminal's events are not needed to read a grid.
#[derive(Clone, Copy, Default)]
struct Deaf;

impl EventListener for Deaf {
    fn send_event(&self, _event: Event) {}
}

/// Feeds bytes to a real terminal and gives back the first row's runs.
fn painted(bytes: &str) -> Vec<Run> {
    let size = GridSize {
        columns: 40,
        lines: 4,
    };
    let mut term = Term::new(Config::default(), &size, Deaf);
    let mut parser: Processor = Processor::default();
    parser.advance(&mut term, bytes.as_bytes());
    runs_of_row(&term.grid()[Line(0)])
}

/// A row of `width` cells with `text` written across it, unstyled.
fn row(text: &str, width: usize) -> Row<Cell> {
    let mut cells = vec![Cell::default(); width];
    for (cell, c) in cells.iter_mut().zip(text.chars()) {
        cell.c = c;
    }
    Row::from_vec(cells, text.chars().count())
}

// --- against a real terminal ------------------------------------------------

#[test]
fn plain_text_is_one_run_in_the_panels_own_colours() {
    let runs = painted("compiling");

    assert_eq!(runs.len(), 1, "{runs:?}");
    assert_eq!(runs[0].text, "compiling");
    assert_eq!(runs[0].style, Style::default());
}

#[test]
fn a_red_word_is_its_own_run_and_what_is_around_it_is_not_red() {
    // This is the whole point of the issue: `cargo` writes `error` in red.
    let runs = painted("ok \x1b[31merror\x1b[0m done");

    let shape: Vec<(&str, Ink)> = runs
        .iter()
        .map(|run| (run.text.as_str(), run.style.ink))
        .collect();
    assert_eq!(
        shape,
        vec![
            ("ok ", Ink::Foreground),
            ("error", Ink::Slot(1)),
            (" done", Ink::Foreground),
        ]
    );
}

#[test]
fn a_background_colour_is_read_as_well_as_a_foreground_one() {
    let runs = painted("\x1b[44mblue behind\x1b[0m");

    assert_eq!(runs.len(), 1, "{runs:?}");
    assert_eq!(runs[0].style.paper, Ink::Slot(4));
    assert_eq!(runs[0].style.ink, Ink::Foreground);
}

#[test]
fn bold_italic_and_underline_arrive_as_attributes_and_not_as_text() {
    let runs = painted("\x1b[1;3;4mloud\x1b[0m");

    assert_eq!(runs.len(), 1, "{runs:?}");
    assert_eq!(runs[0].text, "loud", "an attribute leaked into the text");
    assert!(runs[0].style.bold);
    assert!(runs[0].style.italic);
    assert_eq!(runs[0].style.underline, Underline::Single);
}

#[test]
fn a_true_colour_is_kept_exactly_and_not_rounded_to_a_slot() {
    let runs = painted("\x1b[38;2;17;34;51mexact\x1b[0m");

    assert_eq!(
        runs[0].style.ink,
        Ink::Rgb {
            red: 17,
            green: 34,
            blue: 51
        }
    );
}

#[test]
fn a_palette_index_outside_the_sixteen_becomes_its_exact_colour() {
    // 196 is the cube's own red. A drawer must not need the xterm table.
    let runs = painted("\x1b[38;5;196mred\x1b[0m");

    assert_eq!(
        runs[0].style.ink,
        Ink::Rgb {
            red: 255,
            green: 0,
            blue: 0
        }
    );
}

#[test]
fn a_palette_index_inside_the_sixteen_stays_a_slot_the_scheme_decides() {
    let runs = painted("\x1b[38;5;9mbright\x1b[0m");

    assert_eq!(
        runs[0].style.ink,
        Ink::Slot(9),
        "slot 9 is whatever the scheme calls bright red"
    );
}

#[test]
fn inverse_swaps_the_ink_and_the_paper_so_a_drawer_cannot_forget() {
    let runs = painted("\x1b[7mflipped\x1b[0m");

    assert_eq!(runs[0].style.ink, Ink::Background);
    assert_eq!(runs[0].style.paper, Ink::Foreground);
}

#[test]
fn hidden_keeps_the_character_and_loses_only_the_contrast() {
    // The text is still there to select and to copy; it is just not legible.
    let runs = painted("\x1b[8msecret\x1b[0m");

    assert_eq!(runs[0].text, "secret");
    assert_eq!(runs[0].style.ink, runs[0].style.paper);
}

#[test]
fn the_runs_of_a_line_nothing_was_written_to_are_none() {
    let runs = painted("");

    assert_eq!(runs, Vec::new(), "{runs:?}");
}

#[test]
fn a_wide_character_is_not_doubled_by_its_placeholder() {
    // The grid keeps a spacer cell after a wide character so the columns line
    // up. Reading it puts a space inside the text.
    let runs = painted("\u{4e2d}x");

    let text: String = runs.iter().map(|run| run.text.as_str()).collect();
    assert_eq!(text, "\u{4e2d}x");
}

// --- against rows built by hand --------------------------------------------

#[test]
fn the_trailing_blank_is_dropped_because_a_panel_of_spaces_scrolls_for_ever() {
    let runs = runs_of_row(&row("hi", 40));

    assert_eq!(runs.len(), 1, "{runs:?}");
    assert_eq!(runs[0].text, "hi");
}

#[test]
fn a_bar_of_coloured_spaces_at_the_end_of_the_line_is_not_blank() {
    // A program draws a progress bar with spaces on a coloured background.
    // Trimming by "it is a space" erases it.
    let mut cells = vec![Cell::default(); 10];
    for (index, cell) in cells.iter_mut().enumerate() {
        if index < 2 {
            cell.c = if index == 0 { 'o' } else { 'k' };
        } else if index < 6 {
            cell.c = ' ';
            cell.bg = Color::Named(NamedColor::Green);
        }
    }
    let runs = runs_of_row(&Row::from_vec(cells, 10));

    assert_eq!(runs.len(), 2, "{runs:?}");
    assert_eq!(runs[0].text, "ok");
    assert_eq!(runs[1].text, "    ", "the bar was trimmed away");
    assert_eq!(runs[1].style.paper, Ink::Slot(2));
}

#[test]
fn an_underlined_space_at_the_end_of_the_line_is_not_blank_either() {
    let mut cells = vec![Cell::default(); 8];
    cells[0].c = 'a';
    for cell in cells.iter_mut().take(4).skip(1) {
        cell.c = ' ';
        cell.flags = Flags::UNDERLINE;
    }
    let runs = runs_of_row(&Row::from_vec(cells, 8));

    assert_eq!(runs.len(), 2, "{runs:?}");
    assert_eq!(runs[1].text, "   ");
    assert_eq!(runs[1].style.underline, Underline::Single);
}

#[test]
fn the_five_underlines_are_told_apart() {
    for (flag, expected) in [
        (Flags::UNDERLINE, Underline::Single),
        (Flags::DOUBLE_UNDERLINE, Underline::Double),
        (Flags::UNDERCURL, Underline::Curl),
        (Flags::DOTTED_UNDERLINE, Underline::Dotted),
        (Flags::DASHED_UNDERLINE, Underline::Dashed),
    ] {
        let cell = Cell {
            c: 'x',
            flags: flag,
            ..Cell::default()
        };
        let runs = runs_of_row(&Row::from_vec(vec![cell], 1));
        assert_eq!(runs[0].style.underline, expected, "{flag:?}");
    }
}

#[test]
fn every_palette_index_has_a_colour_and_the_first_sixteen_stay_slots() {
    // Totality: a drawer asking about index 137 must not meet a hole.
    for index in 0..=255u8 {
        match Ink::of_index(index) {
            Ink::Slot(slot) => {
                assert!(index < 16, "index {index} became slot {slot}");
                assert_eq!(slot, index);
            }
            Ink::Rgb { red, green, blue } => {
                assert!(index >= 16, "index {index} became an exact colour");
                for channel in [red, green, blue] {
                    let is_step = [0, 95, 135, 175, 215, 255].contains(&channel);
                    let is_grey = (8..=238).contains(&channel) && (channel - 8) % 10 == 0;
                    assert!(is_step || is_grey, "index {index} gave channel {channel}");
                }
            }
            other => panic!("index {index} became {other:?}"),
        }
    }
}

#[test]
fn neighbouring_cells_drawn_the_same_way_become_one_run() {
    // The reason runs exist: a screen of `cargo` output is a few dozen draw
    // calls, not four thousand.
    let runs = runs_of_row(&row("a line of plain output", 40));

    assert_eq!(runs.len(), 1, "{runs:?}");
    assert_eq!(runs[0].text, "a line of plain output");
}
