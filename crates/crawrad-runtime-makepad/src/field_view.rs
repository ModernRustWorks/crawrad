//! The field of a scene: its pieces as the game draws them, placed with the mouse.

use crawrad_flow_view::{FieldEdit, FieldPicture, FlowRect, Grab, PieceLook, dragged};
use crawrad_note::note;
use makepad_widgets::*;

use crate::canvas::{DrawCaixa, DrawDot};
use crate::canvas_pane::Pane;
use crate::designer::alcas::{EIXO_DAS_ALCAS, seta};
use crate::flow_view::next_zoom;
use crate::game::{DrawGameQuad, Entity, FIELD_HEIGHT, FIELD_WIDTH, Look};
use crate::game::{paint_entities, parse_hex_color};

const FIELD: (f64, f64) = (FIELD_WIDTH, FIELD_HEIGHT);
/// What a piece placed with the mouse is put on.
const GRID_STEP: f64 = 10.0;
/// Between two dots that are drawn.
const DOTS_STEP: f64 = 20.0;
/// How far the mouse goes before a click is a drag, in pixels of the screen.
const DRAG_FROM: f64 = 4.0;

live_design! {
    link crawrad;
    use link::widgets::*;
    use link::theme::*;
    use crate::canvas::*;
    use crate::game::*;

    pub CrawradFieldViewBase = {{CrawradFieldView}} {}

    pub FlowSmallButton = <Button> {
        width: Fit, height: 24.0,
        padding: { left: 8.0, right: 8.0, top: 2.0, bottom: 2.0 },
        draw_bg: {
            color: #2b2d30, color_hover: #35373b, color_down: #3c3f41,
            border_color_1: #4a4d52, border_color_2: #4a4d52,
        }
        draw_text: { color: #dfe1e5, text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } }
        text: ""
    }

    pub CrawradFieldView = <CrawradFieldViewBase> {
        width: Fill, height: Fill,
        flow: Down,

        draw_dot: <DrawDot> {}
        draw_box: <DrawCaixa> {}
        draw_quad: { color: #ffffffff }
        draw_letters: {
            color: #ffffffff,
            text_style: <THEME_FONT_REGULAR> { font_size: 24.0 }
        }

        bar = <View> {
            width: Fill, height: 30.0,
            flow: Right, align: { y: 0.5 }, spacing: 4.0,
            padding: { left: 8.0, right: 8.0 },
            show_bg: true,
            draw_bg: { color: #1f2229 }

            btn_flow = <FlowSmallButton> { text: "Flow" }
            path = <Label> {
                draw_text: { color: #dfe1e5, text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } }
                text: ""
            }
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

/// What the person did on a [`CrawradFieldView`].
#[note("field-view-action")]
#[derive(Clone, Debug, PartialEq, DefaultNone)]
pub enum FieldViewAction {
    /// No action.
    None,
    /// A change to the scene, or to what is selected in it.
    Edit(FieldEdit),
    /// The field is drawn at another zoom.
    Zoomed,
}

/// What the mouse is doing since it went down.
#[derive(Clone, Copy, Debug)]
enum Hold {
    Piece {
        index: usize,
        grab: Grab,
        from: FlowRect,
        moved: bool,
    },
    Pan(DVec2),
}

/// The open scene of a game, 800 by 600, with its own zoom.
#[note("field-view-widget")]
#[derive(Live, LiveHook, Widget)]
pub struct CrawradFieldView {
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
    draw_quad: DrawGameQuad,
    #[live]
    draw_letters: DrawText,
    #[rust]
    picture: FieldPicture,
    #[rust]
    pane: Pane,
    /// The scene was opened and not drawn yet: it is shown whole.
    #[rust]
    to_fit: bool,
    /// The bar was drawn before the scene was fitted, and says the old zoom.
    #[rust]
    late: NextFrame,
    #[rust]
    hold: Option<(DVec2, Hold)>,
}

/// The pieces as entities of a game.
fn entities(picture: &FieldPicture) -> Vec<Entity> {
    let pieces = picture.pieces.iter().map(|p| {
        let look = match &p.look {
            PieceLook::Box { color } => Look::Box(parse_hex_color(color)),
            PieceLook::Text { text, size, color } => Look::Text {
                text: text.clone(),
                size: *size,
                color: parse_hex_color(color),
            },
        };
        let FlowRect { x, y, w, h } = p.rect;
        Entity {
            x,
            y,
            w,
            h,
            visible: true,
            look,
        }
    });
    pieces.collect()
}

/// The handle of `piece`, already in pixels of the screen, under `at`.
fn handle_at(piece: Rect, at: DVec2) -> Option<usize> {
    let half = f64::from(crawrad_runtime::HANDLE_TARGET) / 2.0;
    let on = |p: &DVec2| (at.x - p.x).abs() <= half && (at.y - p.y).abs() <= half;
    handles(piece).iter().position(on)
}

fn handles(piece: Rect) -> [DVec2; 8] {
    let (p, s) = (piece.pos, piece.size);
    let all = crawrad_runtime::handles(p.x as f32, p.y as f32, s.x as f32, s.y as f32);
    all.map(|(x, y)| dvec2(f64::from(x), f64::from(y)))
}

impl CrawradFieldView {
    /// Shows `picture`; another scene than the one before is shown whole.
    #[note("field-view-set-picture")]
    pub fn set_picture(&mut self, cx: &mut Cx, picture: FieldPicture) {
        if picture.scene != self.picture.scene {
            // The same scene comes back while the mouse still holds a piece of it.
            (self.to_fit, self.hold) = (true, None);
        }
        let said = format!("\u{203a}  {}", picture.scene);
        self.view.label(id!(bar.path)).set_text(cx, &said);
        self.picture = picture;
        self.redraw(cx);
    }

    fn room(&self, cx: &Cx) -> Rect {
        self.view.view(id!(canvas_pane)).area().rect(cx)
    }

    /// Draws at `scale`, or as large as shows the whole field when `None`.
    fn set_zoom(&mut self, cx: &mut Cx, scale: Option<f64>, at: Option<DVec2>) {
        let room = self.room(cx);
        match scale {
            Some(scale) => self.pane.scale_to(room, scale, at, FIELD),
            None if room.size.x <= 0.0 || room.size.y <= 0.0 => return,
            None => {
                let to = dvec2(FIELD.0, FIELD.1);
                self.pane.fit(room, dvec2(0.0, 0.0), to, FIELD);
            }
        }
        self.late = cx.new_next_frame();
        let said = format!("{:.0}%", self.pane.scale * 100.0);
        self.view.button(id!(bar.btn_zoom_val)).set_text(cx, &said);
        self.say(cx, FieldViewAction::Zoomed);
        self.redraw(cx);
    }

    fn say(&self, cx: &mut Cx, action: FieldViewAction) {
        cx.widget_action(self.widget_uid(), &HeapLiveIdPath::default(), action);
    }

    fn shown(&self, room: Rect, r: FlowRect) -> Rect {
        Rect {
            pos: self.pane.shown_at(room, r.x, r.y),
            size: dvec2(r.w, r.h) * self.pane.scale,
        }
    }

    fn draw_field(&mut self, cx: &mut Cx2d, room: Rect) {
        let field = Rect {
            pos: self.pane.shown_at(room, 0.0, 0.0),
            size: dvec2(FIELD.0, FIELD.1) * self.pane.scale,
        };
        self.draw_box.raio = 0.0;
        self.draw_box.espessura = 1.0;
        self.draw_box.fundo = vec4(0.043, 0.051, 0.071, 1.0); // #0b0d12, as in the game
        self.draw_box.borda = vec4(0.290, 0.302, 0.322, 1.0); // #4a4d52
        self.draw_box.draw_abs(cx, field);

        self.draw_dot.cor = vec4(0.204, 0.216, 0.251, 1.0); // #34373f
        let size = dvec2(2.0, 2.0);
        for pos in self.pane.dots(room, DOTS_STEP) {
            if field.contains(pos) {
                self.draw_dot.draw_abs(cx, Rect { pos, size });
            }
        }

        // What leaves the field is not seen in the game, so it is not seen here.
        let clip = Layout {
            clip_x: true,
            clip_y: true,
            ..Layout::default()
        };
        cx.begin_turtle(Walk::abs_rect(field), clip);
        let brushes = (&mut self.draw_quad, &mut self.draw_letters);
        let pieces = entities(&self.picture);
        paint_entities(cx, brushes, &pieces, field.pos, self.pane.scale);
        cx.end_turtle();

        if let Some(rect) = self.picture.selected_rect() {
            let piece = self.shown(room, rect);
            self.draw_box.fundo = vec4(0.0, 0.0, 0.0, 0.0);
            self.draw_box.borda = vec4(0.310, 0.765, 0.969, 1.0); // #4fc3f7
            self.draw_box.draw_abs(cx, piece);
            self.draw_box.fundo = self.draw_box.borda;
            let side = f64::from(crawrad_runtime::HANDLE_SIDE);
            let size = dvec2(side, side);
            for at in handles(piece) {
                let pos = at - size * 0.5;
                self.draw_box.draw_abs(cx, Rect { pos, size });
            }
        }
    }

    /// What is under the mouse: a handle of the selected piece, a piece, or nothing.
    fn under(&self, room: Rect, at: DVec2) -> Option<(usize, Grab)> {
        let held = self.picture.selected.zip(self.picture.selected_rect());
        if let Some((index, rect)) = held
            && let Some(handle) = handle_at(self.shown(room, rect), at)
        {
            return Some((index, Grab::Handle(handle)));
        }
        let (x, y) = self.pane.point_at(room, at);
        Some((self.picture.piece_at(x, y)?, Grab::Whole))
    }

    /// Delete, Escape (out of the piece, then out of the scene) and the arrows, which are
    /// the Designer's: on the grid, with Ctrl by one, with Shift the size.
    fn key(&self, code: KeyCode, keys: &KeyModifiers) -> Option<FieldEdit> {
        let piece = self.picture.selected.zip(self.picture.selected_rect());
        if code == KeyCode::Escape {
            return Some(match piece {
                Some(_) => FieldEdit::Select(None),
                None => FieldEdit::Close,
            });
        }
        let (index, mut rect) = piece?;
        let step = if keys.control { 1.0 } else { GRID_STEP };
        let (dx, dy) = match code {
            KeyCode::Delete => return Some(FieldEdit::Remove(index)),
            KeyCode::ArrowLeft => (-step, 0.0),
            KeyCode::ArrowRight => (step, 0.0),
            KeyCode::ArrowUp => (0.0, -step),
            KeyCode::ArrowDown => (0.0, step),
            _ => return None,
        };
        if keys.shift {
            (rect.w, rect.h) = ((rect.w + dx).max(1.0), (rect.h + dy).max(1.0));
        } else {
            (rect.x, rect.y) = (rect.x + dx, rect.y + dy);
        }
        Some(FieldEdit::Shape(index, rect))
    }

    /// Puts the piece in hand with its corner at `at`, on the grid.
    fn place(&mut self, cx: &mut Cx, room: Rect, at: DVec2) {
        cx.set_key_focus(self.view.view(id!(canvas_pane)).area());
        let (x, y) = self.pane.point_at(room, at);
        let inside = (0.0..FIELD.0).contains(&x) && (0.0..FIELD.1).contains(&y);
        if inside && let Some(kind) = self.picture.placing.take() {
            let on_grid = |v: f64| (v / GRID_STEP).floor() * GRID_STEP;
            let add = FieldEdit::Add(kind, on_grid(x), on_grid(y));
            self.say(cx, FieldViewAction::Edit(add));
        }
    }

    fn mouse_down(&mut self, cx: &mut Cx, room: Rect, at: DVec2) {
        cx.set_key_focus(self.view.view(id!(canvas_pane)).area());
        if self.picture.placing.is_some() {
            return self.place(cx, room, at);
        }
        let under = self.under(room, at);
        let piece = under.map(|(index, _)| index);
        self.hold = Some((
            at,
            match under {
                Some((index, grab)) => Hold::Piece {
                    index,
                    grab,
                    from: self.picture.pieces[index].rect,
                    moved: false,
                },
                None => Hold::Pan(self.pane.pan),
            },
        ));
        if self.picture.selected != piece {
            self.picture.selected = piece;
            self.say(cx, FieldViewAction::Edit(FieldEdit::Select(piece)));
        }
        self.redraw(cx);
    }

    fn mouse_move(&mut self, cx: &mut Cx, room: Rect, at: DVec2, free: bool) {
        let Some((start, hold)) = &mut self.hold else {
            return;
        };
        let by = at - *start;
        match hold {
            Hold::Pan(pan) => self.pane.pan_to(room, *pan - by, FIELD),
            Hold::Piece {
                index,
                grab,
                from,
                moved,
            } => {
                *moved |= by.length() > DRAG_FROM;
                if *moved && let Some(piece) = self.picture.pieces.get_mut(*index) {
                    let by = by / self.pane.scale;
                    let step = if free { 0.0 } else { GRID_STEP };
                    piece.rect = dragged(*from, *grab, (by.x, by.y), step);
                }
            }
        }
        self.redraw(cx);
    }

    fn mouse_up(&mut self, cx: &mut Cx) {
        if let Some((_, Hold::Piece { index, from, .. })) = self.hold.take()
            && let Some(piece) = self.picture.pieces.get(index)
            && piece.rect != from
        {
            let edit = FieldEdit::Shape(index, piece.rect);
            self.say(cx, FieldViewAction::Edit(edit));
        }
    }
}

impl Widget for CrawradFieldView {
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
        if self.late.is_event(event).is_some() {
            self.redraw(cx);
        }
        let bar = self.view.view(id!(bar));
        if bar.button(id!(btn_flow)).clicked(&child_actions) {
            self.say(cx, FieldViewAction::Edit(FieldEdit::Close));
        }
        let now = self.pane.scale;
        for (button, scale) in [
            (id!(btn_zoom_out), Some(next_zoom(now, false))),
            (id!(btn_zoom_val), Some(1.0)),
            (id!(btn_zoom_in), Some(next_zoom(now, true))),
            (id!(btn_zoom_fit), None),
        ] {
            if bar.button(button).clicked(&child_actions) {
                self.set_zoom(cx, scale, None);
            }
        }
        let room = self.room(cx);
        match event.drag_hits(cx, self.view.view(id!(canvas_pane)).area()) {
            DragHit::Drag(f) if self.picture.placing.is_some() => {
                if let Ok(mut answer) = f.response.lock() {
                    *answer = DragResponse::Copy;
                }
            }
            DragHit::Drop(f) => self.place(cx, room, f.abs),
            _ => {}
        }
        match event.hits(cx, self.view.view(id!(canvas_pane)).area()) {
            Hit::FingerDown(fe) if fe.is_primary_hit() => self.mouse_down(cx, room, fe.abs),
            Hit::FingerMove(fe) => self.mouse_move(cx, room, fe.abs, fe.modifiers.alt),
            Hit::FingerUp(_) => self.mouse_up(cx),
            Hit::KeyDown(ke) => {
                if let Some(edit) = self.key(ke.key_code, &ke.modifiers) {
                    self.say(cx, FieldViewAction::Edit(edit));
                }
            }
            Hit::FingerHoverIn(fe) | Hit::FingerHoverOver(fe) => {
                cx.set_cursor(match self.under(room, fe.abs) {
                    _ if self.picture.placing.is_some() => MouseCursor::Crosshair,
                    Some((_, Grab::Handle(i))) => seta(EIXO_DAS_ALCAS[i]),
                    Some(_) => MouseCursor::Move,
                    None => MouseCursor::Default,
                });
            }
            Hit::FingerScroll(se) if se.modifiers.control => {
                let nearer = se.scroll.y < 0.0;
                self.set_zoom(cx, Some(next_zoom(now, nearer)), Some(se.abs));
            }
            Hit::FingerScroll(se) => {
                let by = match se.modifiers.shift {
                    true => dvec2(se.scroll.y, 0.0),
                    false => se.scroll,
                };
                self.pane.pan_to(room, self.pane.pan + by, FIELD);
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
        let room = self.room(cx);
        if std::mem::take(&mut self.to_fit) {
            self.set_zoom(cx, None, None);
        }
        let clip = Layout {
            clip_x: true,
            clip_y: true,
            ..Layout::default()
        };
        cx.begin_turtle(Walk::abs_rect(room), clip);
        self.draw_field(cx, room);
        cx.end_turtle();
        DrawStep::done()
    }
}

impl CrawradFieldViewRef {
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.visible = visible;
            inner.redraw(cx);
        }
    }

    /// Shows the open scene.
    #[note("field-view-ref-set-picture")]
    pub fn set_picture(&self, cx: &mut Cx, picture: FieldPicture) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_picture(cx, picture);
        }
    }

    /// How large the field is drawn, 1 being its own size.
    #[note("field-view-ref-zoom")]
    pub fn zoom(&self) -> f64 {
        self.borrow().map_or(1.0, |inner| inner.pane.scale)
    }

    /// Draws the field at `scale`, or as large as shows all of it.
    #[note("field-view-ref-set-zoom")]
    pub fn set_zoom(&self, cx: &mut Cx, scale: Option<f64>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_zoom(cx, scale, None);
        }
    }

    /// What the person asked of the scene.
    #[note("field-view-ref-edit")]
    pub fn edit(&self, actions: &Actions) -> Option<FieldEdit> {
        let item = actions.find_widget_action(self.widget_uid())?;
        match item.cast() {
            FieldViewAction::Edit(edit) => Some(edit),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "test/field_view/test.rs"]
mod tests;
