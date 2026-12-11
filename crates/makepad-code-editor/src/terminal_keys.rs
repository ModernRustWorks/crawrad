//! **What a key sends to the shell** (#200).
//!
//! A terminal is typed INTO. The panel had a separate box, and Enter sent
//! the line: no arrow to walk the history, no Tab to complete, no Ctrl+C
//! at the prompt, nothing a full-screen program could read. A real
//! terminal sends each key as the bytes a VT terminal sends, and the shell
//! does the rest.
//!
//! Text is NOT here. A printable character arrives as typed text, already
//! composed by the keyboard layout (an `ç`, a dead key, an IME), and is
//! sent as it is. This table answers only the keys that are not text --
//! and a character only when Ctrl turns it into a control byte.

/// **A key that is not text.** `Char` is a letter or symbol held with Ctrl.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Enter,
    Backspace,
    Tab,
    Escape,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Insert,
    Delete,
    Char(char),
}

/// **The modifiers held**, as far as a terminal can tell them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Held {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

/// The bytes `key` sends to the shell, or `None` when it sends nothing here.
///
/// A plain `Char` is `None` on purpose: it comes again as typed text, and
/// answering it here too would type it twice. Alt puts ESC in front, as
/// xterm does with `metaSendsEscape`.
///
/// # Examples
///
/// ```
/// use makepad_code_editor::terminal_keys::{bytes_of, Held, Key};
/// let ctrl = Held { ctrl: true, ..Held::default() };
/// assert_eq!(bytes_of(Key::Char('c'), ctrl).as_deref(), Some("\u{3}"));
/// assert_eq!(bytes_of(Key::Char('c'), Held::default()), None);
/// ```
pub fn bytes_of(key: Key, held: Held) -> Option<String> {
    let plain = match key {
        Key::Enter => "\r",
        Key::Backspace if held.ctrl => "\u{17}",
        Key::Backspace => "\u{7f}",
        Key::Tab if held.shift => "\u{1b}[Z",
        Key::Tab => "\t",
        Key::Escape => "\u{1b}",
        Key::Up => "\u{1b}[A",
        Key::Down => "\u{1b}[B",
        Key::Right => "\u{1b}[C",
        Key::Left => "\u{1b}[D",
        Key::Home => "\u{1b}[H",
        Key::End => "\u{1b}[F",
        Key::PageUp => "\u{1b}[5~",
        Key::PageDown => "\u{1b}[6~",
        Key::Insert => "\u{1b}[2~",
        Key::Delete => "\u{1b}[3~",
        Key::Char(c) if held.ctrl => return control_of(c).map(|b| with_alt(b, held)),
        Key::Char(_) => return None,
    };
    Some(with_alt(plain.to_string(), held))
}

/// Puts ESC in front of the bytes when Alt is held.
fn with_alt(bytes: String, held: Held) -> String {
    match held.alt {
        true => format!("\u{1b}{bytes}"),
        false => bytes,
    }
}

/// The control byte Ctrl makes of `c`.
fn control_of(c: char) -> Option<String> {
    let byte = match c.to_ascii_lowercase() {
        l @ 'a'..='z' => l as u8 - b'a' + 1,
        '@' | ' ' | '2' => 0,
        '[' | '3' => 27,
        '\\' | '4' => 28,
        ']' | '5' => 29,
        '^' | '6' => 30,
        '_' | '-' | '7' => 31,
        _ => return None,
    };
    Some(char::from(byte).to_string())
}
