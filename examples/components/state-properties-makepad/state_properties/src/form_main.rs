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
//!   compile.

// One glob, on purpose: it brings in the form's type, which
// the `impl` below is written on, and the event payload types
// (`KeyEvent`, `MouseEvent`) that a handler signature names
// with no path.
use crate::form_main_designer::*;

/// Your own data for this form: add the fields your handlers share, and
/// read them as `self.data.<field>`. CrawRAD never touches this struct.
#[derive(Default)]
pub struct FormMainData {}

impl FormMain {
    /// `btn_enabled.on_click`
    ///
    /// Flips `enabled` on every component that has it, except the three
    /// command buttons themselves — disabling those would leave no way back.
    ///
    /// `timer1` is here but not in `toggle_visible`: a Timer is not visual,
    /// so it carries `enabled` and nothing else.
    ///
    /// A component that keeps reacting to the mouse after this ran is a
    /// defect, and the point of this example is to name it on sight.
    pub fn toggle_enabled(&mut self) {
        let on = !self.badge1.enabled;
        // 44 components carry `enabled`.
        self.badge1.enabled = on;
        self.bevel1.enabled = on;
        self.bit_btn1.enabled = on;
        self.breadcrumb1.enabled = on;
        self.button4.enabled = on;
        self.card1.enabled = on;
        self.category_panel1.enabled = on;
        self.check_box1.enabled = on;
        self.check_list_box1.enabled = on;
        self.chips1.enabled = on;
        self.color_box1.enabled = on;
        self.combo_box1.enabled = on;
        self.date_time_picker1.enabled = on;
        self.drawer1.enabled = on;
        self.edit1.enabled = on;
        self.grid1.enabled = on;
        self.group_box1.enabled = on;
        self.image1.enabled = on;
        self.label1.enabled = on;
        self.link_label1.enabled = on;
        self.list_box1.enabled = on;
        self.list_view1.enabled = on;
        self.mask_edit1.enabled = on;
        self.memo1.enabled = on;
        self.multi_select1.enabled = on;
        self.page_control1.enabled = on;
        self.pagination1.enabled = on;
        self.paint_box1.enabled = on;
        self.panel1.enabled = on;
        self.progress_bar1.enabled = on;
        self.radio_button1.enabled = on;
        self.radio_group1.enabled = on;
        self.scroll_bar1.enabled = on;
        self.scroll_box1.enabled = on;
        self.shape1.enabled = on;
        self.speed_button1.enabled = on;
        self.spin_edit1.enabled = on;
        self.splitter1.enabled = on;
        self.status_bar1.enabled = on;
        self.timer1.enabled = on;
        self.toggle1.enabled = on;
        self.tool_bar1.enabled = on;
        self.track_bar1.enabled = on;
        self.tree_view1.enabled = on;
    }

    /// `button2.on_click`
    ///
    /// Flips `visible` on every component that has it.
    ///
    /// A component still drawn after this ran is a defect. Measured on
    /// makepad-widgets 1.0.0, several adopted widgets ship an empty
    /// `set_visible`, so expect this one to find more than `enabled` does.
    pub fn toggle_visible(&mut self) {
        let on = !self.badge1.visible;
        // 43 components carry `visible` — every one but the Timer.
        self.badge1.visible = on;
        self.bevel1.visible = on;
        self.bit_btn1.visible = on;
        self.breadcrumb1.visible = on;
        self.button4.visible = on;
        self.card1.visible = on;
        self.category_panel1.visible = on;
        self.check_box1.visible = on;
        self.check_list_box1.visible = on;
        self.chips1.visible = on;
        self.color_box1.visible = on;
        self.combo_box1.visible = on;
        self.date_time_picker1.visible = on;
        self.drawer1.visible = on;
        self.edit1.visible = on;
        self.grid1.visible = on;
        self.group_box1.visible = on;
        self.image1.visible = on;
        self.label1.visible = on;
        self.link_label1.visible = on;
        self.list_box1.visible = on;
        self.list_view1.visible = on;
        self.mask_edit1.visible = on;
        self.memo1.visible = on;
        self.multi_select1.visible = on;
        self.page_control1.visible = on;
        self.pagination1.visible = on;
        self.paint_box1.visible = on;
        self.panel1.visible = on;
        self.progress_bar1.visible = on;
        self.radio_button1.visible = on;
        self.radio_group1.visible = on;
        self.scroll_bar1.visible = on;
        self.scroll_box1.visible = on;
        self.shape1.visible = on;
        self.speed_button1.visible = on;
        self.spin_edit1.visible = on;
        self.splitter1.visible = on;
        self.status_bar1.visible = on;
        self.toggle1.visible = on;
        self.tool_bar1.visible = on;
        self.track_bar1.visible = on;
        self.tree_view1.visible = on;
    }

    /// `button3.on_click`
    ///
    /// Flips `readonly` on the three components that have it.
    ///
    /// Three, out of forty-four. That is the finding, before a single click:
    /// `readonly` barely exists in this component set. A Grid has no
    /// `readonly` of its own — its GridColumn does.
    ///
    /// `readonly` differs from `enabled`: a read-only field still takes focus
    /// and still lets text be selected and copied; it only refuses the edit.
    /// That distinction is what makes it the property a data-aware control
    /// needs, where browse means read-only and insert or edit means writable.
    pub fn toggle_readonly(&mut self) {
        let on = !self.edit1.readonly;
        // 16 components carry `readonly`: every control that holds a
        // value the person can change. It must NOT change how any of them
        // looks — that is `enabled`. They simply stop accepting the change.
        self.check_box1.readonly = on;
        self.check_list_box1.readonly = on;
        self.chips1.readonly = on;
        self.color_box1.readonly = on;
        self.combo_box1.readonly = on;
        self.date_time_picker1.readonly = on;
        self.edit1.readonly = on;
        self.grid1.readonly = on;
        self.mask_edit1.readonly = on;
        self.memo1.readonly = on;
        self.multi_select1.readonly = on;
        self.radio_button1.readonly = on;
        self.radio_group1.readonly = on;
        self.spin_edit1.readonly = on;
        self.toggle1.readonly = on;
        self.track_bar1.readonly = on;
    }

    // New event handlers go here.
}
