//! **Game playfield widget and frame/input runtime** for `.crawflow` games.

use crawrad_note::note;
use makepad_widgets::makepad_platform::event::{TouchPoint, TouchState};
use makepad_widgets::*;

/// The colour type of `Look` and `Sketch`, so a game needs only `game::*`.
pub use makepad_widgets::Vec4;

use crate::game_sound::Speaker;
pub use crate::game_sound::{Sound, Tone, Wave};

/// Logical playfield width in pixels.
#[note("game-field-width")]
pub const FIELD_WIDTH: f64 = 800.0;

/// Logical playfield height in pixels.
#[note("game-field-height")]
pub const FIELD_HEIGHT: f64 = 600.0;

const KEY_COUNT: usize = 11;
const DRAG_SLOP: f64 = 8.0;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;

    pub DrawGameQuad = {{DrawGameQuad}} {
        fn pixel(self) -> vec4 {
            let p = self.pos * self.rect_size;
            let e0 = self.c1 - self.c0;
            let e1 = self.c2 - self.c1;
            let e2 = self.c3 - self.c2;
            let e3 = self.c0 - self.c3;
            let v0 = p - self.c0;
            let v1 = p - self.c1;
            let v2 = p - self.c2;
            let v3 = p - self.c3;
            let d0 = (e0.x * v0.y - e0.y * v0.x) / max(length(e0), 0.0001);
            let d1 = (e1.x * v1.y - e1.y * v1.x) / max(length(e1), 0.0001);
            let d2 = (e2.x * v2.y - e2.y * v2.x) / max(length(e2), 0.0001);
            let d3 = (e3.x * v3.y - e3.y * v3.x) / max(length(e3), 0.0001);
            // A triangle is a quad with two equal corners: that edge has no
            // side, so it must not limit the distance (it read as half-opaque).
            let k0 = step(length(e0), 0.001) * 100000.0;
            let k1 = step(length(e1), 0.001) * 100000.0;
            let k2 = step(length(e2), 0.001) * 100000.0;
            let k3 = step(length(e3), 0.001) * 100000.0;
            let pos_d = min(min(d0 + k0, d1 + k1), min(d2 + k2, d3 + k3));
            let neg_d = min(min(k0 - d0, k1 - d1), min(k2 - d2, k3 - d3));
            let sd = max(pos_d, neg_d);
            let alpha = clamp(sd + 0.5, 0.0, 1.0);
            let a = self.color.w * alpha;
            return vec4(self.color.x * a, self.color.y * a, self.color.z * a, a);
        }
    }

    pub GameViewBase = {{GameView}} {}

    pub GameView = <GameViewBase> {
        width: Fill,
        height: Fill,
        show_bg: true,
        draw_bg: { color: #0b0d12ff }
        draw_quad: { color: #ffffffff }
        draw_text: {
            color: #ffffffff,
            text_style: <THEME_FONT_REGULAR> { font_size: 24.0 }
        }
    }
}

/// GPU shader that draws an anti-aliased convex quad from four corner offsets.
#[note("game-draw-quad")]
#[derive(Live, LiveHook, LiveRegister)]
#[repr(C)]
pub struct DrawGameQuad {
    #[deref]
    pub draw_super: DrawQuad,
    #[live]
    pub color: Vec4,
    #[live]
    pub c0: Vec2,
    #[live]
    pub c1: Vec2,
    #[live]
    pub c2: Vec2,
    #[live]
    pub c3: Vec2,
}

/// Visual appearance of a game entity.
#[note("game-look")]
#[derive(Clone, Debug, PartialEq)]
pub enum Look {
    /// Solid colored rectangle.
    Box(Vec4),
    /// Solid colored convex quad with corners in logical playfield coordinates.
    Quad {
        corners: [(f64, f64); 4],
        color: Vec4,
    },
    /// Text label with font size and color.
    Text {
        text: String,
        size: f64,
        color: Vec4,
    },
    /// Text label with `align` of its width before the `x` of its entity.
    AlignedText {
        text: String,
        size: f64,
        color: Vec4,
        align: f64,
    },
}

/// A runtime entity drawn on the 800x600 logical playfield.
#[note("game-runtime-entity")]
#[derive(Clone, Debug, PartialEq)]
pub struct Entity {
    /// Left edge X in logical pixels.
    pub x: f64,
    /// Top edge Y in logical pixels.
    pub y: f64,
    /// Width in logical pixels.
    pub w: f64,
    /// Height in logical pixels.
    pub h: f64,
    /// Whether the entity is drawn and participates in collisions.
    pub visible: bool,
    /// Visual appearance.
    pub look: Look,
}

impl Entity {
    /// Writes `to` in an entity that is a text; any other stays as it is.
    #[note("game-entity-set-text")]
    pub fn set_text(&mut self, to: impl Into<String>) {
        if let Look::Text { text, .. } | Look::AlignedText { text, .. } = &mut self.look {
            *text = to.into();
        }
    }

    /// Returns `true` when both entities are visible and their AABBs overlap.
    #[note("game-entity-overlaps")]
    pub fn overlaps(&self, other: &Entity) -> bool {
        self.visible
            && other.visible
            && self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }

    /// Returns the center `(x, y)` of this entity in logical pixels.
    #[note("game-entity-center")]
    pub fn center(&self) -> (f64, f64) {
        (self.x + self.w * 0.5, self.y + self.h * 0.5)
    }

    /// Creates a visible quad entity whose bounding box encloses `corners`.
    #[note("game-entity-quad")]
    pub fn quad(corners: [(f64, f64); 4], color: Vec4) -> Entity {
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for (px, py) in corners {
            min_x = min_x.min(px);
            min_y = min_y.min(py);
            max_x = max_x.max(px);
            max_y = max_y.max(py);
        }
        Entity {
            x: min_x,
            y: min_y,
            w: (max_x - min_x).max(0.0),
            h: (max_y - min_y).max(0.0),
            visible: true,
            look: Look::Quad { corners, color },
        }
    }

    /// Creates a visible solid-colored rectangle entity.
    #[note("game-entity-rect")]
    pub fn rect(x: f64, y: f64, w: f64, h: f64, color: Vec4) -> Entity {
        Entity {
            x,
            y,
            w,
            h,
            visible: true,
            look: Look::Box(color),
        }
    }
}

/// Per-frame transient shapes drawn behind declared scene entities.
#[note("game-sketch")]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sketch {
    shapes: Vec<Entity>,
}

