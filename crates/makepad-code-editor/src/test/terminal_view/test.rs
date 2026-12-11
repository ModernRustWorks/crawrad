//! Which keys the terminal keeps.
use crate::terminal_view::leaves_the_terminal;
use makepad_widgets::{KeyCode, KeyModifiers};

/// **An arrow in the terminal is the terminal's.** It also moved the
/// selected control on the form (owner, 11/12/2026): the IDE acted on a
/// key the shell had taken. Plain keys and Ctrl+letter stay; F-keys and
/// Ctrl+Shift chords are the IDE's, and the view does not send them.
#[test]
fn the_terminal_keeps_its_keys_and_lets_the_ide_chords_through() {
    let none = KeyModifiers::default();
    let ctrl = KeyModifiers {
        control: true,
        ..KeyModifiers::default()
    };
    let ctrl_shift = KeyModifiers {
        control: true,
        shift: true,
        ..KeyModifiers::default()
    };
    for kept in [
        KeyCode::ArrowDown,
        KeyCode::ArrowUp,
        KeyCode::Delete,
        KeyCode::Tab,
        KeyCode::KeyA,
    ] {
        assert!(
            !leaves_the_terminal(kept, none),
            "{kept:?} left the terminal"
        );
    }
    assert!(
        !leaves_the_terminal(KeyCode::KeyC, ctrl),
        "Ctrl+C is the shell's interrupt"
    );
    assert!(
        leaves_the_terminal(KeyCode::F5, none),
        "F5 runs, from anywhere"
    );
    assert!(
        leaves_the_terminal(KeyCode::Quote, ctrl_shift),
        "Ctrl+Shift+' opens a terminal"
    );
}
