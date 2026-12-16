//! View widget for the "Save project as template" modal dialog.

use makepad_widgets::*;

/// The dialog's state as plain values, the shape `crawrad_project`'s
/// `SaveDialog::parts` gives: this crate knows no `crawrad-project` type.
pub type SaveTemplateTuple = (
    String,
    String,
    String,
    String,
    String,
    Vec<(String, String, String, String, bool, bool)>,
    Vec<(String, String, String, bool)>,
    bool,
);

impl From<SaveTemplateTuple> for SaveTemplateParts {
    fn from(t: SaveTemplateTuple) -> Self {
        let (name, category, description, extra, destination, rows, messages, saved) = t;
        let rows = rows.into_iter();
        let rows = rows.map(|(value, found_in, placeholder, prompt, ticked, always)| {
            SaveTemplateRowParts {
                value,
                found_in,
                placeholder,
                prompt,
                ticked,
                always,
            }
        });
        let messages = messages.into_iter();
        let messages = messages.map(|(at, verb, text, error)| SaveTemplateLineParts {
            at,
            verb,
            text,
            error,
        });
        let (rows, messages) = (rows.collect(), messages.collect());
        Self {
            name,
            category,
            description,
            extra,
            destination,
            rows,
            messages,
            saved,
        }
    }
}

/// One row of the candidate values table in [`SaveTemplateParts`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveTemplateRowParts {
    /// Original value found in the project or added by the user.
    pub value: String,
    /// Where the value was found (e.g. `"3 files"`, `"form title"`, `"custom"`).
    pub found_in: String,
    /// Placeholder key used in `cargo-generate.toml`.
    pub placeholder: String,
    /// Prompt shown when generating a project from this template.
    pub prompt: String,
    /// Whether this row is ticked.
    pub ticked: bool,
    /// Whether this row is the locked project-name row.
    pub always: bool,
}

/// One status line in the MESSAGES strip of [`SaveTemplateParts`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveTemplateLineParts {
    /// Wall-clock timestamp (`HH:MM:SS`).
    pub at: String,
    /// Short uppercase verb (`CHECK` or `SAVE`).
    pub verb: String,
    /// Message text.
    pub text: String,
    /// True when this line is an error/refusal.
    pub error: bool,
}

/// Plain data parts for populating [`SaveTemplateView`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveTemplateParts {
    /// Template display name.
    pub name: String,
    /// Template category.
    pub category: String,
    /// Template description.
    pub description: String,
    /// Extra value input text.
    pub extra: String,
    /// Destination path preview `<store>/<id>/`.
    pub destination: String,
    /// Candidate value rows.
    pub rows: Vec<SaveTemplateRowParts>,
    /// Log lines for the MESSAGES strip.
    pub messages: Vec<SaveTemplateLineParts>,
    /// True after a successful save (switches primary button to Close).
    pub saved: bool,
}

/// User interaction emitted by [`SaveTemplateView`].
#[derive(Clone, Debug, DefaultNone, PartialEq)]
pub enum SaveTemplateAction {
    /// No action this frame.
    None,
    /// Template name input changed.
    SetName(String),
    /// Template category input changed.
    SetCategory(String),
    /// Template description input changed.
    SetDescription(String),
    /// Candidate row checkbox toggled.
    Tick(usize, bool),
    /// Candidate row placeholder input changed.
    SetPlaceholder(usize, String),
    /// Candidate row question prompt input changed.
    SetPrompt(usize, String),
    /// Extra value input changed.
    SetExtra(String),
    /// Add button or Enter pressed on the extra value input.
    AddValue,
    /// Save template button pressed.
    Save,
    /// Close or Cancel button pressed.
    Close,
}