impl Sketch {
    /// Removes all shapes queued for the current frame.
    #[note("game-sketch-clear")]
    pub fn clear(&mut self) {
        self.shapes.clear();
    }

    /// Appends a convex quad shape to the frame sketch.
    #[note("game-sketch-quad")]
    pub fn quad(&mut self, corners: [(f64, f64); 4], color: Vec4) {
        self.shapes.push(Entity::quad(corners, color));
    }

    /// Appends a solid rectangle shape to the frame sketch.
    #[note("game-sketch-rect")]
    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, color: Vec4) {
        self.shapes.push(Entity::rect(x, y, w, h, color));
    }

    /// Appends a text label shape to the frame sketch.
    #[note("game-sketch-text")]
    pub fn text(&mut self, x: f64, y: f64, text: impl Into<String>, size: f64, color: Vec4) {
        self.shapes.push(Entity {
            x,
            y,
            w: 0.0,
            h: 0.0,
            visible: true,
            look: Look::Text {
                text: text.into(),
                size,
                color,
            },
        });
    }

    /// Appends a text label whose middle, or end, is at `x`.
    ///
    /// `align` is how much of its width goes before `x`: 0.5 is its middle and 1.0 its end.
    #[note("game-sketch-text-aligned")]
    pub fn text_aligned(
        &mut self,
        (x, y): (f64, f64),
        align: f64,
        text: impl Into<String>,
        size: f64,
        color: Vec4,
    ) {
        self.shapes.push(Entity {
            x,
            y,
            w: 0.0,
            h: 0.0,
            visible: true,
            look: Look::AlignedText {
                text: text.into(),
                size,
                color,
                align,
            },
        });
    }

    /// Returns the queued shapes in draw order from back to front.
    #[note("game-sketch-shapes")]
    pub fn shapes(&self) -> &[Entity] {
        &self.shapes
    }
}

