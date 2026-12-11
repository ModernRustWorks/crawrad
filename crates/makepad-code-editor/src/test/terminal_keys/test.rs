//! What each key sends to the shell.
use crate::terminal_keys::*;

fn plain(key: Key) -> Option<String> {
    bytes_of(key, Held::default())
}

fn ctrl(c: char) -> Option<String> {
    let held = Held {
        ctrl: true,
        ..Held::default()
    };
    bytes_of(Key::Char(c), held)
}

/// **The keys a shell needs at its prompt send what a VT terminal sends.**
/// The arrows walk the history, Tab completes, Backspace erases: none of
/// that reached the shell through the old box.
#[test]
fn the_prompt_keys_send_what_a_terminal_sends() {
    assert_eq!(plain(Key::Enter).as_deref(), Some("\r"));
    assert_eq!(plain(Key::Backspace).as_deref(), Some("\u{7f}"));
    assert_eq!(plain(Key::Tab).as_deref(), Some("\t"));
    assert_eq!(plain(Key::Up).as_deref(), Some("\u{1b}[A"));
    assert_eq!(plain(Key::Down).as_deref(), Some("\u{1b}[B"));
    assert_eq!(plain(Key::Right).as_deref(), Some("\u{1b}[C"));
    assert_eq!(plain(Key::Left).as_deref(), Some("\u{1b}[D"));
    assert_eq!(plain(Key::Delete).as_deref(), Some("\u{1b}[3~"));
    let back = Held {
        shift: true,
        ..Held::default()
    };
    assert_eq!(bytes_of(Key::Tab, back).as_deref(), Some("\u{1b}[Z"));
}

/// **Ctrl+C at the prompt is ETX**, the byte the pty turns into the signal;
/// Ctrl+D ends input, Ctrl+L clears, Ctrl+[ is ESC.
#[test]
fn ctrl_makes_the_control_bytes() {
    assert_eq!(ctrl('c').as_deref(), Some("\u{3}"));
    assert_eq!(ctrl('C').as_deref(), Some("\u{3}"));
    assert_eq!(ctrl('d').as_deref(), Some("\u{4}"));
    assert_eq!(ctrl('l').as_deref(), Some("\u{c}"));
    assert_eq!(ctrl('[').as_deref(), Some("\u{1b}"));
    assert_eq!(ctrl(' ').as_deref(), Some("\u{0}"));
    assert_eq!(ctrl('é'), None, "no control byte for it: nothing to send");
}

/// **A letter is NOT sent from here**: it arrives again as typed text, and
/// sending it twice typed `ll` for `l`.
#[test]
fn a_plain_letter_is_left_to_the_typed_text() {
    assert_eq!(plain(Key::Char('l')), None);
    let shifted = Held {
        shift: true,
        ..Held::default()
    };
    assert_eq!(bytes_of(Key::Char('L'), shifted), None);
}

/// **Alt puts ESC in front**, the way readline reads Alt+B, Alt+F.
#[test]
fn alt_prefixes_escape() {
    let alt = Held {
        alt: true,
        ..Held::default()
    };
    assert_eq!(bytes_of(Key::Left, alt).as_deref(), Some("\u{1b}\u{1b}[D"));
    let both = Held {
        alt: true,
        ctrl: true,
        ..Held::default()
    };
    assert_eq!(
        bytes_of(Key::Char('b'), both).as_deref(),
        Some("\u{1b}\u{2}")
    );
}
