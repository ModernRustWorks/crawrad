//! # The clipboard, for the code of the program
//!
//! Text to the clipboard of the system and back, one call each, on Windows,
//! macOS and Linux:
//!
//! ```no_run
//! crawrad_runtime::clipboard::copy_text("12.50");
//! if let Some(text) = crawrad_runtime::clipboard::read_text() {
//!     println!("{text}");
//! }
//! ```
//!
//! In a browser and on a phone the system does not let a program ask, and both
//! calls say so by their answer.

/// Copies `text`, in place of whatever the clipboard held.
///
/// `false` when it could not: no desktop to copy to, or another program is
/// holding the clipboard.
pub fn copy_text(text: &str) -> bool {
    system::with(|clipboard| clipboard.set_text(text).ok()).is_some()
}

/// The text on the clipboard. `None` when it holds none: it is empty, or what
/// was copied is a picture or files.
pub fn read_text() -> Option<String> {
    system::with(|clipboard| clipboard.get_text().ok()).filter(|text| !text.is_empty())
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod system {
    use std::sync::Mutex;

    /// Kept for as long as the program runs: on Linux the text belongs to the
    /// program that copied it, and letting go of the clipboard loses it.
    static CLIPBOARD: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);

    pub fn with<T>(ask: impl FnOnce(&mut arboard::Clipboard) -> Option<T>) -> Option<T> {
        let mut kept = CLIPBOARD.lock().ok()?;
        if kept.is_none() {
            *kept = arboard::Clipboard::new().ok();
        }
        ask(kept.as_mut()?)
    }
}

#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
mod system {
    /// There is no clipboard to ask, so nobody ever holds one of these.
    pub enum Nowhere {}

    impl Nowhere {
        pub fn set_text(&mut self, _text: &str) -> Result<(), ()> {
            match *self {}
        }

        pub fn get_text(&mut self) -> Result<String, ()> {
            match *self {}
        }
    }

    pub fn with<T>(_ask: impl FnOnce(&mut Nowhere) -> Option<T>) -> Option<T> {
        None
    }
}

#[cfg(test)]
#[path = "test/clipboard/test.rs"]
mod tests;