/// Closed set of input keys tracked by [`GameView`].
#[note("game-runtime-key")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Space,
    Enter,
    Escape,
    Up,
    Down,
    Left,
    Right,
    W,
    S,
    A,
    D,
}

impl Key {
    const fn index(self) -> usize {
        match self {
            Self::Space => 0,
            Self::Enter => 1,
            Self::Escape => 2,
            Self::Up => 3,
            Self::Down => 4,
            Self::Left => 5,
            Self::Right => 6,
            Self::W => 7,
            Self::S => 8,
            Self::A => 9,
            Self::D => 10,
        }
    }
}

/// Per-frame timing and input state passed to game handlers.
#[note("game-ctx")]
#[derive(Clone, Debug, PartialEq)]
pub struct Ctx {
    /// Elapsed time since the previous frame, in seconds.
    pub dt: f64,
    /// Logical playfield width (`800.0`).
    pub width: f64,
    /// Logical playfield height (`600.0`).
    pub height: f64,
    pressed: [bool; KEY_COUNT],
    down: [bool; KEY_COUNT],
}

impl Ctx {
    /// Returns `true` on the frame `key` was pressed (or tapped).
    #[note("game-ctx-pressed")]
    pub fn pressed(&self, key: Key) -> bool {
        self.pressed[key.index()]
    }

    /// Returns `true` while `key` is held down.
    #[note("game-ctx-down")]
    pub fn down(&self, key: Key) -> bool {
        self.down[key.index()]
    }

    /// Creates a deterministic 60 FPS [`Ctx`] with no keys pressed, for tests.
    #[note("game-ctx-test")]
    pub fn test() -> Self {
        Self {
            dt: 1.0 / 60.0,
            width: FIELD_WIDTH,
            height: FIELD_HEIGHT,
            pressed: [false; KEY_COUNT],
            down: [false; KEY_COUNT],
        }
    }

    /// Creates a deterministic [`Ctx`] with `key` both pressed and down, for tests.
    #[note("game-ctx-test-with-key")]
    pub fn test_with_key(key: Key) -> Self {
        Self::test().with_key(key)
    }

    /// The same frame with `key` pressed and down too, for tests that use several.
    #[note("game-ctx-with-key")]
    pub fn with_key(mut self, key: Key) -> Self {
        self.pressed[key.index()] = true;
        self.down[key.index()] = true;
        self
    }
}

/// Parses a `#rrggbb` (or `#rrggbbaa`) hex string into a Makepad [`Vec4`].
#[note("game-parse-hex-color")]
pub fn parse_hex_color(hex: &str) -> Vec4 {
    let raw = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
    let parse_byte = |range: std::ops::Range<usize>| -> Option<f32> {
        let slice = raw.get(range)?;
        u8::from_str_radix(slice, 16)
            .ok()
            .map(|b| f32::from(b) / 255.0)
    };
    if raw.len() == 6
        && let (Some(r), Some(g), Some(b)) = (parse_byte(0..2), parse_byte(2..4), parse_byte(4..6))
    {
        return vec4(r, g, b, 1.0);
    }
    if raw.len() == 8
        && let (Some(r), Some(g), Some(b), Some(a)) = (
            parse_byte(0..2),
            parse_byte(2..4),
            parse_byte(4..6),
            parse_byte(6..8),
        )
    {
        return vec4(r, g, b, a);
    }
    vec4(1.0, 1.0, 1.0, 1.0)
}

