//! **Where a drop-down list opens, and which one is open.**
//!
//! Beside a mouse the list hangs from its field: below it, or above when it
//! does not fit below. On a phone it is a sheet that rises from the bottom
//! edge, in the same place wherever the field is.
//!
//! One list is open at a time. Who it is lives here, and not in the widget,
//! because others have to ask: Back and Esc close the list before the screen,
//! and a gesture on the list is not one on the control painted below it.

use std::cell::Cell;

use makepad_widgets::*;

use crate::screens::{PatchedPlatform, SLIDE_WIDTH_THRESHOLD, ScreenPlatform};

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;
    use makepad_draw::shader::std::*;

    // A cell / box: rounded box filled with `color` and outlined with `border_color`
    pub DrawListCell = {{DrawListCell}} {
        fn pixel(self) -> vec4 {
            let sdf = Sdf2d::viewport(self.pos * self.rect_size);
            sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, self.radius);
            sdf.fill_keep(self.color);
            sdf.stroke(self.border_color, 1.0);
            return sdf.result;
        }
    }

    // The "▾" as a filled triangle: the theme font has no glyph for it
    pub DrawListCaret = {{DrawListCaret}} {
        fn pixel(self) -> vec4 {
            let sdf = Sdf2d::viewport(self.pos * self.rect_size);
            let w = self.rect_size.x;
            let h = self.rect_size.y;
            sdf.move_to(0.0, 0.0);
            sdf.line_to(w, 0.0);
            sdf.line_to(w * 0.5, h);
            sdf.close_path();
            sdf.fill(self.color);
            return sdf.result;
        }
    }

    // A check mark drawn with Sdf2d
    pub DrawListCheck = {{DrawListCheck}} {
        fn pixel(self) -> vec4 {
            let sdf = Sdf2d::viewport(self.pos * self.rect_size);
            let w = self.rect_size.x;
            let h = self.rect_size.y;
            sdf.move_to(w * 0.15, h * 0.50);
            sdf.line_to(w * 0.40, h * 0.80);
            sdf.line_to(w * 0.85, h * 0.20);
            sdf.stroke(self.color, 1.6);
            return sdf.result;
        }
    }

    pub ListSheet = {{ListSheet}} {
        // a radius of zero paints nothing: the corners are past the edges
        draw_scrim: { color: #00000077, border_color: #00000000, radius: 1.0 }
        draw_back: {
            color: (CRAWRAD_COLOR_SURFACE_ALT),
            border_color: (CRAWRAD_COLOR_SURFACE_ALT),
            radius: 8.0
        }
        draw_grip: {
            color: (CRAWRAD_COLOR_SCROLL_BORDER),
            border_color: (CRAWRAD_COLOR_SCROLL_BORDER),
            radius: 1.0
        }
        draw_title: {
            color: (CRAWRAD_COLOR_TEXT_MAIN),
            text_style: <THEME_FONT_BOLD> { font_size: 12.0 }
        }
        draw_done: {
            color: (CRAWRAD_COLOR_TAB_ACTIVE_FG),
            text_style: <THEME_FONT_BOLD> { font_size: 12.0 }
        }
    }
}

/// A rounded box: a field, a list, a highlighted row, a check box.
#[derive(Live, LiveHook, LiveRegister)]
#[repr(C)]
pub struct DrawListCell {
    #[deref]
    pub draw_super: DrawQuad,
    #[live]
    pub color: Vec4,
    #[live]
    pub border_color: Vec4,
    #[live]
    pub radius: f32,
}

/// The arrow at the right of the field.
#[derive(Live, LiveHook, LiveRegister)]
#[repr(C)]
pub struct DrawListCaret {
    #[deref]
    pub draw_super: DrawQuad,
    #[live]
    pub color: Vec4,
}

/// The mark of a chosen row.
#[derive(Live, LiveHook, LiveRegister)]
#[repr(C)]
pub struct DrawListCheck {
    #[deref]
    pub draw_super: DrawQuad,
    #[live]
    pub color: Vec4,
}

/// Space between the field and a list that hangs from it.
const GAP: f64 = 2.0;
/// Space above the first row and below the last one of a hanging list.
const PAD: f64 = 4.0;
/// A row a finger can hit.
const SHEET_ROW: f64 = 48.0;
/// The part of a sheet above its rows: the grip, then the title.
const SHEET_HEADER: f64 = 60.0;
/// The same, with nothing to write.
const SHEET_GRIP: f64 = 20.0;
const SHEET_FOOT: f64 = 14.0;
/// A sheet leaves this much of the form in sight.
const SHEET_MAX_HEIGHT: f64 = 0.75;
const RISE_SECONDS: f64 = 0.18;