live_design! {
    use link::shaders::*;
    use link::widgets::*;
    use link::theme::*;
    use crate::data_grid_view::*;
    use crate::data_connect_view::*;

    SaveLabel = <Label> {
        width: Fit, height: Fit,
        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #xd4d6d9 }
        text: ""
    }
    SaveMuted = <SaveLabel> { draw_text: { color: #x8d9095 } }
    SaveMono = <SaveLabel> { draw_text: { text_style: <THEME_FONT_CODE> { font_size: 8.5 } } }
    SaveMonoMuted = <SaveMono> { draw_text: { color: #x8d9095 } }
    SaveAccentMono = <SaveMono> { draw_text: { color: #xe8622c } }

    SaveInput = <TextInput> {
        width: Fill, height: 26.0,
        padding: { left: 8.0, right: 8.0, top: 5.0, bottom: 5.0 },
        draw_bg: {
            border_radius: 3.0, border_size: 1.0,
            color: #x151618, color_focus: #x151618,
            border_color_1: #x2e3034, border_color_2: #x2e3034,
            border_color_1_focus: #xe8622c, border_color_2_focus: #xe8622c,
        }
        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #xe6e7e9 }
        empty_text: ""
    }

    SaveCellInput = <SaveInput> {
        height: 22.0,
        padding: { left: 6.0, right: 6.0, top: 3.0, bottom: 3.0 },
        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.0 } color: #xd4d6d9 }
    }

    SaveButton = <GridBtn> {}
    SavePrimaryButton = <GridSaveBtn> {}
    SaveCloseButton = <GridCloseXBtn> {}

    SaveRule = <View> {
        width: Fill, height: 1.0,
        show_bg: true,
        draw_bg: { color: #x2e3034 }
    }

    SaveAlwaysRow = <View> {
        width: Fill, height: Fit,
        flow: Down,
        <View> {
            width: Fill, height: 28.0,
            flow: Right, align: { y: 0.5 },
            padding: { left: 8.0, right: 8.0 },
            spacing: 8.0,
            tick = <CheckBox> { width: 28.0, height: Fit, text: "" }
            val = <SaveMono> { width: 130.0 }
            found = <SaveMuted> { width: 95.0 }
            ph = <SaveAccentMono> { width: 130.0 }
            prompt = <SaveMuted> { width: Fill }
        }
        <SaveRule> {}
    }

    SaveCandidateRow = <View> {
        width: Fill, height: Fit,
        flow: Down,
        <View> {
            width: Fill, height: 30.0,
            flow: Right, align: { y: 0.5 },
            padding: { left: 8.0, right: 8.0 },
            spacing: 8.0,
            tick = <CheckBox> { width: 28.0, height: Fit, text: "" }
            val = <SaveMono> { width: 130.0 }
            found = <SaveMuted> { width: 95.0 }
            ph = <SaveCellInput> { width: 130.0 }
            prompt = <SaveCellInput> { width: Fill }
        }
        <SaveRule> {}
    }

    SaveMsgRow = <View> {
        width: Fill, height: 18.0,
        flow: Right, align: { y: 0.5 }, spacing: 8.0,
        padding: { left: 8.0, right: 8.0 },
        at = <SaveMonoMuted> { width: Fit }
        verb = <SaveLabel> {
            width: 44.0,
            draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 8.0 } }
        }
        text = <SaveLabel> { width: Fill }
    }

    pub SaveTemplateView = {{SaveTemplateView}} {
        width: 720.0, height: Fit,
        <RoundedView> {
            width: 720.0, height: Fit,
            flow: Down,
            draw_bg: {
                color: #x232427,
                border_color: #x3a3c41,
                border_size: 1.0,
                border_radius: 8.0,
            }

            // 1. Title row + rule
            title_row = <View> {
                width: Fill, height: 36.0,
                flow: Right, align: { y: 0.5 },
                padding: { left: 16.0, right: 12.0 },
                title = <Label> {
                    width: Fit, height: Fit,
                    draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 10.5 } color: #xf0f1f3 }
                    text: "Save project as template"
                }
                <View> { width: Fill, height: 1.0 }
                btn_close = <SaveCloseButton> {}
            }
            <SaveRule> {}

            // Body
            body = <View> {
                width: Fill, height: Fit,
                flow: Down,
                padding: { left: 16.0, right: 16.0, top: 14.0, bottom: 14.0 },
                spacing: 10.0,

                // 2. Name, Category, Description (labels 92 px on LEFT)
                <View> {
                    width: Fill, height: Fit,
                    flow: Right, align: { y: 0.5 }, spacing: 8.0,
                    <SaveLabel> { width: 92.0, text: "Name" }
                    inp_name = <SaveInput> {}
                }
                <View> {
                    width: Fill, height: Fit,
                    flow: Right, align: { y: 0.5 }, spacing: 8.0,
                    <SaveLabel> { width: 92.0, text: "Category" }
                    inp_category = <SaveInput> { width: 200.0 }
                    <SaveMuted> { width: Fit, text: "an existing one or a new one" }
                }
                <View> {
                    width: Fill, height: Fit,
                    flow: Right, align: { y: 0.5 }, spacing: 8.0,
                    <SaveLabel> { width: 92.0, text: "Description" }
                    inp_description = <SaveInput> {}
                }

                // 3. Values section header
                <View> {
                    width: Fill, height: Fit,
                    flow: Right, align: { y: 0.5 }, spacing: 8.0,
                    padding: { top: 4.0 },
                    <SaveLabel> {
                        draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 8.5 } color: #x8d9095 }
                        text: "VALUES THAT BECOME QUESTIONS"
                    }
                    <SaveMuted> { text: "ticked values are replaced in every copied file" }
                }

                // 4. Table
                <RoundedView> {
                    width: Fill, height: Fit,
                    flow: Down,
                    draw_bg: {
                        color: #x151618,
                        border_color: #x2e3034,
                        border_size: 1.0,
                        border_radius: 4.0,
                    }
                    <View> {
                        width: Fill, height: 26.0,
                        flow: Right, align: { y: 0.5 },
                        padding: { left: 8.0, right: 8.0 },
                        spacing: 8.0,
                        show_bg: true,
                        draw_bg: { color: #x1b1c1e }
                        <View> { width: 28.0, height: 1.0 }
                        <SaveMuted> { width: 130.0, text: "Value" }
                        <SaveMuted> { width: 95.0, text: "Found in" }
                        <SaveMuted> { width: 130.0, text: "Placeholder" }
                        <SaveMuted> { width: Fill, text: "Question" }
                    }
                    <SaveRule> {}
                    rows_list = <PortalList> {
                        width: Fill, height: 180.0,
                        scroll_bar: <ScrollBar> {}
                        SaveAlwaysRow = <SaveAlwaysRow> {}
                        SaveCandidateRow = <SaveCandidateRow> {}
                    }
                    <View> {
                        width: Fill, height: Fit,
                        flow: Right, align: { y: 0.5 },
                        padding: { left: 8.0, right: 8.0, top: 6.0, bottom: 6.0 },
                        spacing: 8.0,
                        show_bg: true,
                        draw_bg: { color: #x1b1c1e }
                        inp_extra = <SaveCellInput> {
                            width: Fill, height: 24.0,
                            empty_text: "Another value to turn into a question…"
                        }
                        btn_add = <SaveButton> { text: "Add" }
                    }
                }

                // 5. Destination box
                <RoundedView> {
                    width: Fill, height: Fit,
                    flow: Down, spacing: 2.0,
                    padding: { left: 10.0, right: 10.0, top: 8.0, bottom: 8.0 },
                    draw_bg: {
                        color: #x1b1c1e,
                        border_color: #x2e3034,
                        border_size: 1.0,
                        border_radius: 4.0,
                    }
                    lbl_dest = <Label> {
                        width: Fill, height: Fit,
                        draw_text: { text_style: <THEME_FONT_CODE> { font_size: 8.5 } color: #x8d9095 }
                        text: ""
                    }
                    <SaveMuted> {
                        width: Fill,
                        text: "Copied without target/ and .git/. The project itself is not changed."
                    }
                }

                // 6. MESSAGES strip (fixed height)
                <RoundedView> {
                    width: Fill, height: 64.0,
                    flow: Overlay,
                    draw_bg: {
                        color: #x151618,
                        border_color: #x2e3034,
                        border_size: 1.0,
                        border_radius: 4.0,
                    }
                    empty_msg = <View> {
                        width: Fill, height: Fill,
                        align: { y: 0.5 },
                        padding: { left: 10.0, right: 10.0 },
                        lbl_empty = <SaveMuted> {
                            width: Fill,
                            text: "Pick the values that become questions, then press Save template."
                        }
                    }
                    msg_list = <PortalList> {
                        width: Fill, height: Fill,
                        scroll_bar: <ScrollBar> {}
                        SaveMsgRow = <SaveMsgRow> {}
                    }
                }

                // 7. Button row
                <View> {
                    width: Fill, height: Fit,
                    flow: Right, align: { y: 0.5 }, spacing: 8.0,
                    padding: { top: 2.0 },
                    <View> { width: Fill, height: 1.0 }
                    btn_cancel = <SaveButton> { text: "Cancel" }
                    btn_save = <SavePrimaryButton> { text: "Save template" }
                }
            }
        }
    }
}

/// Modal card widget for saving an open project as a reusable template.
#[derive(Live, LiveHook, Widget)]
pub struct SaveTemplateView {
    #[deref]
    view: View,
    #[rust]
    rows: Vec<SaveTemplateRowParts>,
    #[rust]
    messages: Vec<SaveTemplateLineParts>,
    #[rust]
    saved: bool,
}

impl Widget for SaveTemplateView {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        let actions = cx.capture_actions(|cx| self.view.handle_event(cx, event, scope));
        let act = self.action(&actions);
        if act != SaveTemplateAction::None {
            cx.widget_action(self.widget_uid(), &scope.path, act);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let rows_list = self.view.portal_list(id!(rows_list));
        let msg_list = self.view.portal_list(id!(msg_list));
        while let Some(step) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = rows_list.borrow_mut_if_eq(&step) {
                list.set_item_range(cx, 0, self.rows.len());
                while let Some(i) = list.next_visible_item(cx) {
                    let Some(row) = self.rows.get(i) else {
                        continue;
                    };
                    if row.always {
                        let item = list.item(cx, i, live_id!(SaveAlwaysRow));
                        let chk = item.check_box(id!(tick));
                        chk.set_active(cx, true);
                        chk.set_disabled(cx, true);
                        item.label(id!(val)).set_text(cx, &row.value);
                        item.label(id!(found)).set_text(cx, &row.found_in);
                        item.label(id!(ph)).set_text(cx, &row.placeholder);
                        item.label(id!(prompt)).set_text(cx, &row.prompt);
                        item.draw_all(cx, scope);
                    } else {
                        let item = list.item(cx, i, live_id!(SaveCandidateRow));
                        item.check_box(id!(tick)).set_active(cx, row.ticked);
                        let val_lbl = item.label(id!(val));
                        val_lbl.set_text(cx, &row.value);
                        let val_color = if row.ticked {
                            vec4(0.831, 0.839, 0.851, 1.0)
                        } else {
                            vec4(0.553, 0.565, 0.584, 1.0)
                        };
                        val_lbl.apply_over(cx, live! { draw_text: { color: (val_color) } });
                        item.label(id!(found)).set_text(cx, &row.found_in);
                        let ph = item.text_input(id!(ph));
                        if ph.text() != row.placeholder {
                            ph.set_text(cx, &row.placeholder);
                        }
                        let prompt = item.text_input(id!(prompt));
                        if prompt.text() != row.prompt {
                            prompt.set_text(cx, &row.prompt);
                        }
                        item.draw_all(cx, scope);
                    }
                }
            } else if let Some(mut list) = msg_list.borrow_mut_if_eq(&step) {
                list.set_item_range(cx, 0, self.messages.len());
                while let Some(i) = list.next_visible_item(cx) {
                    let Some(line) = self.messages.get(i) else {
                        continue;
                    };
                    let item = list.item(cx, i, live_id!(SaveMsgRow));
                    item.label(id!(at)).set_text(cx, &line.at);
                    let verb_lbl = item.label(id!(verb));
                    verb_lbl.set_text(cx, &line.verb);
                    let text_lbl = item.label(id!(text));
                    text_lbl.set_text(cx, &line.text);
                    let color = if line.error {
                        vec4(1.0, 0.706, 0.690, 1.0) // #ffb4b0
                    } else {
                        vec4(0.624, 0.847, 0.651, 1.0) // #9fd8a6
                    };
                    verb_lbl.apply_over(cx, live! { draw_text: { color: (color) } });
                    text_lbl.apply_over(cx, live! { draw_text: { color: (color) } });
                    item.draw_all(cx, scope);
                }
            }
        }
        DrawStep::done()
    }
}

impl SaveTemplateView {
    /// Updates the view from `parts`.
    pub fn set_view(&mut self, cx: &mut Cx, parts: Option<&SaveTemplateParts>) {
        let Some(parts) = parts else {
            return;
        };
        set_input_if_diff(cx, &self.view.text_input(id!(inp_name)), &parts.name);
        set_input_if_diff(
            cx,
            &self.view.text_input(id!(inp_category)),
            &parts.category,
        );
        set_input_if_diff(
            cx,
            &self.view.text_input(id!(inp_description)),
            &parts.description,
        );
        set_input_if_diff(cx, &self.view.text_input(id!(inp_extra)), &parts.extra);
        self.view
            .label(id!(lbl_dest))
            .set_text(cx, &parts.destination);
        self.rows = parts.rows.clone();
        self.messages = parts.messages.clone();
        self.saved = parts.saved;
        self.view
            .view(id!(empty_msg))
            .set_visible(cx, self.messages.is_empty());
        self.view.button(id!(btn_save)).set_text(
            cx,
            if parts.saved {
                "Close"
            } else {
                "Save template"
            },
        );
        self.view.portal_list(id!(rows_list)).redraw(cx);
        self.view.portal_list(id!(msg_list)).redraw(cx);
        self.redraw(cx);
    }

    /// Reads the user action emitted this frame, if any.
    pub fn action(&mut self, actions: &Actions) -> SaveTemplateAction {
        if self.view.button(id!(btn_close)).clicked(actions)
            || self.view.button(id!(btn_cancel)).clicked(actions)
        {
            return SaveTemplateAction::Close;
        }
        if self.view.button(id!(btn_save)).clicked(actions) {
            return if self.saved {
                SaveTemplateAction::Close
            } else {
                SaveTemplateAction::Save
            };
        }
        if let Some(t) = self.view.text_input(id!(inp_name)).changed(actions) {
            return SaveTemplateAction::SetName(t);
        }
        if let Some(t) = self.view.text_input(id!(inp_category)).changed(actions) {
            return SaveTemplateAction::SetCategory(t);
        }
        if let Some(t) = self.view.text_input(id!(inp_description)).changed(actions) {
            return SaveTemplateAction::SetDescription(t);
        }
        if let Some(t) = self.view.text_input(id!(inp_extra)).changed(actions) {
            return SaveTemplateAction::SetExtra(t);
        }
        if self.view.button(id!(btn_add)).clicked(actions)
            || self
                .view
                .text_input(id!(inp_extra))
                .returned(actions)
                .is_some()
        {
            return SaveTemplateAction::AddValue;
        }
        for (i, item) in self
            .view
            .portal_list(id!(rows_list))
            .items_with_actions(actions)
        {
            if self.rows.get(i).is_some_and(|r| r.always) {
                continue;
            }
            if let Some(v) = item.check_box(id!(tick)).changed(actions) {
                return SaveTemplateAction::Tick(i, v);
            }
            if let Some(t) = item.text_input(id!(ph)).changed(actions) {
                return SaveTemplateAction::SetPlaceholder(i, t);
            }
            if let Some(t) = item.text_input(id!(prompt)).changed(actions) {
                return SaveTemplateAction::SetPrompt(i, t);
            }
        }
        SaveTemplateAction::None
    }
}

fn set_input_if_diff(cx: &mut Cx, inp: &TextInputRef, value: &str) {
    if inp.text() != value {
        inp.set_text(cx, value);
    }
}

impl SaveTemplateViewRef {
    /// Updates the inner [`SaveTemplateView`] from `parts`.
    pub fn set_view(&self, cx: &mut Cx, parts: Option<&SaveTemplateParts>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_view(cx, parts);
        }
    }

    /// Reads the user action emitted this frame, if any.
    pub fn action(&self, actions: &Actions) -> SaveTemplateAction {
        let own = actions
            .find_widget_action(self.widget_uid())
            .cast::<SaveTemplateAction>();
        if own != SaveTemplateAction::None {
            return own;
        }
        self.borrow_mut()
            .map_or(SaveTemplateAction::None, |mut inner| inner.action(actions))
    }
}
