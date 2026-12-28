//! # The colour window a program opens
//!
//! Makepad draws it over the form, so it does not stop the code that asked:
//! `execute` opens it and the answer comes later, as with a `MessageDialog`.
//! No system of the three has a colour window the others also have.

use crawrad_component::pieces::ModalResult;
use crawrad_ir::Color;
use crawrad_ir::color_dialog::ColorDialog;
use std::sync::{Arc, Mutex};

/// Answers the next colour window with no person at it: `#RRGGBB` is OK with
/// that colour, and empty is Cancel. As `CRAWRAD_FILE_DIALOG_ANSWER` is for the
/// file windows: a test or an agent sets it before it starts the program.
pub const CRAWRAD_COLOR_DIALOG_ANSWER: &str = "CRAWRAD_COLOR_DIALOG_ANSWER";

/// What the window answered, and the colour it left.
pub type ColorAnswer = (ModalResult, [u8; 4]);

/// Where the answer of one component arrives. A colour comes and goes as its
/// four bytes, red, green, blue and alpha: a program has a colour type of its
/// own, which turns into them and back.
#[derive(Clone, Debug, Default)]
pub struct PendingColor(Arc<Mutex<Option<ColorAnswer>>>);

impl PendingColor {
    /// Opens the window on `current`. One that was already open is cancelled.
    /// With [`CRAWRAD_COLOR_DIALOG_ANSWER`] set it is answered here, unseen.
    pub fn open(&self, title: &str, current: [u8; 4]) {
        let [r, g, b, a] = current;
        let current = Color { r, g, b, a };
        close(ModalResult::Cancel);
        let title = if title.is_empty() { "Color" } else { title };
        let mut window = WINDOW.lock().unwrap_or_else(|e| e.into_inner());
        let recent = window.recent.clone();
        window.open = Some((ColorDialog::new(title, current, recent), self.clone()));
        drop(window);
        if let Ok(answer) = std::env::var(CRAWRAD_COLOR_DIALOG_ANSWER) {
            close_with(&answer);
        }
    }

    /// What was answered, once: `Ok` with the chosen colour, or `Cancel` with
    /// the one the window opened on.
    pub fn take(&self) -> Option<ColorAnswer> {
        self.0.lock().ok().and_then(|mut slot| slot.take())
    }
}

/// The window of the program: what is open, and the colours chosen before.
struct Window {
    open: Option<(ColorDialog, PendingColor)>,
    recent: Vec<Color>,
}

static WINDOW: Mutex<Window> = Mutex::new(Window {
    open: None,
    recent: Vec::new(),
});

/// Runs `with` on the open window's colours; `None` when none is open.
pub fn with_open<T>(with: impl FnOnce(&mut ColorDialog) -> T) -> Option<T> {
    let mut window = WINDOW.lock().unwrap_or_else(|e| e.into_inner());
    window.open.as_mut().map(|(model, _)| with(model))
}

/// Closes the window with `result`; `false` when none was open.
pub fn close(result: ModalResult) -> bool {
    let mut window = WINDOW.lock().unwrap_or_else(|e| e.into_inner());
    let Some((model, asked)) = window.open.take() else {
        return false;
    };
    let answer = if result == ModalResult::Ok {
        let (chosen, recent) = model.accept();
        window.recent = recent;
        chosen
    } else {
        model.current
    };
    *asked.0.lock().unwrap_or_else(|e| e.into_inner()) =
        Some((result, [answer.r, answer.g, answer.b, answer.a]));
    true
}

/// Closes the open window with `answer`, written as [`CRAWRAD_COLOR_DIALOG_ANSWER`]
/// says. What is not a colour cancels.
pub fn close_with(answer: &str) -> bool {
    let chosen = with_open(|model| model.set_hex(answer).is_ok());
    let result = match chosen {
        Some(true) => ModalResult::Ok,
        _ => ModalResult::Cancel,
    };
    close(result)
}

#[cfg(test)]
#[path = "test/color_dialog/test.rs"]
mod tests;
