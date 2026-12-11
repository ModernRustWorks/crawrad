//! **A combo that opens**, because Makepad's does not open here.
//!
//! `DropDown` answers a press by handing a `PopupMenu` to a global map and
//! drawing it in an overlay pass. In this IDE that menu never comes up --
//! not in a dialog, not in the Inspector, not for a real mouse and not for
//! a synthetic one -- so every combo in the product was a label you could
//! read and not change. The owner, three times: *"cadê os combos? Tudo
//! fixo está."*
//!
//! So this is a BUTTON that shows the value and a LIST that appears under
//! it, both of which answer a click. No overlay, no global map, no popup:
//! the list is a child of whatever holds the combo, and that grows to take
//! it. The list is a `PortalList`, so a hundred models cost what three do.

use makepad_widgets::*;

live_design! {
    use link::widgets::*;
    use link::theme::*;

    pub ComboRowButton = <Button> {
        width: Fill, height: 24.0,
        align: { x: 0.0, y: 0.5 },
        padding: { left: 10.0, right: 10.0 }
        draw_bg: {
            color_dither: 0.0
            border_size: 0.0
            color: #2a2d2e
            color_hover: #37373d
        }
        draw_text: { color: #cccccc, color_hover: #ffffff }
    }

    pub ComboView = {{ComboView}} {
        width: Fill, height: Fit, flow: Down, spacing: 2.0,
        // THE FIELD, WITH ITS ARROW. Without the arrow this is an edit
        // box: the owner said so in one line -- "você não sabe o que é
        // combo box? Que tem a setinha para baixo para abrir?" -- and he
        // was right, nothing on it said it opened. The arrow is DRAWN, a
        // triangle in the shader, never a glyph from a font.
        cb_head = <View> {
            width: Fill, height: Fit, flow: Overlay,
            cb_field = <Button> {
                width: Fill, height: 28.0,
                align: { x: 0.0, y: 0.5 },
                padding: { left: 10.0, right: 26.0 }
                draw_bg: {
                    color_dither: 0.0
                    border_size: 1.0
                    border_radius: 3.0
                    color: #3c3c3c
                    color_hover: #4a4a4a
                }
                draw_text: { color: #e8e8e8 }
            }
            <View> {
                width: Fill, height: 28.0,
                align: { x: 1.0, y: 0.5 },
                padding: { right: 9.0 }
                cb_arrow = <View> {
                    width: 9.0, height: 5.0,
                    show_bg: true,
                    draw_bg: {
                        color: #c8c8c8
                        fn pixel(self) -> vec4 {
                            // A triangle pointing down: wide at the top,
                            // one point at the bottom.
                            let away = abs(self.pos.x - 0.5) * 2.0;
                            let edge = away - (1.0 - self.pos.y);
                            let ink = 1.0 - smoothstep(0.0, 0.22, edge);
                            return vec4(self.color.rgb * self.color.a * ink, self.color.a * ink);
                        }
                    }
                }
            }
        }
        cb_open = <View> {
            visible: false,
            width: Fill, height: 150.0,
            show_bg: true,
            draw_bg: { color: #252526 }
            cb_list = <PortalList> {
                width: Fill, height: Fill,
                ComboRow = <View> { width: Fill, height: Fit, cb_item = <ComboRowButton> {} }
            }
        }
    }
}

/// **What the reader did in a combo.**
#[derive(Clone, Debug, DefaultNone)]
pub enum ComboAction {
    /// Took the item at this place in the list it was given.
    Pick(usize),
    /// Opened or shut the list; nothing was chosen.
    Turned,
    None,
}

#[derive(Live, Widget)]
pub struct ComboView {
    #[deref]
    view: View,
    /// What it offers, in the order it offers them.
    #[rust]
    items: Vec<String>,
    /// The one in use, if any.
    #[rust]
    at: Option<usize>,
    /// Is the list on screen?
    #[rust]
    open: bool,
}

impl LiveHook for ComboView {}

impl Widget for ComboView {
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let shown = self.shown().to_string();
        self.view.button(id!(cb_head.cb_field)).set_text(cx, &shown);
        self.view.view(id!(cb_open)).set_visible(cx, self.open);
        while let Some(next) = self.view.draw_walk(cx, scope, walk).step() {
            let list_ref = next.as_portal_list();
            let Some(mut list) = list_ref.borrow_mut() else {
                continue;
            };
            list.set_item_range(cx, 0, self.items.len());
            while let Some(i) = list.next_visible_item(cx) {
                let Some(text) = self.items.get(i) else {
                    continue;
                };
                let row = list.item(cx, i, live_id!(ComboRow));
                row.button(id!(cb_item)).set_text(cx, text);
                row.draw_all(cx, &mut Scope::empty());
            }
        }
        DrawStep::done()
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }
}

impl ComboView {
    /// **The text the field shows**: the item in use, or nothing.
    pub fn shown(&self) -> &str {
        self.at
            .and_then(|i| self.items.get(i))
            .map(String::as_str)
            .unwrap_or_default()
    }

    /// **What it offers**, for whoever asks what can be chosen.
    pub fn items(&self) -> &[String] {
        &self.items
    }

    /// **Where an item sits**, by its text, for an agent that asks by name.
    pub fn place_of(&self, label: &str) -> Option<usize> {
        self.items.iter().position(|i| i == label)
    }

    /// **Puts what it offers in it**, shutting the list.
    pub fn set_items(&mut self, cx: &mut Cx, items: Vec<String>, at: Option<usize>) {
        self.items = items;
        self.at = at;
        self.open = false;
        self.redraw(cx);
    }

    /// **Takes the item at this place**, as a click on its row would.
    pub fn take(&mut self, cx: &mut Cx, at: usize) {
        if at < self.items.len() {
            self.at = Some(at);
        }
        self.open = false;
        self.redraw(cx);
    }

    /// **Shuts the list**, for a screen closing every other combo.
    pub fn shut(&mut self, cx: &mut Cx) {
        if self.open {
            self.open = false;
            self.redraw(cx);
        }
    }

    /// **Answers a click**: the field turns the list, a row takes its item.
    pub fn action(&mut self, cx: &mut Cx, actions: &Actions) -> ComboAction {
        if self.view.button(id!(cb_head.cb_field)).clicked(actions) {
            self.open = !self.open;
            self.redraw(cx);
            return ComboAction::Turned;
        }
        let list = self.view.portal_list(id!(cb_open.cb_list));
        if !list.any_items_with_actions(actions) {
            return ComboAction::None;
        }
        for (i, row) in list.items_with_actions(actions) {
            if row.button(id!(cb_item)).clicked(actions) {
                self.take(cx, i);
                return ComboAction::Pick(i);
            }
        }
        ComboAction::None
    }
}

impl ComboViewRef {
    /// [`ComboView::set_items`], through the reference.
    pub fn set_items(&self, cx: &mut Cx, items: Vec<String>, at: Option<usize>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_items(cx, items, at);
        }
    }

    /// [`ComboView::action`], through the reference.
    pub fn action(&self, cx: &mut Cx, actions: &Actions) -> ComboAction {
        match self.borrow_mut() {
            Some(mut inner) => inner.action(cx, actions),
            None => ComboAction::None,
        }
    }

    /// [`ComboView::items`], through the reference.
    pub fn items(&self) -> Vec<String> {
        self.borrow()
            .map(|i| i.items().to_vec())
            .unwrap_or_default()
    }

    /// [`ComboView::shown`], through the reference.
    pub fn shown(&self) -> String {
        self.borrow()
            .map(|i| i.shown().to_string())
            .unwrap_or_default()
    }

    /// [`ComboView::place_of`], through the reference.
    pub fn place_of(&self, label: &str) -> Option<usize> {
        self.borrow().and_then(|i| i.place_of(label))
    }

    /// [`ComboView::take`], through the reference.
    pub fn take(&self, cx: &mut Cx, at: usize) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.take(cx, at);
        }
    }

    /// [`ComboView::shut`], through the reference.
    pub fn shut(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.shut(cx);
        }
    }
}
