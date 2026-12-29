//! Where the margin draws what belongs to a line.

use super::*;
use crate::{decoration::DecorationSet, document::CodeDocument, text::Text};

/// The rows where the marks of each line of three are drawn, with a lens above
/// `lens`, the first line on the screen being `first`.
fn rows(lens: usize, first: usize) -> Vec<(usize, f64)> {
    let doc = CodeDocument::new(Text::from("one\ntwo\nthree"), DecorationSet::new());
    let session = CodeSession::new(doc);
    session.set_lenses(&[(lens, "Run | Debug".to_string())]);
    let layout = session.layout();
    visible_lines(&layout, first, 3)
        .map(|(line, _, y)| (line, y))
        .collect()
}

/// **A lens above the first line on the screen pushes every line one row down,
/// not two.** Counted twice, the breakpoint of line 5 showed its dot on line 6,
/// and so did the arrow of the debugger.
#[test]
fn a_lens_above_the_first_line_is_counted_once() {
    assert_eq!(rows(0, 0), [(0, 1.0), (1, 2.0), (2, 3.0)]);
    assert_eq!(rows(1, 1), [(1, 2.0), (2, 3.0)]);
}

/// A lens further down, or one that has scrolled away, moves what is below it.
#[test]
fn a_lens_elsewhere_moves_only_what_is_below_it() {
    assert_eq!(rows(2, 0), [(0, 0.0), (1, 1.0), (2, 3.0)]);
    assert_eq!(rows(0, 1), [(1, 2.0), (2, 3.0)]);
}

/// **The mark of a wrapped line stands beside its number**, in the first of
/// its rows: centred on all of them, the red dot of line 43 showed four rows
/// below the number 43 (#570).
#[test]
fn a_wrapped_line_has_its_mark_in_its_first_row() {
    let text = Text::from("a line of words that does not fit\nshort");
    let mut session = CodeSession::new(CodeDocument::new(text, DecorationSet::new()));
    session.handle_changes();
    session.set_wrap_column(Some(12));
    let layout = session.layout();
    let (_, line, _) = visible_lines(&layout, 0, 2).next().expect("the first line");
    assert!(line.height() >= 3.0, "it wraps: {} rows", line.height());
    assert!((number_row(line.scale(), 18.0) - 18.0).abs() < f64::EPSILON);
}
