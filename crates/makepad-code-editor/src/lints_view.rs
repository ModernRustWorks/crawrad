//! **The Lints page** of Project Options (#167): the `[lints]` table of the
//! project's `Cargo.toml` as a list -- each lint with its level in four
//! buttons, how many times the last build found it, and a way to add one.
//!
//! The view only draws and reports; what the table holds and how it is
//! written is `crawrad_project::lints`.

use makepad_widgets::*;

/// A row: (the lint as `tool::name`, its level 0 allow .. 3 forbid, how
/// many times the last build found it, or `None` when nothing was counted).
pub type LintRowParts = (String, usize, Option<usize>);

/// The four levels, in the buttons' order.
pub const LEVELS: [&str; 4] = ["allow", "warn", "deny", "forbid"];

const LEVEL_IDS: [LiveId; 4] = [
    live_id!(level_0),
    live_id!(level_1),
    live_id!(level_2),
    live_id!(level_3),
];

/// What the Lints page was asked this frame.
#[derive(Clone, Debug, DefaultNone, PartialEq)]
pub enum LintsAction {
    None,
    /// Row `.0` set to level `.1` (an index into [`LEVELS`]).
    Level(usize, usize),
    /// Row's lint taken out of the table.
    Remove(usize),
    /// A lint typed in the box, to add at `warn`.
    Add(String),
}

