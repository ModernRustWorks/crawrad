//! Which keys the terminal keeps.
use crate::terminal_view::{Press, block_parts, leaves_the_terminal};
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

/// **Block elements are drawn, not asked of the font.** Claude Code's logo
/// is quadrants (`▐▛███▜▌`); the terminal font has the full and half blocks
/// but not the quadrants, and the logo came out with holes (11/12/2026).
#[test]
fn block_elements_fill_the_right_part_of_the_cell() {
    let area = |c| {
        block_parts(c)
            .unwrap()
            .iter()
            .map(|p| p.2 * p.3)
            .sum::<f64>()
    };
    assert_eq!(area('█'), 1.0);
    assert_eq!(area('▀'), 0.5);
    assert_eq!(area('▌'), 0.5);
    assert_eq!(area('▘'), 0.25, "one quadrant");
    assert_eq!(area('▛'), 0.75, "three quadrants: the logo's corner");
    assert_eq!(block_parts('▜').unwrap().len(), 3);
    // ▛ leaves the LOWER RIGHT empty
    assert!(
        !block_parts('▛')
            .unwrap()
            .iter()
            .any(|p| p.0 == 0.5 && p.1 == 0.5)
    );
    assert_eq!(area('▁'), 1.0 / 8.0, "lower eighth");
    assert_eq!(area('▏'), 1.0 / 8.0, "left eighth");
    assert_eq!(block_parts('a'), None, "the font draws everything else");
    assert_eq!(block_parts('─'), None, "box drawing stays the font's");
}

/// **A press is read in cells**: the point under the mouse, from the
/// grid's top-left, is (row, column); above or left of the grid, nothing.
#[test]
fn a_point_is_read_as_its_cell() {
    use crate::terminal_view::cell_of;
    use makepad_widgets::dvec2;
    let cell = dvec2(8.0, 16.0);
    assert_eq!(cell_of(dvec2(0.0, 0.0), cell), Some((0, 0)));
    assert_eq!(cell_of(dvec2(17.0, 33.0), cell), Some((2, 2)));
    assert_eq!(cell_of(dvec2(-1.0, 5.0), cell), None);
    assert_eq!(
        cell_of(dvec2(5.0, 5.0), dvec2(0.0, 0.0)),
        None,
        "before the font is measured"
    );
}

/// **A click that trembles is a click**: moving inside the cell of the press selects
/// nothing. Leaving it is a drag, and stays one when the pointer comes back.
#[test]
fn a_press_that_stays_in_its_cell_is_a_plain_click() {
    let mut press = Press {
        clicks: 1,
        cell: (3, 7),
        dragged: false,
    };
    assert!(!press.moved_to((3, 7)));
    assert!(press.is_plain_click());

    assert!(press.moved_to((3, 8)));
    assert!(
        press.moved_to((3, 7)),
        "back in the first cell, still a drag"
    );
    assert!(!press.is_plain_click());

    let word = Press {
        clicks: 2,
        ..Press::default()
    };
    assert!(!word.is_plain_click(), "a double click selects a word");
}
