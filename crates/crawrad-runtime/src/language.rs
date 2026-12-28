//! The language a generated app's screens are showing.
//!
//! A form puts its texts in a language with its generated `set_language`, and
//! that records the choice here: a screen opened afterwards starts in the
//! language the app is in, not in the one it started with.

use crawrad_note::note;
use std::sync::Mutex;

static CURRENT: Mutex<String> = Mutex::new(String::new());

#[note("language-current")]
pub fn current() -> Option<String> {
    let lang = CURRENT.lock().unwrap_or_else(|e| e.into_inner());
    (!lang.is_empty()).then(|| lang.clone())
}

#[note("language-set-current")]
pub fn set_current(lang: &str) {
    let mut current = CURRENT.lock().unwrap_or_else(|e| e.into_inner());
    lang.clone_into(&mut current);
}

#[note("language-rename")]
pub fn rename<'a>(texts: impl IntoIterator<Item = &'a mut String>, names: &[[&str; 3]]) {
    for text in texts {
        let shown = names.iter().find(|name| text == name[1]);
        let name = shown.or_else(|| names.iter().find(|name| text == name[0]));
        if let Some([_, _, now]) = name {
            (*now).clone_into(text);
        }
    }
}

#[cfg(test)]
#[path = "test/language/test.rs"]
mod tests;
