//! Interactive `.crawflow` diagram canvas. The Inspector of what it selects is
//! `flow_inspector`.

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
pub(crate) const ZOOM_MIN: f64 = 0.1;
pub(crate) const ZOOM_MAX: f64 = 4.0;
/// Around the flow when all of it is shown.
const FIT_MARGIN: f64 = 24.0;
/// The nearest two dots of the grid are drawn on the screen.
const GRID_MIN: f64 = 12.0;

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

    pub CrawradFlowView = <CrawradFlowViewBase> {
        width: Fill, height: Fill,
        flow: Down,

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

        bar = <View> {
            width: Fill, height: 30.0,
            flow: Right, align: { y: 0.5 }, spacing: 4.0,
            padding: { left: 8.0, right: 8.0 },
            show_bg: true,
            draw_bg: { color: #1f2229 }

            btn_add_scene = <FlowSmallButton> { text: "Add scene" }
            <View> { width: Fill, height: 1.0 }
            <Label> {
                draw_text: { color: #8d9093, text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } }
                text: "Zoom:"
            }
            btn_zoom_out = <FlowSmallButton> { text: "-" }
            btn_zoom_val = <FlowSmallButton> { text: "100%" }
            btn_zoom_in = <FlowSmallButton> { text: "+" }
            btn_zoom_fit = <FlowSmallButton> { text: "Fit" }
        }

        canvas_pane = <View> {
            width: Fill, height: Fill,
            clip_x: true, clip_y: true,
            show_bg: true,
            draw_bg: { color: #1b1d23 }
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
    /// The flow is drawn at another zoom.
    Zoomed,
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

/// Interactive flow diagram canvas, with its own zoom.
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
    /// How large the flow is drawn; the pan is in pixels of the screen.
    #[rust(1.0)]
    scale: f64,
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

/// The next of the designer's steps of zoom.
fn next_zoom(now: f64, nearer: bool) -> f64 {
    f64::from(crawrad_runtime::adjacent_zoom(now as f32, nearer))
}

fn draw_round(pill: &mut DrawSelo, cx: &mut Cx2d, at: DVec2, radius: f64) {
    pill.raio = (radius * 2.0) as f32;
    let (pos, size) = (at - dvec2(radius, radius), dvec2(radius, radius) * 2.0);
    pill.draw_abs(cx, Rect { pos, size });
}

/// The pan that keeps the point under `at` still when the zoom goes from `old` to `new`.
fn zoomed_pan(pan: DVec2, at: DVec2, old: f64, new: f64) -> DVec2 {
    (at + pan) / old * new - at
}

/// The zoom that shows `size` whole in `room`, never larger than its own size.
fn fit_zoom(size: DVec2, room: DVec2) -> f64 {
    let room = room - dvec2(FIT_MARGIN, FIT_MARGIN) * 2.0;
    (room.x / size.x.max(1.0))
        .min(room.y / size.y.max(1.0))
        .clamp(ZOOM_MIN, 1.0)
}

impl CrawradFlowView {
    /// Replaces the displayed [`FlowPicture`] and schedules a redraw.
    #[note("flow-view-set-picture")]
    pub fn set_picture(&mut self, cx: &mut Cx, picture: FlowPicture) {
        self.picture = picture;
        self.redraw(cx);
    }

    /// Draws the flow at `scale`, keeping what is under `at` where it is; with no
    /// point, what is in the middle.
    #[note("flow-view-set-zoom")]
    pub fn set_zoom(&mut self, cx: &mut Cx, scale: f64, at: Option<DVec2>) {
        let rect = self.view.view(id!(canvas_pane)).area().rect(cx);
        let at = at.unwrap_or(rect.pos + rect.size * 0.5) - rect.pos;
        let scale = scale.clamp(ZOOM_MIN, ZOOM_MAX);
        let pan = zoomed_pan(dvec2(self.pan_x, self.pan_y), at, self.scale, scale);
        self.scale = scale;
        self.pan_to(rect, pan);
        let said = format!("{:.0}%", scale * 100.0);
        self.view.button(id!(bar.btn_zoom_val)).set_text(cx, &said);
        let (uid, path) = (self.widget_uid(), HeapLiveIdPath::default());
        cx.widget_action(uid, &path, FlowViewAction::Zoomed);
        self.redraw(cx);
    }

    /// Shows the whole flow, never larger than it is.
    #[note("flow-view-zoom-to-fit")]
    pub fn zoom_to_fit(&mut self, cx: &mut Cx) {
        let rect = self.view.view(id!(canvas_pane)).area().rect(cx);
        let Some((left, top, right, bottom)) = self.picture.bounds() else {
            return;
        };
        let left = left - START_OFFSET_X - 20.0;
        if rect.size.x <= 0.0 || rect.size.y <= 0.0 {
            return;
        }
        let fit = fit_zoom(dvec2(right - left, bottom - top), rect.size);
        self.set_zoom(cx, fit, None);
        let middle = dvec2(left + right, top + bottom) * 0.5 * self.scale;
        self.pan_to(rect, middle - rect.size * 0.5);
    }

    fn pan_to(&mut self, rect: Rect, pan: DVec2) {
        let extent = self.picture.extent();
        let extent = (extent.0 * self.scale, extent.1 * self.scale);
        (self.pan_x, self.pan_y) = clamp_pan(pan.x, pan.y, extent, (rect.size.x, rect.size.y));
    }

    /// Where a point of the flow is on the screen.
    fn shown_at(&self, rect: Rect, x: f64, y: f64) -> DVec2 {
        rect.pos + dvec2(x, y) * self.scale - dvec2(self.pan_x, self.pan_y)
    }

    /// The point of the flow under a point of the screen.
    fn flow_at(&self, rect: Rect, at: DVec2) -> (f64, f64) {
        let p = (at - rect.pos + dvec2(self.pan_x, self.pan_y)) / self.scale;
        (p.x, p.y)
    }

    fn draw_canvas(&mut self, cx: &mut Cx2d, rect: Rect) {
        if rect.size.x <= 0.0 || rect.size.y <= 0.0 {
            return;
        }

        // 1. Dotted grid (#ffffff14 every 20 px)
        self.draw_dot.cor = vec4(0.204, 0.216, 0.251, 1.0); // #34373f
        let mut step = GRID_STEP * self.scale;
        while step < GRID_MIN {
            step *= 2.0;
        }
        let (first_x, first_y) = (
            step - self.pan_x.rem_euclid(step),
            step - self.pan_y.rem_euclid(step),
        );
        let (mut x, size) = (first_x % step, dvec2(2.0, 2.0));
        while x < rect.size.x {
            let mut y = first_y % step;
            while y < rect.size.y {
                let pos = rect.pos + dvec2(x, y);
                self.draw_dot.draw_abs(cx, Rect { pos, size });
                y += step;
            }
            x += step;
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
            let shown = Rect {
                pos: self.shown_at(rect, node.rect.x, node.rect.y),
                size: dvec2(node.rect.w, node.rect.h) * self.scale,
            };
            if !shown.intersects(rect) {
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
            self.draw_box.raio = (6.0 * self.scale) as f32;
            self.draw_box.draw_abs(cx, shown);
        }

        // 3. Start circle + node ports (after boxes, before pills)
        if let Some(start_node) = self.picture.nodes.iter().find(|n| n.start) {
            let cy = start_node.rect.y + start_node.rect.h * 0.5;
            let cx_circle = start_node.rect.x - START_OFFSET_X;

            // Start circle (#8a93a6, radius 6) + "Start" label below it
            let at = self.shown_at(rect, cx_circle, cy);
            self.draw_pill.fundo = vec4(0.541, 0.576, 0.651, 1.0);
            self.draw_pill.borda = vec4(0.541, 0.576, 0.651, 1.0);
            self.draw_pill.espessura = 1.0;
            draw_round(&mut self.draw_pill, cx, at, START_RADIUS * self.scale);
        }
        for (idx, node) in self.picture.nodes.iter().enumerate() {
            let (px, py) = node.port();
            let at = self.shown_at(rect, px, py);
            self.draw_pill.fundo = if self.picture.selected == Some(idx) {
                vec4(0.310, 0.765, 0.969, 1.0) // #4fc3f7
            } else {
                vec4(0.541, 0.576, 0.651, 1.0) // #8a93a6, like the Start dot
            };
            self.draw_pill.borda = vec4(0.541, 0.576, 0.651, 1.0);
            self.draw_pill.espessura = 1.0;
            draw_round(&mut self.draw_pill, cx, at, PORT_RADIUS * self.scale);
        }

        // 4. Label pills (on top of arrow lines)
        for (idx, arrow) in self.picture.arrows.iter().enumerate() {
            if arrow.label.is_empty() {
                continue;
            }
            let at = self.shown_at(rect, arrow.label_at.0, arrow.label_at.1);
            let size = dvec2(pill_width(&arrow.label), PILL_HEIGHT) * self.scale;
            self.draw_pill.fundo = vec4(0.169, 0.184, 0.220, 1.0); // #2b2f38
            self.draw_pill.borda = if self.picture.selected_arrow == Some(idx) {
                vec4(0.310, 0.765, 0.969, 1.0) // #4fc3f7
            } else {
                vec4(0.227, 0.247, 0.294, 1.0) // #3a3f4b
            };
            self.draw_pill.espessura = 1.0;
            self.draw_pill.raio = (8.0 * self.scale) as f32;
            let pos = at - size * 0.5;
            self.draw_pill.draw_abs(cx, Rect { pos, size });
        }
        // Texts last: Makepad appends an instance to the latest draw call of its
        // shader, so a text drawn before the pills would end up under them.
        self.draw_canvas_texts(cx, rect);
    }

    fn draw_canvas_texts(&mut self, cx: &mut Cx2d, rect: Rect) {
        let (scale, pan) = (self.scale, dvec2(self.pan_x, self.pan_y));
        let at = |x: f64, y: f64| rect.pos + dvec2(x, y) * scale - pan;
        self.draw_title.font_scale = scale as f32;
        self.draw_body.font_scale = scale as f32;
        self.draw_title.color = vec4(0.902, 0.902, 0.902, 1.0); // #e6e6e6
        self.draw_body.color = vec4(0.604, 0.627, 0.667, 1.0); // #9aa0aa
        for node in &self.picture.nodes {
            let (x, y) = (node.rect.x + 10.0, node.rect.y);
            self.draw_title.draw_abs(cx, at(x, y + 8.0), &node.title);
            for (li, line) in node.lines.iter().enumerate() {
                let ly = y + NODE_HEADER_H + NODE_BODY_PAD + (li as f64) * NODE_LINE_H;
                self.draw_body.draw_abs(cx, at(x, ly), line);
            }
        }
        if let Some(n) = self.picture.nodes.iter().find(|n| n.start) {
            let (x, y) = (n.rect.x - START_OFFSET_X - 14.0, n.rect.y + n.rect.h * 0.5);
            self.draw_body
                .draw_abs(cx, at(x, y + START_RADIUS + 4.0), "Start");
        }
        self.draw_body.color = vec4(0.788, 0.808, 0.847, 1.0); // #c9ced8
        for arrow in &self.picture.arrows {
            // The pill is wide enough for any letters; these are in its middle. The
            // layout does not count `font_scale`: it is already in the flow's own size.
            let text =
                (self.draw_body).layout(cx, 0.0, 0.0, None, false, Align::default(), &arrow.label);
            let text_w = f64::from(text.size_in_lpxs.width);
            let (x, y) = (arrow.label_at.0 - text_w * 0.5, arrow.label_at.1 - 6.5);
            self.draw_body.draw_abs(cx, at(x, y), &arrow.label);
        }
    }

    fn draw_polyline(&mut self, cx: &mut Cx2d, rect: Rect, points: &[(f64, f64)]) {
        for pair in points.windows(2) {
            let a = self.shown_at(rect, pair[0].0, pair[0].1);
            let b = self.shown_at(rect, pair[1].0, pair[1].1);
            let (min_x, min_y) = (a.x.min(b.x), a.y.min(b.y));
            let w = (b.x - a.x).abs().max(1.5);
            let h = (b.y - a.y).abs().max(1.5);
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
            let size = dvec2(ARROW_HEAD_SIZE, ARROW_HEAD_SIZE) * self.scale.max(0.5);
            let pos = self.shown_at(rect, last.0, last.1) - size * 0.5;
            self.draw_arrow.draw_abs(cx, Rect { pos, size });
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
        let bar = self.view.view(id!(bar));
        if bar.button(id!(btn_add_scene)).clicked(&child_actions) {
            let add = FlowViewAction::Edit(FlowEdit::AddScene);
            cx.widget_action(self.widget_uid(), &scope.path, add);
        }
        for (button, scale) in [
            (id!(btn_zoom_out), next_zoom(self.scale, false)),
            (id!(btn_zoom_val), 1.0),
            (id!(btn_zoom_in), next_zoom(self.scale, true)),
        ] {
            if bar.button(button).clicked(&child_actions) {
                self.set_zoom(cx, scale, None);
            }
        }
        if bar.button(id!(btn_zoom_fit)).clicked(&child_actions) {
            self.zoom_to_fit(cx);
        }

        let canvas_area = self.view.view(id!(canvas_pane)).area();
        let rect = canvas_area.rect(cx);
        match event.hits(cx, canvas_area) {
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                let (cx_pt, cy_pt) = self.flow_at(rect, fe.abs);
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
                let (cx_pt, cy_pt) = self.flow_at(rect, fe.abs);
                let hover = self.picture.node_at(cx_pt, cy_pt);
                if let Some(ref mut drag) = self.link_drag {
                    drag.pointer = (cx_pt, cy_pt);
                    drag.hover = hover;
                }
                self.redraw(cx);
            }
            Hit::FingerMove(fe) if self.node_drag.is_some() => {
                if let Some(ref mut drag) = self.node_drag {
                    let dx = (fe.abs.x - drag.start.x) / self.scale;
                    let dy = (fe.abs.y - drag.start.y) / self.scale;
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
                self.pan_to(rect, dvec2(self.pan_start.0 - dx, self.pan_start.1 - dy));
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
            Hit::FingerScroll(se) if se.modifiers.control => {
                let nearer = se.scroll.y < 0.0;
                self.set_zoom(cx, next_zoom(self.scale, nearer), Some(se.abs));
            }
            Hit::FingerScroll(se) => {
                let (dx, dy) = if se.modifiers.shift {
                    (se.scroll.y, 0.0)
                } else {
                    (se.scroll.x, se.scroll.y)
                };
                self.pan_to(rect, dvec2(self.pan_x + dx, self.pan_y + dy));
                self.redraw(cx);
            }
            _ => {}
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

    /// How large the flow is drawn, 1 being its own size.
    #[note("flow-view-ref-zoom")]
    pub fn zoom(&self) -> f64 {
        self.borrow().map_or(1.0, |inner| inner.scale)
    }

    /// Draws the flow at `scale`, or as large as shows all of it.
    #[note("flow-view-ref-set-zoom")]
    pub fn set_zoom(&self, cx: &mut Cx, scale: Option<f64>) {
        if let Some(mut inner) = self.borrow_mut() {
            match scale {
                Some(scale) => inner.set_zoom(cx, scale, None),
                None => inner.zoom_to_fit(cx),
            }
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
