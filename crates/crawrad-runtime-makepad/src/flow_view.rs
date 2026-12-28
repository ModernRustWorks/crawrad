//! Interactive `.crawflow` diagram canvas and scene events panel.

use crawrad_flow_view::{FlowEdit, FlowPicture, PORT_RADIUS, pill_width};
use crawrad_note::note;
use makepad_widgets::*;

use crate::canvas::{DrawCaixa, DrawDot, DrawRisca, DrawSelo, DrawSeta};

const GRID_STEP: f64 = 20.0;
const NODE_HEADER_H: f64 = 30.0;
const NODE_BODY_PAD: f64 = 8.0;
const NODE_LINE_H: f64 = 18.0;
const START_OFFSET_X: f64 = 40.0;
const START_RADIUS: f64 = 6.0;
const ARROW_HEAD_SIZE: f64 = 10.0;
const PILL_HEIGHT: f64 = 20.0;
const PAN_MARGIN: f64 = 80.0;
const EVENT_ROW_H: f64 = 26.0;
const EVENT_HANDLER_X: f64 = 110.0;

live_design! {
    link crawrad;
    use link::widgets::*;
    use link::theme::*;
    use crate::canvas::*;

    pub CrawradFlowViewBase = {{CrawradFlowView}} {}

    FlowSmallButton = <Button> {
        width: Fit, height: 24.0,
        padding: { left: 8.0, right: 8.0, top: 2.0, bottom: 2.0 },
        draw_bg: {
            color: #2b2d30, color_hover: #35373b, color_down: #3c3f41,
            border_color_1: #4a4d52, border_color_2: #4a4d52,
        }
        draw_text: { color: #dfe1e5, text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } }
        text: ""
    }

    FlowField = <TextInput> {
        width: Fill, height: 26.0,
        padding: { left: 6.0, right: 6.0, top: 4.0, bottom: 4.0 },
        draw_bg: {
            color: #1e2022,
            border_color_1: #3a3f4b,
            border_color_2: #4fc3f7,
            border_size: 1.0,
            border_radius: 1.0,
        }
        draw_text: {
            color: #e6e7e8,
            text_style: <THEME_FONT_BOLD> { font_size: 10.5 }
        }
    }

    pub CrawradFlowView = <CrawradFlowViewBase> {
        width: Fill, height: Fill,
        flow: Right,

        draw_dot: <DrawDot> {}
        draw_box: <DrawCaixa> {}
        draw_line: <DrawRisca> {}
        draw_arrow: <DrawSeta> {}
        draw_pill: <DrawSelo> {}
        draw_title: {
            color: #e6e6e6,
            text_style: <THEME_FONT_BOLD> { font_size: 10.0 }
        }
        draw_body: {
            color: #9aa0aa,
            text_style: <THEME_FONT_REGULAR> { font_size: 9.0 }
        }
        draw_handler: {
            color: #4fc3f7,
            text_style: <THEME_FONT_CODE> { font_size: 9.0 }
        }

        canvas_pane = <View> {
            width: Fill, height: Fill,
            clip_x: true, clip_y: true,
            show_bg: true,
            draw_bg: { color: #1b1d23 }
        }

        divider = <View> {
            width: 1.0, height: Fill,
            show_bg: true,
            draw_bg: { color: #2e323c }
        }

        events_col = <View> {
            width: 260.0, height: Fill,
            flow: Down,
            padding: 12.0,
            spacing: 8.0,
            show_bg: true,
            draw_bg: { color: #1f2229 }

            lbl_panel_title = <Label> {
                width: Fill, height: Fit,
                draw_text: {
                    color: #8d9093,
                    text_style: <THEME_FONT_REGULAR> { font_size: 8.5 }
                }
                text: ""
            }

            name_box = <View> {
                width: Fill, height: Fit,
                edt_scene_name = <FlowField> { empty_text: "Scene name" }
            }
            trigger_box = <View> {
                width: Fill, height: Fit, visible: false,
                edt_trigger = <FlowField> { empty_text: "Key Space · After 3 s · If handler" }
            }

            actions_row = <View> {
                width: Fill, height: Fit,
                flow: Right,
                spacing: 6.0,
                btn_add_scene = <FlowSmallButton> { text: "Add scene" }
                btn_make_start = <FlowSmallButton> { text: "Make start" }
                btn_delete_scene = <FlowSmallButton> { text: "Delete" }
            }

            events_rows = <View> { width: Fill, height: Fill }

            lbl_hint = <Label> {
                width: Fill, height: Fit,
                draw_text: {
                    color: #6e7684,
                    text_style: <THEME_FONT_REGULAR> { font_size: 8.5 }
                }
                text: "Drag from a scene's dot to another scene to connect them. Double-click an event to open its code — an empty one gets a handler first."
            }
        }
    }
}

/// User actions emitted by [`CrawradFlowView`].
#[note("flow-view-action")]
#[derive(Clone, Debug, PartialEq, DefaultNone)]
pub enum FlowViewAction {
    /// No action.
    None,
    /// Single click on a scene node: the widget already shows it selected.
    Selected(usize),
    /// Double click on a scene node (no handler) or on one of its events.
    Open(usize, Option<String>),
    /// Structural or layout edit requested from the canvas or side panel.
    Edit(FlowEdit),
}

#[derive(Clone, Copy, Debug)]
struct NodeDrag {
    index: usize,
    start: DVec2,
    orig: (f64, f64),
    moved: bool,
}

#[derive(Clone, Copy, Debug)]
struct LinkDrag {
    from: usize,
    pointer: (f64, f64),
    hover: Option<usize>,
}

/// Interactive flow diagram canvas and scene events column.
#[note("flow-view-widget")]
#[derive(Live, LiveHook, Widget)]
pub struct CrawradFlowView {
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
    draw_dot: DrawDot,
    #[live]
    draw_box: DrawCaixa,
    #[live]
    draw_line: DrawRisca,
    #[live]
    draw_arrow: DrawSeta,
    #[live]
    draw_pill: DrawSelo,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_body: DrawText,
    #[live]
    draw_handler: DrawText,
    #[rust]
    picture: FlowPicture,
    #[rust]
    pan_x: f64,
    #[rust]
    pan_y: f64,
    #[rust]
    dragging: bool,
    #[rust]
    drag_start: DVec2,
    #[rust]
    pan_start: (f64, f64),
    #[rust]
    node_drag: Option<NodeDrag>,
    #[rust]
    link_drag: Option<LinkDrag>,
    #[rust]
    /// The events column's rows as drawn: `(rect, label, handler)`.
    event_rows: Vec<(Rect, String, Option<String>)>,
}

/// Clamps canvas pan `(pan_x, pan_y)` so the picture never leaves the viewport.
#[note("flow-view-clamp-pan")]
pub fn clamp_pan(pan_x: f64, pan_y: f64, extent: (f64, f64), viewport: (f64, f64)) -> (f64, f64) {
    let min_x = -(viewport.0 - PAN_MARGIN).max(0.0);
    let max_x = (extent.0 - PAN_MARGIN).max(0.0);
    let min_y = -(viewport.1 - PAN_MARGIN).max(0.0);
    let max_y = (extent.1 - PAN_MARGIN).max(0.0);
    (
        pan_x.clamp(min_x.min(max_x), max_x.max(min_x)),
        pan_y.clamp(min_y.min(max_y), max_y.max(min_y)),
    )
}

impl CrawradFlowView {
    /// Replaces the displayed [`FlowPicture`] and schedules a redraw.
    #[note("flow-view-set-picture")]
    pub fn set_picture(&mut self, cx: &mut Cx, picture: FlowPicture) {
        self.picture = picture;
        let title = self.picture.panel_title();
        self.view
            .label(id!(events_col.lbl_panel_title))
            .set_text(cx, &title);
        let selected_node = self
            .picture
            .selected
            .and_then(|i| self.picture.nodes.get(i));
        let selected_arrow = self
            .picture
            .selected_arrow
            .and_then(|i| self.picture.arrows.get(i));
        if let Some(arrow) = selected_arrow {
            let label = arrow.label.clone();
            self.view
                .view(id!(events_col.name_box))
                .set_visible(cx, false);
            self.view
                .view(id!(events_col.trigger_box))
                .set_visible(cx, true);
            let trigger_input = self
                .view
                .text_input(id!(events_col.trigger_box.edt_trigger));
            trigger_input.set_text(cx, &label);
            self.view
                .button(id!(events_col.actions_row.btn_make_start))
                .apply_over(cx, live! { visible: false });
            self.view.label(id!(events_col.lbl_hint)).set_text(
                cx,
                "Key Space \u{00b7} After 3 s \u{00b7} If handler_name \u{2014} Enter applies.",
            );
        } else {
            let scene_name = selected_node.map_or("", |n| n.title.as_str());
            let name_input = self
                .view
                .text_input(id!(events_col.name_box.edt_scene_name));
            self.view
                .view(id!(events_col.name_box))
                .set_visible(cx, true);
            name_input.set_text(cx, scene_name);
            self.view
                .view(id!(events_col.trigger_box))
                .set_visible(cx, false);
            let can_make_start = selected_node.is_some_and(|n| !n.start);
            let start_color = if can_make_start {
                vec4(0.875, 0.882, 0.898, 1.0)
            } else {
                vec4(0.369, 0.392, 0.447, 1.0)
            };
            self.view
                .button(id!(events_col.actions_row.btn_make_start))
                .apply_over(
                    cx,
                    live! { visible: true, draw_text: { color: (start_color) } },
                );
            self.view.label(id!(events_col.lbl_hint)).set_text(
                cx,
                "Drag from a scene's dot to another scene to connect them. Double-click an event to open its code \u{2014} an empty one gets a handler first.",
            );
        }
        self.redraw(cx);
    }

    fn draw_canvas(&mut self, cx: &mut Cx2d, rect: Rect) {
        if rect.size.x <= 0.0 || rect.size.y <= 0.0 {
            return;
        }

        // 1. Dotted grid (#ffffff14 every 20 px)
        self.draw_dot.cor = vec4(0.204, 0.216, 0.251, 1.0); // #34373f
        let start_gx = (self.pan_x / GRID_STEP).floor() * GRID_STEP;
        let start_gy = (self.pan_y / GRID_STEP).floor() * GRID_STEP;
        let mut gx = start_gx;
        while gx - self.pan_x < rect.size.x {
            let sx = rect.pos.x + (gx - self.pan_x);
            if sx >= rect.pos.x && sx < rect.pos.x + rect.size.x {
                let mut gy = start_gy;
                while gy - self.pan_y < rect.size.y {
                    let sy = rect.pos.y + (gy - self.pan_y);
                    if sy >= rect.pos.y && sy < rect.pos.y + rect.size.y {
                        self.draw_dot.draw_abs(
                            cx,
                            Rect {
                                pos: dvec2(sx, sy),
                                size: dvec2(2.0, 2.0),
                            },
                        );
                    }
                    gy += GRID_STEP;
                }
            }
            gx += GRID_STEP;
        }

        // 2. Arrow lines BEFORE the boxes: a line that passes a box goes behind it.
        let normal_arrow = vec4(0.541, 0.576, 0.651, 1.0); // #8a93a6
        let active_arrow = vec4(0.310, 0.765, 0.969, 1.0); // #4fc3f7
        self.draw_line.cor = normal_arrow;
        self.draw_arrow.cor = normal_arrow;
        let arrows = std::mem::take(&mut self.picture.arrows);
        let sel_arrow = self.picture.selected_arrow;
        for (idx, arrow) in arrows.iter().enumerate() {
            if sel_arrow != Some(idx) {
                self.draw_polyline(cx, rect, &arrow.points);
            }
        }
        if let Some(sel) = sel_arrow
            && let Some(arrow) = arrows.get(sel)
        {
            self.draw_line.cor = active_arrow;
            self.draw_arrow.cor = active_arrow;
            self.draw_polyline(cx, rect, &arrow.points);
        }
        self.picture.arrows = arrows;
        self.draw_line.cor = normal_arrow;
        self.draw_arrow.cor = normal_arrow;
        if let Some(start) = self.picture.nodes.iter().find(|n| n.start) {
            let cy = start.rect.y + start.rect.h * 0.5;
            let from_x = start.rect.x - START_OFFSET_X + START_RADIUS;
            self.draw_polyline(cx, rect, &[(from_x, cy), (start.rect.x, cy)]);
        }
        if let Some(drag) = self.link_drag
            && let Some(from_node) = self.picture.nodes.get(drag.from)
        {
            self.draw_line.cor = active_arrow;
            self.draw_arrow.cor = active_arrow;
            self.draw_polyline(cx, rect, &[from_node.port(), drag.pointer]);
        }

        // Scene boxes
        for (idx, node) in self.picture.nodes.iter().enumerate() {
            let on_scene = self.picture.selected_arrow.is_none();
            let selected = (on_scene && self.picture.selected == Some(idx))
                || self.link_drag.is_some_and(|d| d.hover == Some(idx));
            let bx = rect.pos.x + node.rect.x - self.pan_x;
            let by = rect.pos.y + node.rect.y - self.pan_y;
            if bx + node.rect.w < rect.pos.x
                || bx > rect.pos.x + rect.size.x
                || by + node.rect.h < rect.pos.y
                || by > rect.pos.y + rect.size.y
            {
                continue;
            }
            self.draw_box.fundo = vec4(0.137, 0.149, 0.180, 1.0); // #23262e
            if selected {
                self.draw_box.borda = vec4(0.310, 0.765, 0.969, 1.0); // #4fc3f7
                self.draw_box.espessura = 2.0;
            } else {
                self.draw_box.borda = vec4(0.227, 0.247, 0.294, 1.0); // #3a3f4b
                self.draw_box.espessura = 1.0;
            }
            self.draw_box.raio = 6.0;
            self.draw_box.draw_abs(
                cx,
                Rect {
                    pos: dvec2(bx, by),
                    size: dvec2(node.rect.w, node.rect.h),
                },
            );
        }

        // 3. Start circle + node ports (after boxes, before pills)
        if let Some(start_node) = self.picture.nodes.iter().find(|n| n.start) {
            let cy = start_node.rect.y + start_node.rect.h * 0.5;
            let cx_circle = start_node.rect.x - START_OFFSET_X;

            // Start circle (#8a93a6, radius 6) + "Start" label below it
            let sx = rect.pos.x + cx_circle - self.pan_x;
            let sy = rect.pos.y + cy - self.pan_y;
            self.draw_pill.fundo = vec4(0.541, 0.576, 0.651, 1.0);
            self.draw_pill.borda = vec4(0.541, 0.576, 0.651, 1.0);
            self.draw_pill.espessura = 1.0;
            self.draw_pill.raio = (START_RADIUS * 2.0) as f32;
            self.draw_pill.draw_abs(
                cx,
                Rect {
                    pos: dvec2(sx - START_RADIUS, sy - START_RADIUS),
                    size: dvec2(START_RADIUS * 2.0, START_RADIUS * 2.0),
                },
            );
        }
        for (idx, node) in self.picture.nodes.iter().enumerate() {
            let (px, py) = node.port();
            let sx = rect.pos.x + px - self.pan_x;
            let sy = rect.pos.y + py - self.pan_y;
            self.draw_pill.fundo = if self.picture.selected == Some(idx) {
                vec4(0.310, 0.765, 0.969, 1.0) // #4fc3f7
            } else {
                vec4(0.541, 0.576, 0.651, 1.0) // #8a93a6, like the Start dot
            };
            self.draw_pill.borda = vec4(0.541, 0.576, 0.651, 1.0);
            self.draw_pill.espessura = 1.0;
            self.draw_pill.raio = (PORT_RADIUS * 2.0) as f32;
            self.draw_pill.draw_abs(
                cx,
                Rect {
                    pos: dvec2(sx - PORT_RADIUS, sy - PORT_RADIUS),
                    size: dvec2(PORT_RADIUS * 2.0, PORT_RADIUS * 2.0),
                },
            );
        }

        // 4. Label pills (on top of arrow lines)
        for (idx, arrow) in self.picture.arrows.iter().enumerate() {
            if arrow.label.is_empty() {
                continue;
            }
            let lx = rect.pos.x + arrow.label_at.0 - self.pan_x;
            let ly = rect.pos.y + arrow.label_at.1 - self.pan_y;
            let pill_w = pill_width(&arrow.label);
            self.draw_pill.fundo = vec4(0.169, 0.184, 0.220, 1.0); // #2b2f38
            self.draw_pill.borda = if self.picture.selected_arrow == Some(idx) {
                vec4(0.310, 0.765, 0.969, 1.0) // #4fc3f7
            } else {
                vec4(0.227, 0.247, 0.294, 1.0) // #3a3f4b
            };
            self.draw_pill.espessura = 1.0;
            self.draw_pill.raio = 8.0;
            self.draw_pill.draw_abs(
                cx,
                Rect {
                    pos: dvec2(lx - pill_w * 0.5, ly - PILL_HEIGHT * 0.5),
                    size: dvec2(pill_w, PILL_HEIGHT),
                },
            );
        }
        // Texts last: Makepad appends an instance to the latest draw call of its
        // shader, so a text drawn before the pills would end up under them.
        self.draw_canvas_texts(cx, rect);
    }

    fn draw_canvas_texts(&mut self, cx: &mut Cx2d, rect: Rect) {
        let at =
            |x: f64, y: f64, pan: (f64, f64)| dvec2(rect.pos.x + x - pan.0, rect.pos.y + y - pan.1);
        let pan = (self.pan_x, self.pan_y);
        self.draw_title.color = vec4(0.902, 0.902, 0.902, 1.0); // #e6e6e6
        self.draw_body.color = vec4(0.604, 0.627, 0.667, 1.0); // #9aa0aa
        for node in &self.picture.nodes {
            let (x, y) = (node.rect.x + 10.0, node.rect.y);
            self.draw_title
                .draw_abs(cx, at(x, y + 8.0, pan), &node.title);
            for (li, line) in node.lines.iter().enumerate() {
                let ly = y + NODE_HEADER_H + NODE_BODY_PAD + (li as f64) * NODE_LINE_H;
                self.draw_body.draw_abs(cx, at(x, ly, pan), line);
            }
        }
        if let Some(n) = self.picture.nodes.iter().find(|n| n.start) {
            let (x, y) = (n.rect.x - START_OFFSET_X - 14.0, n.rect.y + n.rect.h * 0.5);
            self.draw_body
                .draw_abs(cx, at(x, y + START_RADIUS + 4.0, pan), "Start");
        }
        self.draw_body.color = vec4(0.788, 0.808, 0.847, 1.0); // #c9ced8
        for arrow in &self.picture.arrows {
            // The pill is wide enough for any letters; these are in its middle.
            let text =
                (self.draw_body).layout(cx, 0.0, 0.0, None, false, Align::default(), &arrow.label);
            let text_w = f64::from(text.size_in_lpxs.width);
            let (x, y) = (arrow.label_at.0 - text_w * 0.5, arrow.label_at.1 - 6.5);
            self.draw_body.draw_abs(cx, at(x, y, pan), &arrow.label);
        }
    }

    /// The selected scene's events, drawn in the column under its title.
    fn draw_event_rows(&mut self, cx: &mut Cx2d) {
        self.event_rows.clear();
        if self.picture.selected_arrow.is_some() {
            return;
        }
        let area = self.view.view(id!(events_col.events_rows)).area().rect(cx);
        let rows = self.picture.events().to_vec();
        for (i, row) in rows.iter().enumerate() {
            let y = area.pos.y + (i as f64) * EVENT_ROW_H;
            self.draw_body.color = vec4(0.788, 0.808, 0.847, 1.0); // #c9ced8
            self.draw_body
                .draw_abs(cx, dvec2(area.pos.x, y + 5.0), &row.label);
            let x = area.pos.x + EVENT_HANDLER_X;
            match &row.handler {
                Some(h) => {
                    self.draw_handler.color = vec4(0.310, 0.765, 0.969, 1.0); // #4fc3f7
                    self.draw_handler.draw_abs(cx, dvec2(x, y + 5.0), h);
                }
                None => {
                    self.draw_handler.color = vec4(0.369, 0.392, 0.447, 1.0); // #5e6472
                    self.draw_handler
                        .draw_abs(cx, dvec2(x, y + 5.0), "\u{2014}");
                }
            }
            self.event_rows.push((
                Rect {
                    pos: dvec2(area.pos.x, y),
                    size: dvec2(area.size.x, EVENT_ROW_H),
                },
                row.label.clone(),
                row.handler.clone(),
            ));
        }
    }

    fn draw_polyline(&mut self, cx: &mut Cx2d, rect: Rect, points: &[(f64, f64)]) {
        for pair in points.windows(2) {
            let (x0, y0) = (
                rect.pos.x + pair[0].0 - self.pan_x,
                rect.pos.y + pair[0].1 - self.pan_y,
            );
            let (x1, y1) = (
                rect.pos.x + pair[1].0 - self.pan_x,
                rect.pos.y + pair[1].1 - self.pan_y,
            );
            let min_x = x0.min(x1);
            let min_y = y0.min(y1);
            let w = (x1 - x0).abs().max(1.5);
            let h = (y1 - y0).abs().max(1.5);
            self.draw_line.draw_abs(
                cx,
                Rect {
                    pos: dvec2(min_x, min_y),
                    size: dvec2(w, h),
                },
            );
        }
        if points.len() >= 2 {
            let prev = points[points.len() - 2];
            let last = points[points.len() - 1];
            let dx = last.0 - prev.0;
            let dy = last.1 - prev.1;
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            self.draw_arrow.direcao = vec2((dx / len) as f32, (dy / len) as f32);
            let lx = rect.pos.x + last.0 - self.pan_x;
            let ly = rect.pos.y + last.1 - self.pan_y;
            self.draw_arrow.draw_abs(
                cx,
                Rect {
                    pos: dvec2(lx - ARROW_HEAD_SIZE * 0.5, ly - ARROW_HEAD_SIZE * 0.5),
                    size: dvec2(ARROW_HEAD_SIZE, ARROW_HEAD_SIZE),
                },
            );
        }
    }
}

impl Widget for CrawradFlowView {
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
        let child_actions = cx.capture_actions(|cx| self.view.handle_event(cx, event, scope));
        if self
            .view
            .button(id!(events_col.actions_row.btn_add_scene))
            .clicked(&child_actions)
        {
            cx.widget_action(
                self.widget_uid(),
                &scope.path,
                FlowViewAction::Edit(FlowEdit::AddScene),
            );
        }
        if self
            .view
            .button(id!(events_col.actions_row.btn_make_start))
            .clicked(&child_actions)
            && let Some(sel) = self.picture.selected
            && !self.picture.nodes.get(sel).is_some_and(|n| n.start)
        {
            cx.widget_action(
                self.widget_uid(),
                &scope.path,
                FlowViewAction::Edit(FlowEdit::MakeStart(sel)),
            );
        }
        if self
            .view
            .button(id!(events_col.actions_row.btn_delete_scene))
            .clicked(&child_actions)
        {
            if let Some(i) = self.picture.selected_arrow {
                cx.widget_action(
                    self.widget_uid(),
                    &scope.path,
                    FlowViewAction::Edit(FlowEdit::Disconnect(i)),
                );
            } else if let Some(sel) = self.picture.selected {
                cx.widget_action(
                    self.widget_uid(),
                    &scope.path,
                    FlowViewAction::Edit(FlowEdit::Remove(sel)),
                );
            }
        }
        let name_input = self
            .view
            .text_input(id!(events_col.name_box.edt_scene_name));
        if name_input.returned(&child_actions).is_some()
            && let Some(sel) = self.picture.selected
            && let Some(node) = self.picture.nodes.get(sel)
        {
            let text = name_input.text();
            if text != node.title {
                cx.widget_action(
                    self.widget_uid(),
                    &scope.path,
                    FlowViewAction::Edit(FlowEdit::Rename(sel, text)),
                );
            }
        }
        let trigger_input = self
            .view
            .text_input(id!(events_col.trigger_box.edt_trigger));
        if trigger_input.returned(&child_actions).is_some()
            && let Some(i) = self.picture.selected_arrow
            && let Some(arrow) = self.picture.arrows.get(i)
        {
            let text = trigger_input.text();
            if text != arrow.label {
                cx.widget_action(
                    self.widget_uid(),
                    &scope.path,
                    FlowViewAction::Edit(FlowEdit::Retrigger(i, text)),
                );
            }
        }

        let canvas_area = self.view.view(id!(canvas_pane)).area();
        let rect = canvas_area.rect(cx);
        match event.hits(cx, canvas_area) {
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                let cx_pt = fe.abs.x - rect.pos.x + self.pan_x;
                let cy_pt = fe.abs.y - rect.pos.y + self.pan_y;
                if let Some(from) = self.picture.port_at(cx_pt, cy_pt) {
                    self.link_drag = Some(LinkDrag {
                        from,
                        pointer: (cx_pt, cy_pt),
                        hover: None,
                    });
                    self.redraw(cx);
                } else if let Some(idx) = self.picture.node_at(cx_pt, cy_pt) {
                    let action = if fe.tap_count == 2 {
                        self.node_drag = None;
                        FlowViewAction::Open(idx, None)
                    } else {
                        let orig = (
                            self.picture.nodes[idx].rect.x,
                            self.picture.nodes[idx].rect.y,
                        );
                        self.node_drag = Some(NodeDrag {
                            index: idx,
                            start: fe.abs,
                            orig,
                            moved: false,
                        });
                        let mut picture = std::mem::take(&mut self.picture);
                        picture.select(idx);
                        picture.selected_arrow = None;
                        self.set_picture(cx, picture);
                        FlowViewAction::Selected(idx)
                    };
                    cx.widget_action(self.widget_uid(), &scope.path, action);
                } else if let Some(i) = self.picture.arrow_at(cx_pt, cy_pt) {
                    cx.widget_action(
                        self.widget_uid(),
                        &scope.path,
                        FlowViewAction::Edit(FlowEdit::SelectTransition(i)),
                    );
                } else {
                    self.dragging = true;
                    self.drag_start = fe.abs;
                    self.pan_start = (self.pan_x, self.pan_y);
                }
            }
            Hit::FingerMove(fe) if self.link_drag.is_some() => {
                let cx_pt = fe.abs.x - rect.pos.x + self.pan_x;
                let cy_pt = fe.abs.y - rect.pos.y + self.pan_y;
                let hover = self.picture.node_at(cx_pt, cy_pt);
                if let Some(ref mut drag) = self.link_drag {
                    drag.pointer = (cx_pt, cy_pt);
                    drag.hover = hover;
                }
                self.redraw(cx);
            }
            Hit::FingerMove(fe) if self.node_drag.is_some() => {
                if let Some(ref mut drag) = self.node_drag {
                    let dx = fe.abs.x - drag.start.x;
                    let dy = fe.abs.y - drag.start.y;
                    if drag.moved || dx.hypot(dy) > 4.0 {
                        drag.moved = true;
                        let nx = (((drag.orig.0 + dx) / GRID_STEP).round() * GRID_STEP).max(0.0);
                        let ny = (((drag.orig.1 + dy) / GRID_STEP).round() * GRID_STEP).max(0.0);
                        if let Some(node) = self.picture.nodes.get_mut(drag.index) {
                            node.rect.x = nx;
                            node.rect.y = ny;
                        }
                        self.picture.route_arrows();
                        self.redraw(cx);
                    }
                }
            }
            Hit::FingerMove(fe) if self.dragging => {
                let dx = fe.abs.x - self.drag_start.x;
                let dy = fe.abs.y - self.drag_start.y;
                let (nx, ny) = clamp_pan(
                    self.pan_start.0 - dx,
                    self.pan_start.1 - dy,
                    self.picture.extent(),
                    (rect.size.x, rect.size.y),
                );
                self.pan_x = nx;
                self.pan_y = ny;
                self.redraw(cx);
            }
            Hit::FingerUp(_) => {
                self.dragging = false;
                if let Some(drag) = self.link_drag.take() {
                    if let Some(to) = drag.hover {
                        cx.widget_action(
                            self.widget_uid(),
                            &scope.path,
                            FlowViewAction::Edit(FlowEdit::Connect(drag.from, to)),
                        );
                    }
                    self.redraw(cx);
                }
                if let Some(drag) = self.node_drag.take()
                    && drag.moved
                    && let Some(node) = self.picture.nodes.get(drag.index)
                {
                    cx.widget_action(
                        self.widget_uid(),
                        &scope.path,
                        FlowViewAction::Edit(FlowEdit::Move(drag.index, node.rect.x, node.rect.y)),
                    );
                }
            }
            Hit::FingerScroll(se) => {
                let (dx, dy) = if se.modifiers.shift {
                    (se.scroll.y, 0.0)
                } else {
                    (se.scroll.x, se.scroll.y)
                };
                let (nx, ny) = clamp_pan(
                    self.pan_x + dx,
                    self.pan_y + dy,
                    self.picture.extent(),
                    (rect.size.x, rect.size.y),
                );
                self.pan_x = nx;
                self.pan_y = ny;
                self.redraw(cx);
            }
            _ => {}
        }

        let scene = self.picture.selected.unwrap_or_default();
        let column = self.view.view(id!(events_col)).area();
        if let Hit::FingerDown(fe) = event.hits(cx, column)
            && fe.is_primary_hit()
            && fe.tap_count == 2
            && let Some((_, label, handler)) =
                self.event_rows.iter().find(|(r, _, _)| r.contains(fe.abs))
        {
            let action = match handler {
                Some(h) => FlowViewAction::Open(scene, Some(h.clone())),
                None if matches!(label.as_str(), "OnEnter" | "OnUpdate" | "OnExit") => {
                    FlowViewAction::Edit(FlowEdit::Wire(scene, label.clone()))
                }
                None => FlowViewAction::None,
            };
            if action != FlowViewAction::None {
                cx.widget_action(self.widget_uid(), &scope.path, action);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            // Invisible, skip draw.
            return DrawStep::done();
        }
        while self.view.draw_walk(cx, scope, walk).step().is_some() {}
        let rect = self.view.view(id!(canvas_pane)).area().rect(cx);
        let clip = Layout {
            clip_x: true,
            clip_y: true,
            ..Layout::default()
        };
        cx.begin_turtle(Walk::abs_rect(rect), clip);
        self.draw_canvas(cx, rect);
        cx.end_turtle();
        self.draw_event_rows(cx);
        DrawStep::done()
    }
}

impl CrawradFlowViewRef {
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.visible = visible;
            inner.redraw(cx);
        }
    }

    /// Replaces the displayed [`FlowPicture`] and schedules a redraw.
    #[note("flow-view-ref-set-picture")]
    pub fn set_picture(&self, cx: &mut Cx, picture: FlowPicture) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_picture(cx, picture);
        }
    }

    /// Returns the scene index from a single-click selection action.
    #[note("flow-view-ref-selected")]
    pub fn selected(&self, actions: &Actions) -> Option<usize> {
        if let Some(item) = actions.find_widget_action(self.widget_uid())
            && let FlowViewAction::Selected(i) = item.cast()
        {
            return Some(i);
        }
        None
    }

    /// The scene, and the event handler if one was double-clicked, to open.
    #[note("flow-view-ref-open")]
    pub fn open(&self, actions: &Actions) -> Option<(usize, Option<String>)> {
        if let Some(item) = actions.find_widget_action(self.widget_uid())
            && let FlowViewAction::Open(i, h) = item.cast()
        {
            return Some((i, h));
        }
        None
    }

    /// Returns the flow edit intent emitted by a button, rename, or box drag.
    #[note("flow-view-ref-edit")]
    pub fn edit(&self, actions: &Actions) -> Option<FlowEdit> {
        if let Some(item) = actions.find_widget_action(self.widget_uid())
            && let FlowViewAction::Edit(e) = item.cast()
        {
            return Some(e);
        }
        None
    }
}

#[cfg(test)]
#[path = "test/flow_view/test.rs"]
mod tests;
