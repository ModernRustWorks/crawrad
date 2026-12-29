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
//! - `FormMainData` is written once if missing, right after the
//!   designer import, and never touched again — add your own
//!   fields there and read them as `self.data.<field>`.

// One glob, on purpose: it brings in the form's type, which
// the `impl` below is written on, and the event payload types
// (`KeyEvent`, `MouseEvent`) that a handler signature names
// with no path.
use crate::form_main_designer::*;

pub mod budget;
pub mod store;
mod view;

/// Your own data for this form: add the fields your handlers share, and
/// read them as `self.data.<field>`. CrawRAD never touches this struct.
#[derive(Default)]
pub struct FormMainData {
    month: budget::Month,
}

impl FormMain {
    /// `form_main.on_create`
    pub fn open(&mut self) {
        self.start();
    }

    /// `btn_before.on_click`
    pub fn month_before(&mut self) {
        self.go_to(self.data.month.plus(-1));
    }

    /// `btn_after.on_click`
    pub fn month_after(&mut self) {
        self.go_to(self.data.month.plus(1));
    }

    /// `btn_lists.on_click`
    pub fn open_lists(&mut self) {
        self.show_lists();
    }

    /// `edt_search.on_change`
    pub fn search(&mut self) {
        self.ds_entries.set_param("search", self.edt_search.text.trim());
    }

    /// `pbx_spent.on_paint`
    pub fn paint_spent(&mut self, canvas: &mut Canvas) {
        self.paint_bars(canvas);
    }

    /// `ds_entries.on_new_record`
    pub fn fill_new(&mut self) {
        self.start_entry();
    }

    /// `ds_entries.on_after_post`
    pub fn read_month(&mut self) {
        self.follow_saved();
    }

    /// `ds_entries.on_after_delete`
    pub fn read_month_again(&mut self) {
        self.read_sums();
    }

    /// `ds_entries.on_data_change`
    pub fn show_entry(&mut self) {
        self.show_refusal();
    }

    /// `ds_entries.on_error`
    pub fn show_error(&mut self, message: &str) {
        self.tell(message);
    }

    /// `amount.on_field_set_text`
    pub fn read_amount(&mut self, text: &mut String) {
        Self::point_typed(text);
    }

    /// `btn_delete.on_click`
    pub fn ask_delete(&mut self) {
        self.ask();
    }

    /// `dlg_delete.on_close`
    pub fn delete(&mut self) {
        self.answered();
    }

    /// `ds_totals.on_data_change`
    pub fn show_totals(&mut self) {
        self.show_sums();
    }

    /// `ds_accounts.on_data_change`
    pub fn fill_accounts(&mut self) {
        self.offer_accounts();
    }

    /// `ds_categories.on_data_change`
    pub fn fill_categories(&mut self) {
        self.offer_categories();
    }

    /// `form_main.on_activate`, `cbo_account.on_enter` and `cbo_category.on_enter`
    pub fn read_lists(&mut self) {
        self.ds_accounts.refresh();
        self.ds_categories.refresh();
    }

    /// `amount.on_field_get_text`
    pub fn write_amount(&mut self, _value: &crawrad_binding::FieldValue, text: &mut String) {
        Self::cents_shown(text);
    }

    // New event handlers go here.
}