/// Computes `(offset_x, offset_y, scale)` to letterbox an 800x600 field into `(view_w, view_h)`.
#[note("game-letterbox")]
pub fn letterbox(view_w: f64, view_h: f64) -> (f64, f64, f64) {
    if view_w <= 0.0 || view_h <= 0.0 {
        return (0.0, 0.0, 1.0);
    }
    let scale = (view_w / FIELD_WIDTH).min(view_h / FIELD_HEIGHT);
    let ox = (view_w - FIELD_WIDTH * scale) * 0.5;
    let oy = (view_h - FIELD_HEIGHT * scale) * 0.5;
    (ox, oy, scale)
}

/// Maps a Makepad [`KeyCode`] to a game [`Key`], if supported.
#[note("game-key-from-makepad")]
pub fn key_from_makepad(code: KeyCode) -> Option<Key> {
    match code {
        KeyCode::Space => Some(Key::Space),
        KeyCode::ReturnKey => Some(Key::Enter),
        KeyCode::Escape => Some(Key::Escape),
        KeyCode::ArrowUp => Some(Key::Up),
        KeyCode::ArrowDown => Some(Key::Down),
        KeyCode::ArrowLeft => Some(Key::Left),
        KeyCode::ArrowRight => Some(Key::Right),
        KeyCode::KeyW => Some(Key::W),
        KeyCode::KeyS => Some(Key::S),
        KeyCode::KeyA => Some(Key::A),
        KeyCode::KeyD => Some(Key::D),
        _ => None,
    }
}

/// Maps a drag `offset` from touch-down to horizontal and vertical directional [`Key`]s.
#[note("game-touch-stick-keys")]
pub fn touch_stick_keys(offset: DVec2, left_half: bool) -> [Option<Key>; 2] {
    let horiz = if offset.x < -DRAG_SLOP {
        Some(if left_half { Key::A } else { Key::Left })
    } else if offset.x > DRAG_SLOP {
        Some(if left_half { Key::D } else { Key::Right })
    } else {
        None
    };
    let vert = if offset.y < -DRAG_SLOP {
        Some(if left_half { Key::W } else { Key::Up })
    } else if offset.y > DRAG_SLOP {
        Some(if left_half { Key::S } else { Key::Down })
    } else {
        None
    };
    [horiz, vert]
}

/// Pure single-finger touch tracker that maps taps to `Space` and drags to a virtual stick (`W/A/S/D` or arrows).
#[note("game-touch-mapper")]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TouchMapper {
    uid: Option<u64>,
    start: DVec2,
    left_half: bool,
    dragging: bool,
    active_keys: [Option<Key>; 2],
}

impl TouchMapper {
    /// Records a finger touching down at `pos` inside a view at `origin_x` of width `view_w`.
    pub fn down(&mut self, uid: u64, pos: DVec2, origin_x: f64, view_w: f64) {
        if self.uid.is_some() {
            return;
        }
        self.uid = Some(uid);
        self.start = pos;
        self.left_half = (pos.x - origin_x) < view_w * 0.5;
        self.dragging = false;
        self.active_keys = [None; 2];
    }

    /// Updates the tracked finger at `pos` and returns the active `[horizontal, vertical]` stick keys.
    pub fn moved(&mut self, uid: u64, pos: DVec2) -> [Option<Key>; 2] {
        if self.uid != Some(uid) {
            return [None; 2];
        }
        let offset = pos - self.start;
        if !self.dragging {
            if offset.length() <= DRAG_SLOP {
                return self.active_keys;
            }
            self.dragging = true;
        }
        self.active_keys = touch_stick_keys(offset, self.left_half);
        self.active_keys
    }

    /// Releases the tracked finger; returns `Some(Key::Space)` when it was a tap.
    pub fn up(&mut self, uid: u64) -> Option<Key> {
        if self.uid != Some(uid) {
            return None;
        }
        let tap = !self.dragging;
        *self = Self::default();
        tap.then_some(Key::Space)
    }

