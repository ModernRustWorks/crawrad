//! Two editors on one document, and the bar between them.

use super::left_share;
use crate::{decoration::DecorationSet, document::CodeDocument, session::CodeSession, text::Text};

fn text_of(session: &CodeSession) -> String {
    session.document().as_text().as_lines().join("\n")
}

#[test]
fn what_one_types_the_other_shows_and_undoes() {
    let doc = CodeDocument::new(Text::from("one\ntwo\nthree"), DecorationSet::new());
    let mut left = CodeSession::new(doc.clone());
    let mut right = CodeSession::new(doc.clone());
    assert!(left.document().is(right.document()));
    let same_text = CodeDocument::new(Text::from("one\ntwo\nthree"), DecorationSet::new());
    assert!(!same_text.is(&doc));

    right.set_cursor_at_file_end();
    left.insert(Text::from("zero\n"));
    left.handle_changes();
    right.handle_changes();
    assert_eq!(text_of(&right), "zero\none\ntwo\nthree");
    // The other caret stays on the line it was on, now one further down.
    assert_eq!(right.selections()[0].cursor.position.line_index, 3);

    assert!(right.undo());
    left.handle_changes();
    right.handle_changes();
    assert_eq!(text_of(&left), "one\ntwo\nthree");
}

#[test]
fn the_bar_leaves_room_for_both() {
    assert_eq!(left_share(500.0, 1000.0), 500);
    assert_eq!(left_share(-20.0, 1000.0), 150);
    assert_eq!(left_share(5000.0, 1000.0), 850);
    assert_eq!(left_share(10.0, 0.0), 500);
}
