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
//! - `FormListsData` is written once if missing, right after the
//!   designer import, and never touched again — add your own
//!   fields there and read them as `self.data.<field>`.

// One glob, on purpose: it brings in the form's type, which
// the `impl` below is written on, and the event payload types
// (`KeyEvent`, `MouseEvent`) that a handler signature names
// with no path.
use crate::form_lists_designer::*;

mod view;

/// Your own data for this form: add the fields your handlers share, and
/// read them as `self.data.<field>`. CrawRAD never touches this struct.
#[derive(Default)]
pub struct FormListsData {}

impl FormLists {
    /// `form_lists.on_create`
    pub fn open(&mut self) {
        self.start();
    }

    /// `btn_add_account.on_click` and `edt_account.on_return`
    pub fn add_account(&mut self) {
        self.add_typed_account();
    }

    /// `btn_add_category.on_click` and `edt_category.on_return`
    pub fn add_category(&mut self) {
        self.add_typed_category();
    }

    /// `ds_accounts.on_new_record`
    pub fn fill_account(&mut self) {
        self.name_account();
    }

    /// `ds_categories.on_new_record`
    pub fn fill_category(&mut self) {
        self.name_category();
    }

    /// `btn_delete_account.on_click`
    pub fn delete_account(&mut self) {
        self.ds_accounts.delete();
    }

    /// `btn_delete_category.on_click`
    pub fn delete_category(&mut self) {
        self.ds_categories.delete();
    }

    /// `ds_accounts.on_error`
    pub fn account_refused(&mut self, message: &str) {
        self.give_up_account(message);
    }

    /// `ds_categories.on_error`
    pub fn category_refused(&mut self, message: &str) {
        self.give_up_category(message);
    }

    /// `btn_close.on_click`
    pub fn leave(&mut self) {
        self.close();
    }

    // New event handlers go here.
}