    /// Returns the currently active `[horizontal, vertical]` stick keys, if any.
    pub fn active_keys(&self) -> [Option<Key>; 2] {
        self.active_keys
    }
}

/// Makepad widget that runs a frame loop, tracks game input, and draws letterboxed entities.
#[note("game-view")]
#[derive(Live, LiveHook, Widget)]
pub struct GameView {
    #[deref]
    view: View,
    #[visible]
    #[live(true)]
    // Visibility toggle.
    pub visible: bool,
    #[live(false)]
    // Disabled controls refuse input; see `enabled::crawrad_disabled`.
    pub disabled: bool,
    #[live]
    draw_quad: DrawGameQuad,
    #[live]
    draw_text: DrawText,
    #[rust]
    entities: Vec<Entity>,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    frame_requested: bool,
    #[rust]
    last_time: Option<f64>,
    #[rust]
    pressed: [bool; KEY_COUNT],
    #[rust]
    down: [bool; KEY_COUNT],
    #[rust]
    touch: TouchMapper,
    #[rust]
    speaker: Speaker,
}

/// Draws `entities` as a game shows them, its field starting at `from` of the screen.
pub(crate) fn paint_entities(
    cx: &mut Cx2d,
    (quad, letters): (&mut DrawGameQuad, &mut DrawText),
    entities: &[Entity],
    from: DVec2,
    scale: f64,
) {
    for entity in entities {
        if !entity.visible {
            continue;
        }
        let x = from.x + entity.x * scale;
        let y = from.y + entity.y * scale;
        let w = entity.w * scale;
        let h = entity.h * scale;
        match &entity.look {
            // A box is a quad of the same shader: Makepad batches by shader,
            // and two shaders would lose the draw order (a car behind the road).
            Look::Box(color) => {
                let (fw, fh) = (w as f32, h as f32);
                quad.c0 = vec2(0.0, 0.0);
                quad.c1 = vec2(fw, 0.0);
                quad.c2 = vec2(fw, fh);
                quad.c3 = vec2(0.0, fh);
                quad.color = *color;
                quad.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(x, y),
                        size: dvec2(w, h),
                    },
                );
            }
            Look::Quad { corners, color } => {
                let corner_px = |c: (f64, f64)| {
                    vec2(
                        ((c.0 - entity.x) * scale) as f32,
                        ((c.1 - entity.y) * scale) as f32,
                    )
                };
                quad.c0 = corner_px(corners[0]);
                quad.c1 = corner_px(corners[1]);
                quad.c2 = corner_px(corners[2]);
                quad.c3 = corner_px(corners[3]);
                quad.color = *color;
                quad.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(x, y),
                        size: dvec2(w, h),
                    },
                );
            }
            Look::Text { text, size, color } => {
                letters.color = *color;
                letters.text_style.font_size = (*size * scale).max(1.0) as f32;
                letters.draw_abs(cx, dvec2(x, y), text);
            }
            Look::AlignedText {
                text,
                size,
                color,
                align,
            } => {
                letters.color = *color;
                letters.text_style.font_size = (*size * scale).max(1.0) as f32;
                let wide = crate::paint::line_size(cx, letters, text).x;
                let from = dvec2(x - wide * align.clamp(0.0, 1.0), y);
                letters.draw_abs(cx, from, text);
            }
        }
    }
}

impl Widget for GameView {
    crate::crawrad_disabled!();

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.disabled || !self.visible {
            // A paused or hidden game takes no input.
            return;
        }
        self.view.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            // Invisible, skip draw.
            return DrawStep::done();
        }
        let step = self.view.draw_walk(cx, scope, walk);
        let rect = self.view.area().rect(cx);
        if rect.size.x > 0.0 && rect.size.y > 0.0 {
            let (ox, oy, scale) = letterbox(rect.size.x, rect.size.y);
            // Nothing a game draws leaves its playfield for the side bars.
            let field = Rect {
                pos: rect.pos + dvec2(ox, oy),
                size: dvec2(rect.size.x - ox * 2.0, rect.size.y - oy * 2.0),
            };
            let clip = Layout {
                clip_x: true,
                clip_y: true,
                ..Layout::default()
            };
            cx.begin_turtle(Walk::abs_rect(field), clip);
            let (quad, letters) = (&mut self.draw_quad, &mut self.draw_text);
            paint_entities(cx, (quad, letters), &self.entities, field.pos, scale);
            cx.end_turtle();
        }
        step
    }
}

