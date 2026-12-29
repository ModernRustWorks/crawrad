//! **This file is yours.** CrawRAD does not regenerate it, and it
//! never removes code you wrote.
//!
//! It does write to the file, though — better you know than be
//! surprised:
//!
//! - wiring a new event in the Object Inspector inserts the
//!   handler at the marker below, leaving the rest alone;
//! - generating takes empty event handlers back out, and
//!   saving generates — so saving takes them out too. It does
//!   not matter whether the event is still wired: the wiring
//!   is dropped in the same step, so the form still compiles.
//!   This only ever reaches a handler that is still the empty
//!   one CrawRAD wrote, under the very name CrawRAD gave it.
//!   Type one character into the body, even a comment; rename
//!   the function; or write a line of your own right above it,
//!   such as a doc comment or an attribute — any of these and
//!   it is yours: it stays for good.
//!   Methods you wrote yourself are never looked at, whatever
//!   you name them and whatever you write above them;
//! - renaming the form moves this file along with it and
//!   replaces the form's type name throughout — in your code
//!   AND in your comments — because otherwise it would not
//!   compile;
//! - `FormProjectsData` is written once if missing, right after the
//!   designer import, and never touched again — add your own
//!   fields there and read them as `self.data.<field>`.

// One glob, on purpose: it brings in the form's type, which
// the `impl` below is written on, and the event payload types
// (`KeyEvent`, `MouseEvent`) that a handler signature names
// with no path.
use crate::form_projects_designer::*;

mod view;

/// Your own data for this form: add the fields your handlers share, and
/// read them as `self.data.<field>`. CrawRAD never touches this struct.
#[derive(Default)]
pub struct FormProjectsData {}

impl FormProjects {
    /// `form_projects.on_create`
    pub fn open(&mut self) {
        self.start();
    }

    /// `ds_projects.on_new_record`
    pub fn fill_new(&mut self) {
        self.start_project();
    }

    /// `ds_projects.on_data_change`
    pub fn show_project(&mut self) {
        self.show_colour();
    }

    /// `ds_projects.on_after_post`
    pub fn project_saved(&mut self) {
        self.lbl_error.text.clear();
    }

    /// `ds_projects.on_error`
    pub fn show_error(&mut self, message: &str) {
        self.tell(message);
    }

    /// `btn_color.on_click`
    pub fn choose_colour(&mut self) {
        self.ask_colour();
    }

    /// `dlg_color.on_close`
    pub fn colour_chosen(&mut self) {
        self.keep_colour();
    }

    /// `btn_delete.on_click`
    pub fn ask_delete(&mut self) {
        self.ask();
    }

    /// `dlg_delete.on_close`
    pub fn delete(&mut self) {
        self.answered();
    }

    /// `btn_close.on_click`
    pub fn leave(&mut self) {
        self.close();
    }

    // New event handlers go here.
}
