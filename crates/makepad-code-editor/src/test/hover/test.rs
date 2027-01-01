//! The pointer rests over a word, and the text is changed under it: by an agent, by the
//! file read again, by another view.

use super::{WordHover, still_there};
use crate::{
    decoration::DecorationSet,
    document::CodeDocument,
    selection::Affinity,
    session::CodeSession,
    text::{Position, Text},
};

fn session(text: &str) -> CodeSession {
    CodeSession::new(CodeDocument::new(Text::from(text), DecorationSet::new()))
}

fn over(line: usize, start: usize, end: usize) -> WordHover {
    WordHover {
        line,
        start,
        end,
        ctrl: false,
    }
}

/// The IDE stopped: the place was past the end of the line that came.
#[test]
fn a_place_the_text_does_not_have_any_more_is_the_end_of_the_line() {
    let mut session = session("let a_long_name = another_long_name;\nend\n");
    session.document().replace(Text::from("ação\n"));
    session.handle_changes();
    let layout = session.layout();
    let place = |line_index, byte_index, affinity| {
        let at = Position {
            line_index,
            byte_index,
        };
        layout.logical_to_normalized_position(at, affinity)
    };
    for affinity in [Affinity::Before, Affinity::After] {
        assert_eq!(place(0, 18, affinity), (4.0, 0.0));
        // Inside the second character, that has two bytes: where it starts
        assert_eq!(place(0, 2, affinity), (1.0, 0.0));
        // And a line that is not there is the last one
        assert_eq!(place(9, 18, affinity).0, 0.0);
    }
    // A row below the only one there is
    assert_eq!(layout.line(0).grid_to_logical_position(3, 0).0, 6);
}

#[test]
fn a_word_that_was_changed_is_not_there_any_more() {
    let mut session = session("let total = 1;\nlet other = 2;");
    let total = over(0, 4, 9);
    assert!(still_there(&session, &total));
    for text in [
        "let total_of_all = 1;",
        "let to;",
        "",
        "let çãoção = 1;",
        "çççç = 1;",
    ] {
        session.document().replace(Text::from(text));
        session.handle_changes();
        assert!(!still_there(&session, &total), "{text}");
        assert!(!still_there(&session, &over(1, 4, 9)), "{text}");
    }
    session.document().replace(Text::from("let total = 5 + 5;"));
    session.handle_changes();
    assert!(still_there(&session, &total));
}
