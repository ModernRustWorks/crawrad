//! What the main screen shows and what its gestures do.

use crawrad_runtime::clock::today;

use super::budget::{Month, amount_typed, cents, money};
use super::store;
use crate::form_lists_designer::FormLists;
use crate::form_main_designer::{
    Canvas, Color, ComboBox, FormMain, ModalResult, Strings, TextAlign,
};

const TEXT: Color = rgb(0x1F, 0x27, 0x33);
const DIM: Color = rgb(0x66, 0x70, 0x85);
const TRACK: Color = rgb(0xED, 0xF0, 0xF5);
const BAR: Color = rgb(0xD9, 0x5D, 0x39);

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 255 }
}

impl FormMain {
    /// Opens the budget on the month of today.
    pub(super) fn start(&mut self) {
        let url = store::url();
        if let Err(why) = store::prepare(&url) {
            self.lbl_error.text = format!("The budget cannot be opened: {why}");
        }
        self.conn1.url = url;
        self.ds_entries.set_param("search", "");
        self.go_to(Month::of(&today()).unwrap_or_default());
    }

    pub(super) fn go_to(&mut self, month: Month) {
        self.data.month = month;
        self.lbl_month.text = month.title();
        let (start, end) = (month.first_day(), month.plus(1).first_day());
        for dataset in [
            &mut self.ds_entries.dataset,
            &mut self.ds_totals.dataset,
            &mut self.ds_spent.dataset,
        ] {
            dataset.set_param("start", start.as_str());
            dataset.set_param("end", end.as_str());
        }
    }

    /// Reads the sums again: the entries changed.
    pub(super) fn read_sums(&mut self) {
        self.ds_totals.refresh();
        self.ds_spent.refresh();
    }

    pub(super) fn show_sums(&mut self) {
        let rows = self.ds_totals.rows();
        let of = |kind: &str| {
            let row = rows.iter().find(|row| row["kind"] == kind);
            row.map_or(0, |row| cents(&row["total"]))
        };
        let (came, went) = (of("Income"), of("Expense"));
        self.lbl_in_value.text = money(came);
        self.lbl_out_value.text = money(went);
        self.lbl_left_value.text = money(came - went);
    }

    /// One bar for each category, the longest for the one that took most.
    pub(super) fn paint_bars(&self, canvas: &mut Canvas) {
        let rows = self.ds_spent.rows();
        canvas.set_font_size(10.0);
        let most = rows.iter().map(|row| cents(&row["total"])).max();
        let Some(most) = most.filter(|most| *most > 0) else {
            canvas.set_fill_style(DIM);
            canvas.fill_text("Nothing went out this month.", 0.0, 4.0);
            return;
        };
        let (names, values) = (130.0, 100.0);
        let room = canvas.width() - names - values;
        for (at, row) in rows.iter().enumerate() {
            let (y, spent) = (at as f32 * 23.0, cents(&row["total"]));
            let name = match row["category"].as_str() {
                "" => "No category",
                name => name,
            };
            canvas.set_text_align(TextAlign::Left);
            canvas.set_fill_style(TEXT);
            canvas.fill_text_within(name, 0.0, y, names - 10.0);
            canvas.set_fill_style(TRACK);
            canvas.fill_round_rect(names, y + 2.0, room, 12.0, 6.0);
            canvas.set_fill_style(BAR);
            let long = (room * spent as f32 / most as f32).max(12.0);
            canvas.fill_round_rect(names, y + 2.0, long, 12.0, 6.0);
            canvas.set_text_align(TextAlign::Right);
            canvas.set_fill_style(TEXT);
            canvas.fill_text(&money(spent), canvas.width(), y);
        }
    }

    /// What a new entry starts with.
    pub(super) fn start_entry(&mut self) {
        let day = self.data.month.day_for_new(&today());
        let started = [
            self.ds_entries.day.set_text(&day),
            self.ds_entries.kind.set_text("Expense"),
        ];
        self.lbl_error.text = started.into_iter().find_map(Result::err).unwrap_or_default();
    }

    /// Shows the month of the entry just saved, which may be another one.
    pub(super) fn follow_saved(&mut self) {
        self.lbl_error.text.clear();
        if let Some(month) = Month::of(&self.ds_entries.day.text())
            && month != self.data.month
        {
            self.go_to(month);
        }
        self.read_sums();
    }

    /// Says beside the amount why it is refused, while it is typed.
    pub(super) fn show_refusal(&mut self) {
        self.lbl_error.text = match self.ds_entries.amount.error() {
            Some(_) => "The amount is a number, such as 12.50".to_string(),
            None => String::new(),
        };
    }

    /// A refusal of the database, in the words of the person.
    pub(super) fn tell(&mut self, message: &str) {
        let missing = [
            (self.ds_entries.description.text(), "a description"),
            (self.ds_entries.amount.text(), "an amount"),
        ];
        let missing = missing.iter().find(|(text, _)| text.trim().is_empty());
        self.lbl_error.text = match missing {
            Some((_, what)) => format!("The entry needs {what}."),
            None if message.contains("amount > 0") => {
                "The amount has to be more than zero.".to_string()
            }
            None => message.to_string(),
        };
    }

    /// The amount in its box: always with the cents, and empty while there is none.
    pub(super) fn cents_shown(text: &mut String) {
        if !text.is_empty() {
            *text = money(cents(text));
        }
    }

    pub(super) fn point_typed(text: &mut String) {
        *text = amount_typed(text);
    }

    pub(super) fn ask(&mut self) {
        if self.ds_entries.rows().is_empty() {
            return;
        }
        let what = self.ds_entries.description.text();
        self.dlg_delete.text = format!("Delete \"{what}\"?");
        self.dlg_delete.execute();
    }

    pub(super) fn answered(&mut self) {
        if self.dlg_delete.modal_result == ModalResult::Yes {
            self.ds_entries.delete();
        }
    }

    pub(super) fn show_lists(&mut self) {
        FormLists::default().push();
    }

    pub(super) fn offer_accounts(&mut self) {
        offer(&mut self.cbo_account, &self.ds_accounts.rows());
    }

    pub(super) fn offer_categories(&mut self) {
        offer(&mut self.cbo_category, &self.ds_categories.rows());
    }
}

/// Puts the names of `rows` in the list of `combo`.
fn offer(combo: &mut ComboBox, rows: &[crawrad_binding::DataRecord]) {
    let mut items = Strings::new();
    for row in rows {
        items.push(row["name"].as_str());
    }
    combo.items = items;
}