impl GameView {
    fn apply_touch(&mut self, cx: &Cx, touches: &[TouchPoint]) {
        let rect = self.view.area().rect(cx);
        for t in touches {
            match t.state {
                TouchState::Start => {
                    self.touch.down(t.uid, t.abs, rect.pos.x, rect.size.x);
                }
                TouchState::Move => {
                    let prev = self.touch.active_keys();
                    let next = self.touch.moved(t.uid, t.abs);
                    for k in prev.into_iter().flatten() {
                        if !next.contains(&Some(k)) {
                            self.down[k.index()] = false;
                        }
                    }
                    for k in next.into_iter().flatten() {
                        self.down[k.index()] = true;
                    }
                }
                TouchState::Stop => {
                    for k in self.touch.active_keys().into_iter().flatten() {
                        self.down[k.index()] = false;
                    }
                    if let Some(tap_key) = self.touch.up(t.uid) {
                        self.pressed[tap_key.index()] = true;
                    }
                }
                _ => {}
            }
        }
    }
}

impl GameViewRef {
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        let Some(mut inner) = self.borrow_mut() else {
            return;
        };
        inner.visible = visible;
        inner.view.set_visible(cx, visible);
        inner.redraw(cx);
    }

    /// Advances input state for `event` and returns [`Some(Ctx)`] on each `NextFrame`.
    #[note("game-view-ref-frame")]
    pub fn frame(&self, cx: &mut Cx, event: &Event) -> Option<Ctx> {
        let mut inner = self.borrow_mut()?;
        inner.speaker.follow(cx, event);
        if inner.disabled {
            // Disabled is paused: no frame, no input.
            return None;
        }
        if !inner.frame_requested {
            inner.frame_requested = true;
            inner.next_frame = cx.new_next_frame();
        }
        match event {
            Event::KeyDown(k) if !k.is_repeat => {
                if let Some(key) = key_from_makepad(k.key_code) {
                    inner.pressed[key.index()] = true;
                    inner.down[key.index()] = true;
                }
            }
            Event::KeyUp(k) => {
                if let Some(key) = key_from_makepad(k.key_code) {
                    inner.down[key.index()] = false;
                }
            }
            Event::TouchUpdate(e) => {
                inner.apply_touch(cx, &e.touches);
            }
            _ => {}
        }
        if let Some(nf) = inner.next_frame.is_event(event) {
            let dt = match inner.last_time {
                Some(prev) => (nf.time - prev).clamp(0.0, 0.1),
                None => 1.0 / 60.0,
            };
            inner.last_time = Some(nf.time);
            inner.next_frame = cx.new_next_frame();
            let ctx = Ctx {
                dt,
                width: FIELD_WIDTH,
                height: FIELD_HEIGHT,
                pressed: inner.pressed,
                down: inner.down,
            };
            inner.pressed = [false; KEY_COUNT];
            return Some(ctx);
        }
        None
    }

    /// Replaces the entity list to draw and schedules a redraw.
    #[note("game-view-ref-set-entities")]
    pub fn set_entities(&self, cx: &mut Cx, entities: Vec<Entity>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.entities = entities;
            inner.view.redraw(cx);
        }
    }

    /// Lets what the frame asked for be heard. The game's `App` calls it.
    pub fn play(&self, cx: &mut Cx, sound: &Sound) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.speaker.play(cx, sound);
        }
    }
}
