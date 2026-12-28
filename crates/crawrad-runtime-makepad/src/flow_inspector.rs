//! What the Inspector shows of a game: the scene or the transition selected on the flow.

use crawrad_flow_view::{FieldEdit, FieldPiece, FlowEdit, FlowPicture, PieceLook};
use crawrad_note::note;
use makepad_widgets::*;

use crate::flow_view::FlowViewAction;

const ROW_H: f64 = 26.0;
/// The width of the cross at the end of an event with a handler.
const REMOVE_W: f64 = 20.0;
/// The fields of a piece, by what each one changes.
const PIECE_FIELDS: [(&str, &[LiveId]); 8] = [
    ("name", id!(piece_box.name.value)),
    ("x", id!(piece_box.place.x)),
    ("y", id!(piece_box.place.y)),
    ("w", id!(piece_box.extent.w)),
    ("h", id!(piece_box.extent.h)),
    ("color", id!(piece_box.color.value)),
    ("text", id!(piece_box.words.text)),
    ("size", id!(piece_box.words.size)),
];
/// Where the handlers start, as a part of the width.
const NAME_PART: f64 = 0.45;

live_design! {
    link crawrad;
    use link::widgets::*;
    use link::theme::*;

    pub CrawradFlowInspectorBase = {{CrawradFlowInspector}} {}

    FlowInspectorButton = <Button> {
        width: Fit, height: 24.0,
        padding: { left: 8.0, right: 8.0, top: 2.0, bottom: 2.0 },
        draw_bg: {
            color: #2b2d30, color_hover: #35373b, color_down: #3c3f41,
            border_color_1: #4a4d52, border_color_2: #4a4d52,
        }
        draw_text: { color: #dfe1e5, text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } }
        text: ""
    }

    FlowInspectorField = <TextInput> {
        width: Fill, height: 26.0,
        padding: { left: 6.0, right: 6.0, top: 4.0, bottom: 4.0 },
        draw_bg: {
            color: #1e2022,
            border_color_1: #3a3f4b,
            border_color_2: #3a3f4b,
            border_color_1_focus: #4fc3f7,
            border_color_2_focus: #4fc3f7,
            border_size: 1.0,
            border_radius: 1.0,
        }
        draw_text: {
            color: #e6e7e8, color_empty: #6b7280, color_empty_hover: #8d9093, color_empty_focus: #6b7280,
            text_style: <THEME_FONT_REGULAR> { font_size: 9.5 }
        }
        // Born empty: Makepad only dims the hint after the text changes once.
        animator: { empty = { default: on } }
    }

    FlowInspectorCaption = <Label> {
        width: Fill, height: Fit, margin: 0.0, padding: 0.0,
        draw_text: { color: #8d9093, text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } }
        text: ""
    }

    FlowInspectorPair = <View> { width: Fill, height: Fit, flow: Right, spacing: 6.0 }

    pub CrawradFlowInspector = <CrawradFlowInspectorBase> {
        width: Fill, height: Fill,
        flow: Down, spacing: 8.0,
        padding: { left: 10.0, right: 10.0, top: 4.0, bottom: 10.0 },

        draw_name: {
            color: #c9ced8,
            text_style: <THEME_FONT_REGULAR> { font_size: 9.0 }
        }
        draw_handler: {
            color: #4fc3f7,
            text_style: <THEME_FONT_CODE> { font_size: 9.0 }
        }

        lbl_title = <Label> {
            width: Fill, height: Fit, margin: 0.0, padding: 0.0,
            draw_text: { color: #e6e6e6, text_style: <THEME_FONT_BOLD> { font_size: 10.0 } }
            text: ""
        }
        name_box = <View> {
            width: Fill, height: Fit, flow: Down, spacing: 4.0,
            <FlowInspectorCaption> { text: "Name" }
            edt_scene_name = <FlowInspectorField> { empty_text: "Scene name" }
        }
        trigger_box = <View> {
            width: Fill, height: Fit, flow: Down, spacing: 4.0, visible: false,
            <FlowInspectorCaption> { text: "Goes when" }
            edt_trigger = <FlowInspectorField> { empty_text: "Key Space · After 3 s · If handler" }
        }
        piece_box = <View> {
            width: Fill, height: Fit, flow: Down, spacing: 8.0, visible: false,
            name = <View> {
                width: Fill, height: Fit, flow: Down, spacing: 4.0,
                <FlowInspectorCaption> { text: "Name" }
                value = <FlowInspectorField> { empty_text: "snake_case" }
            }
            <FlowInspectorPair> { <FlowInspectorCaption> { text: "Left" } <FlowInspectorCaption> { text: "Top" } }
            place = <FlowInspectorPair> { x = <FlowInspectorField> {} y = <FlowInspectorField> {} }
            <FlowInspectorPair> { <FlowInspectorCaption> { text: "Width" } <FlowInspectorCaption> { text: "Height" } }
            extent = <FlowInspectorPair> { w = <FlowInspectorField> {} h = <FlowInspectorField> {} }
            color = <View> {
                width: Fill, height: Fit, flow: Down, spacing: 4.0,
                <FlowInspectorCaption> { text: "Color" }
                value = <FlowInspectorField> { empty_text: "#rrggbb" }
            }
            words = <View> {
                width: Fill, height: Fit, flow: Down, spacing: 4.0,
                <FlowInspectorCaption> { text: "Text" }
                text = <FlowInspectorField> {}
                <FlowInspectorCaption> { text: "Font size" }
                size = <FlowInspectorField> {}
            }
            collides = <CheckBox> {
                text: "Collides"
                draw_text: { color: #c9ced8, text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } }
            }
        }
        actions_row = <View> {
            width: Fill, height: Fit, flow: Right, spacing: 6.0,
            btn_make_start = <FlowInspectorButton> { text: "Make start" }
            btn_delete = <FlowInspectorButton> { text: "Delete" }
        }
        lbl_events = <FlowInspectorCaption> { text: "Events" }
        event_box = <View> {
            width: Fill, height: Fit,
            edt_event = <FlowInspectorField> { empty_text: "New: Key Left · player hits coin" }
        }
        events_rows = <View> { width: Fill, height: Fill }
        lbl_hint = <FlowInspectorCaption> { text: "" }
    }
}

/// The Inspector of the scene or transition selected on a flow.
#[note("flow-inspector-widget")]
#[derive(Live, LiveHook, Widget)]
pub struct CrawradFlowInspector {
    #[visible]
    #[live(true)]
    // Visibility toggle.
    pub visible: bool,
    #[live(false)]
    // Disabled controls refuse input; see `enabled::crawrad_disabled`.
    pub disabled: bool,
    #[deref]
    view: View,
    #[live]
    draw_name: DrawText,
    #[live]
    draw_handler: DrawText,
    #[rust]
    picture: FlowPicture,
    /// The events as drawn: `(rect, label, handler)`.
    #[rust]
    rows: Vec<(Rect, String, Option<String>)>,
}

/// The name of an event as a person writes it: a collision is `player hits coin`.
fn said_as(label: &str) -> String {
    let hit = label.strip_prefix("OnCollide ");
    hit.map_or(label.to_string(), |pair| pair.replace('\u{00d7}', " hits "))
}

/// `text` as it fits in `room` pixels, with an ellipsis when it does not.
fn shortened(draw: &mut DrawText, cx: &mut Cx2d, text: &str, room: f64) -> String {
    crawrad_runtime::grid::fit_text(text, room, true, |part| {
        let laid = draw.layout(cx, 0.0, 0.0, None, false, Align::default(), part);
        f64::from(laid.size_in_lpxs.width)
    })
}

/// What the field `what` of `piece` says; a text's fields are empty in a box.
fn value_of(piece: &FieldPiece, what: &str) -> String {
    let (color, text, size) = match &piece.look {
        PieceLook::Box { color } => (color, "", 0.0),
        PieceLook::Text { text, size, color } => (color, text.as_str(), *size),
    };
    match what {
        "name" => piece.name.clone(),
        "color" => color.clone(),
        "text" => text.to_string(),
        "x" => piece.rect.x.to_string(),
        "y" => piece.rect.y.to_string(),
        "w" => piece.rect.w.to_string(),
        "h" => piece.rect.h.to_string(),
        _ => size.to_string(),
    }
}

impl CrawradFlowInspector {
    /// Shows what is selected in `picture`.
    #[note("flow-inspector-set-picture")]
    pub fn set_picture(&mut self, cx: &mut Cx, picture: FlowPicture) {
        self.picture = picture;
        let piece = self.show_piece(cx);
        let arrow = self.arrow();
        let scene = self.scene().filter(|_| !piece);
        let title = match self.piece() {
            Some((_, piece)) => format!("{} Piece", piece.name),
            None => self.picture.panel_title(),
        };
        let title = if title.is_empty() {
            "No scene selected"
        } else {
            &title
        };
        self.view.label(id!(lbl_title)).set_text(cx, title);
        let shown = [
            (id!(name_box), arrow.is_none() && scene.is_some()),
            (id!(trigger_box), arrow.is_some()),
            (
                id!(actions_row),
                arrow.is_some() || scene.is_some() || piece,
            ),
            (id!(events_rows), !piece),
            (id!(event_box), scene.is_some()),
        ];
        for (part, on) in shown {
            self.view.view(part).set_visible(cx, on);
        }
        let events = if arrow.is_none() && scene.is_some() {
            "Events"
        } else {
            ""
        };
        self.view.label(id!(lbl_events)).set_text(cx, events);
        let start = scene
            .and_then(|i| self.picture.nodes.get(i))
            .is_some_and(|n| n.start);
        let make = self.view.button(id!(actions_row.btn_make_start));
        make.set_visible(cx, scene.is_some() && arrow.is_none() && !start);
        if let Some(label) = arrow.and_then(|i| self.picture.arrows.get(i)) {
            let trigger = self.view.text_input(id!(trigger_box.edt_trigger));
            trigger.set_text(cx, &label.label);
        } else if let Some(node) = scene.and_then(|i| self.picture.nodes.get(i)) {
            let name = self.view.text_input(id!(name_box.edt_scene_name));
            name.set_text(cx, &node.title);
        }
        let hint = match (arrow, scene) {
            (Some(_), _) => {
                "Key Space \u{00b7} After 3 s \u{00b7} If handler_name \u{2014} Enter applies."
            }
            _ if self.picture.field.is_some() && !piece => {
                "Double-click an event to open its code. Pick a piece in the Toolbox and click the scene to place it; click a piece to change it."
            }
            (None, Some(_)) => {
                "Double-click an event to open its code; an empty one gets a handler first. Drag from a scene's dot to another scene to connect them."
            }
            _ if piece => {
                "Enter applies. The arrows move the piece, with Ctrl by one, and with Shift change its size."
            }
            _ => "Click a scene or the label of a transition on the flow.",
        };
        self.view.label(id!(lbl_hint)).set_text(cx, hint);
        self.redraw(cx);
    }

    /// The piece selected in the open scene.
    fn piece(&self) -> Option<(usize, &FieldPiece)> {
        let field = self.picture.field.as_ref()?;
        let i = field.selected?;
        Some((i, field.pieces.get(i)?))
    }

    /// Writes the selected piece in its fields; whether there is one.
    fn show_piece(&self, cx: &mut Cx) -> bool {
        let found = self.piece();
        self.view
            .view(id!(piece_box))
            .set_visible(cx, found.is_some());
        let Some((_, piece)) = found else {
            return false;
        };
        for (what, field) in PIECE_FIELDS {
            let (field, said) = (self.view.text_input(field), value_of(piece, what));
            if field.text() != said {
                field.set_text(cx, &said);
            }
        }
        let words = matches!(piece.look, PieceLook::Text { .. });
        let part = self.view.view(id!(piece_box.words));
        part.set_visible(cx, words);
        let collides = self.view.check_box(id!(piece_box.collides));
        collides.set_active(cx, piece.collides);
        true
    }

    /// The change of the selected piece asked for by its fields, if any.
    fn piece_asked(&self, actions: &Actions) -> Option<FieldEdit> {
        let (i, piece) = self.piece()?;
        if self
            .view
            .button(id!(actions_row.btn_delete))
            .clicked(actions)
        {
            return Some(FieldEdit::Remove(i));
        }
        let change = |what: &str, to: String| Some(FieldEdit::Change(i, what.to_string(), to));
        let collides = self.view.check_box(id!(piece_box.collides));
        if let Some(on) = collides.changed(actions) {
            return change("collides", on.to_string());
        }
        for (what, field) in PIECE_FIELDS {
            let Some((said, _)) = self.view.text_input(field).returned(actions) else {
                continue;
            };
            if said != value_of(piece, what) {
                return change(what, said);
            }
        }
        None
    }

    fn arrow(&self) -> Option<usize> {
        let i = self.picture.selected_arrow?;
        (i < self.picture.arrows.len()).then_some(i)
    }

    fn scene(&self) -> Option<usize> {
        let i = self.picture.selected?;
        (i < self.picture.nodes.len()).then_some(i)
    }

    /// The edit asked for by the buttons and the fields, if any.
    fn asked(&self, cx: &mut Cx, actions: &Actions) -> Option<FlowEdit> {
        if self.piece().is_some() {
            return self.piece_asked(actions).map(FlowEdit::Field);
        }
        let name = self.view.text_input(id!(name_box.edt_scene_name));
        let trigger = self.view.text_input(id!(trigger_box.edt_trigger));
        let clicked = |button: &[LiveId]| self.view.button(button).clicked(actions);
        if let Some(i) = self.arrow() {
            if clicked(id!(actions_row.btn_delete)) {
                return Some(FlowEdit::Disconnect(i));
            }
            let said = trigger.returned(actions)?.0;
            return (said != self.picture.arrows[i].label).then_some(FlowEdit::Retrigger(i, said));
        }
        let i = self.scene()?;
        if clicked(id!(actions_row.btn_delete)) {
            return Some(FlowEdit::Remove(i));
        }
        if clicked(id!(actions_row.btn_make_start)) {
            return Some(FlowEdit::MakeStart(i));
        }
        let event = self.view.text_input(id!(event_box.edt_event));
        if let Some((said, _)) = event.returned(actions)
            && !said.trim().is_empty()
        {
            event.set_text(cx, "");
            return Some(FlowEdit::Wire(i, said));
        }
        let said = name.returned(actions)?.0;
        (said != self.picture.nodes[i].title).then_some(FlowEdit::Rename(i, said))
    }

    fn draw_rows(&mut self, cx: &mut Cx2d) {
        self.rows.clear();
        if self.arrow().is_some() || self.piece().is_some() {
            return;
        }
        let area = self.view.view(id!(events_rows)).area().rect(cx);
        let clip = Layout {
            clip_x: true,
            clip_y: true,
            ..Layout::default()
        };
        cx.begin_turtle(Walk::abs_rect(area), clip);
        for (i, row) in self.picture.events().iter().enumerate() {
            let at = area.pos + dvec2(0.0, i as f64 * ROW_H);
            let x = (area.size.x * NAME_PART).floor();
            let name = said_as(&row.label);
            let name = shortened(&mut self.draw_name, cx, &name, x - 6.0);
            self.draw_name.draw_abs(cx, at + dvec2(0.0, 5.0), &name);
            let named = row.handler.is_some();
            self.draw_handler.color = if named {
                vec4(0.310, 0.765, 0.969, 1.0) // #4fc3f7
            } else {
                vec4(0.369, 0.392, 0.447, 1.0) // #5e6472
            };
            let handler = row.handler.as_deref().unwrap_or("\u{2014}");
            let room = area.size.x - x - REMOVE_W;
            let handler = shortened(&mut self.draw_handler, cx, handler, room);
            self.draw_handler.draw_abs(cx, at + dvec2(x, 5.0), &handler);
            if named && !row.label.starts_with("If ") {
                self.draw_name.draw_abs(
                    cx,
                    at + dvec2(area.size.x - REMOVE_W + 6.0, 5.0),
                    "\u{00d7}",
                );
            }
            let size = dvec2(area.size.x, ROW_H);
            self.rows.push((
                Rect { pos: at, size },
                row.label.clone(),
                row.handler.clone(),
            ));
        }
        cx.end_turtle();
    }

    /// The event whose cross is at `at`: a click there takes its handler off.
    fn removed(&self, at: DVec2) -> Option<FlowViewAction> {
        let scene = self.scene()?;
        let (row, label, handler) = self.rows.iter().find(|(r, _, _)| r.contains(at))?;
        let cross = at.x >= row.pos.x + row.size.x - REMOVE_W;
        (cross && handler.is_some() && !label.starts_with("If "))
            .then(|| FlowViewAction::Edit(FlowEdit::Unwire(scene, label.clone())))
    }

    /// What a double click at `at` does: opens a handler, or makes one.
    fn opened(&self, at: DVec2) -> Option<FlowViewAction> {
        let scene = self.scene()?;
        let (_, label, handler) = self.rows.iter().find(|(r, _, _)| r.contains(at))?;
        match handler {
            Some(h) => Some(FlowViewAction::Open(scene, Some(h.clone()))),
            None if matches!(label.as_str(), "OnEnter" | "OnUpdate" | "OnExit") => {
                Some(FlowViewAction::Edit(FlowEdit::Wire(scene, label.clone())))
            }
            None => None,
        }
    }
}

impl Widget for CrawradFlowInspector {
    crate::crawrad_disabled!();

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.disabled {
            // Disabled, refuse input.
            return;
        }
        if !self.visible {
            // Invisible, skip event.
            return;
        }
        let actions = cx.capture_actions(|cx| self.view.handle_event(cx, event, scope));
        let mut said = self.asked(cx, &actions).map(FlowViewAction::Edit);
        let rows = self.view.view(id!(events_rows)).area();
        if let Hit::FingerDown(fe) = event.hits(cx, rows)
            && fe.is_primary_hit()
        {
            let open = || (fe.tap_count == 2).then(|| self.opened(fe.abs)).flatten();
            said = self.removed(fe.abs).or_else(open);
        }
        if let Some(action) = said {
            cx.widget_action(self.widget_uid(), &scope.path, action);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            // Invisible, skip draw.
            return DrawStep::done();
        }
        while self.view.draw_walk(cx, scope, walk).step().is_some() {}
        self.draw_rows(cx);
        DrawStep::done()
    }
}

impl CrawradFlowInspectorRef {
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.visible = visible;
            inner.redraw(cx);
        }
    }

    /// Shows what is selected in `picture`.
    #[note("flow-inspector-ref-set-picture")]
    pub fn set_picture(&self, cx: &mut Cx, picture: FlowPicture) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_picture(cx, picture);
        }
    }

    /// What was asked for here, as the canvas of the flow says it.
    #[note("flow-inspector-ref-action")]
    pub fn action(&self, actions: &Actions) -> FlowViewAction {
        let item = actions.find_widget_action(self.widget_uid());
        item.map_or(FlowViewAction::None, |item| item.cast())
    }
}

#[cfg(test)]
#[path = "test/flow_inspector/test.rs"]
mod tests;
