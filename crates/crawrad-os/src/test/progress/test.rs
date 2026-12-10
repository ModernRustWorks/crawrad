//! Unit tests for the progress note a slow step leaves for the splash.

use super::*;

#[test]
fn what_was_said_is_what_is_read_and_taking_it_down_empties_it() {
    // One global, so this test owns the order within itself.
    done();
    assert_eq!(said(), None, "nothing said, nothing read");

    say("notes_panel.rs", 1203, 1949);
    assert_eq!(said(), Some(("notes_panel.rs".to_string(), 1203, 1949)));

    // Saying again REPLACES: a splash shows what is happening now, never a
    // queue of what happened.
    say("about.rs", 1204, 1949);
    assert_eq!(said(), Some(("about.rs".to_string(), 1204, 1949)));

    done();
    assert_eq!(said(), None, "the step finished and the note came down");
}