live_design! {
    use link::shaders::*;
    use link::widgets::*;
    use link::theme::*;

    LintText = <Label> {
        width: Fit, height: Fit,
        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } color: #e7e7ea }
        text: ""
    }
    LintMuted = <LintText> { draw_text: { color: #8d9093 } }

    // One level of the four: the chosen one filled, the others outlined.
    LintLevel = <Button> {
        width: 58.0, height: 22.0,
        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #c9cbce color_hover: #ffffff }
        draw_bg: { border_radius: 3.0, border_size: 1.0, color: #00000000, color_hover: #34383c, color_down: #34383c, border_color_1: #4a4f54, border_color_2: #4a4f54 }
    }

    LintRow = <View> {
        width: Fill, height: 30.0,
        flow: Right, align: { y: 0.5 },
        padding: { left: 8.0, right: 8.0 },
        spacing: 6.0,
        name = <LintText> { width: Fill, draw_text: { text_style: <THEME_FONT_CODE> { font_size: 8.5 } } }
        found = <LintMuted> { width: 70.0 }
        level_0 = <LintLevel> { text: "allow" }
        level_1 = <LintLevel> { text: "warn" }
        level_2 = <LintLevel> { text: "deny" }
        level_3 = <LintLevel> { text: "forbid" }
        remove = <Button> {
            width: 24.0, height: 22.0, text: "✕",
            draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #8d9093 color_hover: #f0a39c }
            draw_bg: { border_radius: 3.0, border_size: 0.0, color: #00000000, color_hover: #3a2626, color_down: #3a2626 }
        }
    }

    pub LintsView = {{LintsView}} {
        width: Fill, height: Fill,
        flow: Down, spacing: 8.0,
        <LintText> {
            draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 12.0 } }
            text: "Lints"
        }
        note = <LintMuted> { width: Fill }
        list = <PortalList> {
            width: Fill, height: Fill,
            scroll_bar: <ScrollBar> {}
            LintRow = <LintRow> {}
        }
        add_row = <View> {
            width: Fill, height: Fit,
            flow: Right, align: { y: 0.5 }, spacing: 8.0,
            add_box = <TextInput> {
                width: Fill, height: 28.0,
                empty_text: "clippy::unwrap_used, rust::missing_docs, …"
            }
            add = <Button> { width: Fit, height: 28.0, padding: { left: 12.0, right: 12.0 }, text: "Add" }
        }
    }
}

#[derive(Live, LiveHook, Widget)]
pub struct LintsView {
    #[deref]
    view: View,
    #[rust]
    rows: Vec<LintRowParts>,
    #[rust]
    editable: bool,
}

impl Widget for LintsView {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        let actions = cx.capture_actions(|cx| self.view.handle_event(cx, event, scope));
        let act = self.action(&actions);
        if let LintsAction::Add(_) = act {
            // Taken: the box is ready for the next one.
            self.view.text_input(id!(add_row.add_box)).set_text(cx, "");
        }
        if act != LintsAction::None {
            cx.widget_action(self.widget_uid(), &scope.path, act);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        while let Some(step) = self.view.draw_walk(cx, scope, walk).step() {
            let list = step.as_portal_list();
            let Some(mut list) = list.borrow_mut() else {
                continue;
            };
            list.set_item_range(cx, 0, self.rows.len());
            while let Some(i) = list.next_visible_item(cx) {
                let Some((name, level, found)) = self.rows.get(i) else {
                    continue;
                };
                let item = list.item(cx, i, live_id!(LintRow));
                item.label(id!(name)).set_text(cx, name);
                let found = match found {
                    Some(0) | None => String::new(),
                    Some(n) => format!("{n} found"),
                };
                item.label(id!(found)).set_text(cx, &found);
                for (l, id) in LEVEL_IDS.iter().enumerate() {
                    let on = l == *level;
                    let (bg, ink) = match on {
                        true => (
                            vec4(0.910, 0.569, 0.290, 1.0),
                            vec4(0.106, 0.114, 0.122, 1.0),
                        ),
                        false => (vec4(0.0, 0.0, 0.0, 0.0), vec4(0.788, 0.796, 0.808, 1.0)),
                    };
                    let button = item.button(&[*id]);
                    button.apply_over(
                        cx,
                        live! { draw_bg: { color: (bg) } draw_text: { color: (ink) } },
                    );
                    button.set_enabled(cx, self.editable);
                }
                item.button(id!(remove)).set_visible(cx, self.editable);
                item.draw_all(cx, scope);
            }
        }
        DrawStep::done()
    }
}

impl LintsView {
    /// Paints the note and the rows. `editable` is false when the project
    /// takes its lints from the workspace: they are changed there.
    pub fn set_view(&mut self, cx: &mut Cx, note: &str, rows: Vec<LintRowParts>, editable: bool) {
        self.view.label(id!(note)).set_text(cx, note);
        self.view.view(id!(add_row)).set_visible(cx, editable);
        self.rows = rows;
        self.editable = editable;
        self.view.portal_list(id!(list)).redraw(cx);
        self.redraw(cx);
    }

    /// What the user did this frame.
    pub fn action(&mut self, actions: &Actions) -> LintsAction {
        let typed = self.view.text_input(id!(add_row.add_box));
        let returned = typed.returned(actions).is_some();
        if self.view.button(id!(add_row.add)).clicked(actions) || returned {
            let text = typed.text().trim().to_string();
            if !text.is_empty() {
                return LintsAction::Add(text);
            }
        }
        let list = self.view.portal_list(id!(list));
        for (i, item) in list.items_with_actions(actions) {
            if item.button(id!(remove)).clicked(actions) {
                return LintsAction::Remove(i);
            }
            for (l, id) in LEVEL_IDS.iter().enumerate() {
                if item.button(&[*id]).clicked(actions) {
                    return LintsAction::Level(i, l);
                }
            }
        }
        LintsAction::None
    }
}

impl LintsViewRef {
    pub fn set_view(&self, cx: &mut Cx, note: &str, rows: Vec<LintRowParts>, editable: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_view(cx, note, rows, editable);
        }
    }

    pub fn action(&self, actions: &Actions) -> LintsAction {
        // The view re-emits its buttons' clicks as one action of its own.
        let own = actions
            .find_widget_action(self.widget_uid())
            .cast::<LintsAction>();
        if own != LintsAction::None {
            return own;
        }
        self.borrow_mut()
            .map_or(LintsAction::None, |mut inner| inner.action(actions))
    }
}
