//! What the screen of accounts and categories shows and does.

use crate::form_lists_designer::FormLists;
use crate::form_main::store;

impl FormLists {
    pub(super) fn start(&mut self) {
        self.conn1.url = store::url();
    }

    /// Adds the account typed: `name_account` gives it its name.
    pub(super) fn add_typed_account(&mut self) {
        self.lbl_error.text.clear();
        self.ds_accounts.insert();
        self.ds_accounts.post();
    }

    /// Adds the category typed: `name_category` gives it its name.
    pub(super) fn add_typed_category(&mut self) {
        self.lbl_error.text.clear();
        self.ds_categories.insert();
        self.ds_categories.post();
    }

    pub(super) fn name_account(&mut self) {
        let named = self.ds_accounts.accounts_name.set_text(self.edt_account.text.trim());
        self.lbl_error.text = named.err().unwrap_or_default();
        self.edt_account.text.clear();
    }

    pub(super) fn name_category(&mut self) {
        let named = self
            .ds_categories
            .categories_name
            .set_text(self.edt_category.text.trim());
        self.lbl_error.text = named.err().unwrap_or_default();
        self.edt_category.text.clear();
    }

    /// The record refused is given up, so the list goes on.
    pub(super) fn give_up_account(&mut self, message: &str) {
        self.tell(message);
        self.ds_accounts.cancel();
    }

    pub(super) fn give_up_category(&mut self, message: &str) {
        self.tell(message);
        self.ds_categories.cancel();
    }

    fn tell(&mut self, message: &str) {
        self.lbl_error.text = if message.contains("UNIQUE") {
            "This name is there already.".to_string()
        } else if message.contains("trim(name)") || message.contains("NOT NULL") {
            "Type a name first.".to_string()
        } else {
            message.to_string()
        };
    }
}