/// Where an open list is, and how many rows it shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Placement {
    pub rect: Rect,
    /// Where the first row begins.
    pub rows_top: f64,
    pub row_h: f64,
    pub rows: usize,
    pub sheet: bool,
}

impl Placement {
    /// The row under `at`, counted from the first one in sight.
    pub fn row_at(&self, at: DVec2) -> Option<usize> {
        if !self.rect.contains(at) || at.y < self.rows_top || self.row_h <= 0.0 {
            return None;
        }
        let row = ((at.y - self.rows_top) / self.row_h) as usize;
        (row < self.rows).then_some(row)
    }

    /// The same list, `down` lower: a sheet still rising.
    pub fn lowered(mut self, down: f64) -> Self {
        self.rect.pos.y += down;
        self.rows_top += down;
        self
    }

    /// Whether a drag begun at `from` pulls the sheet down instead of
    /// scrolling its `len` rows.
    pub fn is_pulled_from(&self, from: DVec2, len: usize) -> bool {
        self.sheet && (from.y < self.rows_top || len <= self.rows)
    }
}

/// The smallest target a finger hits reliably, in logical px (iOS: 44 pt; Android asks 48 dp).
pub const TOUCH_TARGET: f64 = 44.0;

/// Whether a window `width` wide is a phone's, where the list is a sheet.
pub fn is_phone(platform: ScreenPlatform, width: f64) -> bool {
    platform != ScreenPlatform::Desktop && width < SLIDE_WIDTH_THRESHOLD
}

/// A list of `len` rows hanging from `field`, showing up to `wanted` of them
/// (zero: all), in a window of size `window`.
pub fn hanging(field: Rect, window: DVec2, wanted: usize, len: usize) -> Placement {
    let row_h = field.size.y.max(20.0);
    let fitting = |room: f64| (((room - 2.0 * PAD) / row_h).max(1.0)) as usize;
    let rows = if wanted == 0 { len } else { len.min(wanted) };
    let bottom = field.pos.y + field.size.y + GAP;
    let (below, above) = (window.y - bottom, field.pos.y - GAP);
    let up = rows > fitting(below) && above > below;
    let rows = rows.min(fitting(if up { above } else { below }));
    let height = rows as f64 * row_h + 2.0 * PAD;
    let top = if up { above - height } else { bottom };
    Placement {
        rect: Rect {
            pos: dvec2(field.pos.x, top),
            size: dvec2(field.size.x, height),
        },
        rows_top: top + PAD,
        row_h,
        rows,
        sheet: false,
    }
}

/// A list of `len` rows as a sheet at the bottom of a window of size `window`.
pub fn sheet(window: DVec2, header: bool, len: usize) -> Placement {
    let above_rows = if header { SHEET_HEADER } else { SHEET_GRIP };
    let room = window.y * SHEET_MAX_HEIGHT - above_rows - SHEET_FOOT;
    let rows = len.min((room / SHEET_ROW).max(1.0) as usize);
    let height = above_rows + rows as f64 * SHEET_ROW + SHEET_FOOT;
    let top = window.y - height;
    Placement {
        rect: Rect {
            pos: dvec2(0.0, top),
            size: dvec2(window.x, height),
        },
        rows_top: top + above_rows,
        row_h: SHEET_ROW,
        rows,
        sheet: true,
    }
}

/// Starts drawing a list over everything else in the window. The panels its field is in
/// do not cut it: a list is as long as it needs, wherever its field is.
pub(crate) fn begin_over(cx: &mut Cx2d, list: &mut DrawList2d) {
    list.begin_overlay_reuse(cx);
    cx.begin_pass_sized_turtle(Layout::flow_overlay());
}

/// Ends it. The list goes along when the box its field is in moves `drawn` elsewhere, as
/// one that is centred does once its size is known.
pub(crate) fn end_over(cx: &mut Cx2d, list: &mut DrawList2d, field: Area, drawn: Rect) {
    cx.end_pass_sized_turtle_with_shift(field, -drawn.pos);
    list.end(cx);
}

thread_local! {
    /// The widget whose list is open.
    static OPEN: Cell<Option<WidgetUid>> = const { Cell::new(None) };
    /// The event during which the last list closed.
    static CLOSED_IN: Cell<Option<u64>> = const { Cell::new(None) };
    /// How many pushed screens are open.
    static SCREENS: Cell<u32> = const { Cell::new(0) };
}

/// Whether any list is open.
pub fn is_open() -> bool {
    OPEN.get().is_some()
}

/// Whether the list open is `widget`'s. One that thinks it is and is not was
/// closed by Back, or by another that opened.
pub fn is_open_for(widget: WidgetUid) -> bool {
    OPEN.get() == Some(widget)
}

/// Whether this very event belongs to a list: one open, or that it has just closed.
pub fn took_event(cx: &Cx) -> bool {
    is_open() || CLOSED_IN.get() == Some(cx.event_id())
}

/// The list of `widget` opened.
pub fn opened(cx: &mut Cx, widget: WidgetUid) {
    OPEN.set(Some(widget));
    sync_back_depth(cx);
}

/// The list of `widget` closed.
pub fn closed(cx: &mut Cx, widget: WidgetUid) {
    if is_open_for(widget) {
        close_any(cx);
    }
}

/// Whatever list is open closes: its widget learns it when it next draws.
pub fn close_any(cx: &mut Cx) {
    if OPEN.take().is_some() {
        CLOSED_IN.set(Some(cx.event_id()));
        sync_back_depth(cx);
        cx.redraw_all();
    }
}

/// Back, Android's or the browser's, closes an open list and nothing else.
/// Returns `true` if it did.
pub fn handle_back(cx: &mut Cx, event: &Event) -> bool {
    if !is_open() || !event.back_pressed() {
        return false;
    }
    close_any(cx);
    true
}

/// `depth` pushed screens are open.
pub fn set_screen_depth(cx: &mut Cx, depth: usize) {
    SCREENS.set(u32::try_from(depth).unwrap_or(u32::MAX - 1));
    sync_back_depth(cx);
}

/// In the browser, one history entry per thing Back closes.
fn sync_back_depth(cx: &mut Cx) {
    cx.set_back_depth(SCREENS.get() + u32::from(is_open()));
}

/// What a sheet paints round its rows, and how it rises.
#[derive(Live, LiveHook, LiveRegister)]
pub struct ListSheet {
    #[live]
    draw_scrim: DrawListCell,
    #[live]
    draw_back: DrawListCell,
    #[live]
    draw_grip: DrawListCell,
    #[live]
    draw_title: DrawText,
    #[live]
    draw_done: DrawText,
    /// Where the word that closes it can be tapped.
    #[rust]
    done_rect: Rect,
    #[rust]
    opened_at: Option<f64>,
    #[rust]
    next_frame: NextFrame,
}

impl ListSheet {
    /// The list opens: the sheet rises from the edge when first drawn.
    pub fn restart(&mut self) {
        self.opened_at = None;
    }

    /// Whether `at` is on the word that closes the list.
    pub fn is_done_at(&self, at: DVec2) -> bool {
        self.done_rect.contains(at)
    }

    /// Whether `event` is the sheet's own animation asking to be drawn.
    pub fn wants_redraw(&self, event: &Event) -> bool {
        self.next_frame.is_event(event).is_some()
    }

    /// Paints the scrim and the empty sheet, and returns `place` where it is
    /// now, on its way up.
    pub fn draw_back(&mut self, cx: &mut Cx2d, place: Placement) -> Placement {
        let now = cx.seconds_since_app_start();
        let left =
            1.0 - ((now - *self.opened_at.get_or_insert(now)) / RISE_SECONDS).clamp(0.0, 1.0);
        if left > 0.0 {
            self.next_frame = cx.new_next_frame();
        }
        let window = cx.current_pass_size();
        self.draw_scrim.draw_abs(
            cx,
            Rect {
                pos: dvec2(-2.0, -2.0),
                size: window + dvec2(4.0, 4.0),
            },
        );
        let place = place.lowered(place.rect.size.y * left * left * left);
        // the corners below are past the edge
        self.draw_back.draw_abs(
            cx,
            Rect {
                pos: place.rect.pos,
                size: place.rect.size + dvec2(0.0, 24.0),
            },
        );
        self.draw_grip.draw_abs(
            cx,
            Rect {
                pos: dvec2(
                    place.rect.pos.x + place.rect.size.x * 0.5 - 18.0,
                    place.rect.pos.y + 9.0,
                ),
                size: dvec2(36.0, 4.0),
            },
        );
        place
    }

    /// Writes the title and, if it is not empty, `done` at the right.
    pub fn draw_header(&mut self, cx: &mut Cx2d, place: Placement, title: &str, done: &str) {
        let y = place.rect.pos.y + 26.0;
        self.draw_title
            .draw_abs(cx, dvec2(place.rect.pos.x + 18.0, y), title);
        if !done.is_empty() {
            let width = self
                .draw_done
                .layout(cx, 0.0, 0.0, None, false, Align::default(), done)
                .size_in_lpxs
                .width;
            let x = place.rect.pos.x + place.rect.size.x - 18.0 - f64::from(width);
            self.done_rect = Rect {
                pos: dvec2(x - 18.0, place.rect.pos.y),
                size: dvec2(f64::from(width) + 36.0, SHEET_HEADER),
            };
            self.draw_done.draw_abs(cx, dvec2(x, y), done);
        }
    }
}

#[cfg(test)]
#[path = "test/drop_list/test.rs"]
mod test;
