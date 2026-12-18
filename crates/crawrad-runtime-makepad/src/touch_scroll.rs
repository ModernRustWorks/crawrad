//! **Touch-drag scrolling for `ScrollBox`** (#314).
//!
//! Makepad's `View` with `scroll_bars` only scrolls on a mouse wheel
//! (`Event::Scroll`) or a drag on the bar thumb itself; dragging the content
//! with a finger does nothing. [`CrawradScrollBox`] tracks a single finger
//! past [`DRAG_SLOP`] and updates the view's scroll position, and
//! [`CrawradScrollBars`] hides the bars on Android where a finger scrolls.

use crate::drop_list::is_phone;
use crate::pagination::LoadMore;
use crate::screens::ScreenPlatform;
use makepad_widgets::makepad_platform::event::{TouchPoint, TouchState};
use makepad_widgets::*;

#[cfg(target_os = "android")]
#[path = "touch_bars/android.rs"]
mod bars;

#[cfg(not(target_os = "android"))]
#[path = "touch_bars/other.rs"]
mod bars;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;
    use makepad_draw::shader::std::*;

    pub CrawradScrollBoxBase = {{CrawradScrollBox}} {}

    pub CrawradScrollBox = <CrawradScrollBoxBase> {
        show_bg: true,
        // The surface: makepad-widgets 1.0's `RectView` shader
        // (view_ui.rs, MIT OR Apache-2.0) — a widget type cannot inherit
        // another's `draw_bg`, so it is restated here.
        draw_bg: {
            uniform border_size: 0.0
            uniform border_color: #0000
            uniform border_inset: vec4(0.0, 0.0, 0.0, 0.0)

            fn get_color(self) -> vec4 {
                return self.color
            }

            fn get_border_color(self) -> vec4 {
                return self.border_color
            }

            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                sdf.rect(
                    self.border_inset.x + self.border_size,
                    self.border_inset.y + self.border_size,
                    self.rect_size.x - (self.border_inset.x + self.border_inset.z + self.border_size * 2.0),
                    self.rect_size.y - (self.border_inset.y + self.border_inset.w + self.border_size * 2.0)
                )
                sdf.fill_keep(self.get_color())
                if self.border_size > 0.0 {
                    sdf.stroke(self.get_border_color(), self.border_size)
                }
                return sdf.result
            }
        }
        draw_footer: {
            color: (CRAWRAD_COLOR_SUBTLE_TEXT),
            text_style: <THEME_FONT_REGULAR> { font_size: 12.0 }
        }
    }
}

/// Registers `CrawradScrollBars`, which `CrawradScrollBox` instances use;
/// call it before this module's `live_design`.
pub fn live_design_bars(cx: &mut Cx) {
    bars::live_design(cx);
}

/// Where the children are told a dragging finger is: off every widget.
const FAR_AWAY: f64 = -1.0e6;

/// Distance a finger travels before a press turns into a drag, in logical px.
pub const DRAG_SLOP: f64 = 8.0;

/// Pure single-finger drag tracker for scrollable containers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DragScroll {
    uid: Option<u64>,
    start: DVec2,
    last: DVec2,
    dragging: bool,
}

impl DragScroll {
    /// A finger `uid` touched down at `at`; `inside` says whether it is over the box.
    pub fn down(&mut self, uid: u64, at: DVec2, inside: bool) {
        if !inside || self.uid.is_some() {
            return;
        }
        self.uid = Some(uid);
        self.start = at;
        self.last = at;
        self.dragging = false;
    }

    /// The tracked finger moved to `at`: the content offset change (content follows the finger,
    /// so it is `last - at`), once the finger has gone past DRAG_SLOP from `start`; None before that
    /// or for another finger.
    pub fn moved(&mut self, uid: u64, at: DVec2) -> Option<DVec2> {
        if self.uid != Some(uid) {
            return None;
        }
        if !self.dragging {
            if (at - self.start).length() <= DRAG_SLOP {
                return None;
            }
            self.dragging = true;
        }
        let delta = self.last - at;
        self.last = at;
        Some(delta)
    }

    /// The tracked finger lifted; returns whether it had been dragging (a drag is not a tap).
    pub fn up(&mut self, uid: u64) -> bool {
        if self.uid != Some(uid) {
            return false;
        }
        let was_dragging = self.dragging;
        *self = Self::default();
        was_dragging
    }

    /// Whether the tracked finger is currently dragging.
    pub fn is_dragging(&self) -> bool {
        self.dragging
    }

    /// Whether `uid` is the finger currently dragging.
    pub fn is_dragging_finger(&self, uid: u64) -> bool {
        self.dragging && self.uid == Some(uid)
    }
}

/// `pos` moved by `delta`, kept inside 0..=max(content - view, 0) on each axis.
pub fn clamp_scroll(pos: DVec2, delta: DVec2, content: DVec2, view: DVec2) -> DVec2 {
    let max_x = (content.x - view.x).max(0.0);
    let max_y = (content.y - view.y).max(0.0);
    dvec2(
        (pos.x + delta.x).clamp(0.0, max_x),
        (pos.y + delta.y).clamp(0.0, max_y),
    )
}

/// Whether `pos_y` is within 44 lp of `content_height - view_height`.
pub fn scroll_reached_end(pos_y: f64, content_height: f64, view_height: f64) -> bool {
    if view_height <= 0.0 || content_height <= 0.0 {
        return false;
    }
    let max_scroll = (content_height - view_height).max(0.0);
    pos_y >= max_scroll - 44.0
}

#[derive(Clone, Debug, DefaultNone)]
pub enum CrawradScrollBoxAction {
    ReachedEnd,
    None,
}

/// A scrollable container that also scrolls when its content is dragged by a finger.
#[derive(Live, LiveHook, Widget)]
pub struct CrawradScrollBox {
    #[deref]
    view: View,
    #[visible]
    #[live(true)]
    pub visible: bool,
    #[live(false)]
    pub disabled: bool,
    #[live(0.0)]
    pub content_width: f64,
    #[live(0.0)]
    pub content_height: f64,
    #[live]
    draw_footer: DrawText,
    #[rust]
    drag: DragScroll,
    #[rust]
    pos: DVec2,
    #[rust]
    load_more: LoadMore,
}

impl Widget for CrawradScrollBox {
    crate::crawrad_disabled!();

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        // hidden or disabled, the box and its children take no input
        if self.disabled || !self.visible {
            return;
        }
        if self.load_more.fired(event) {
            cx.widget_action(
                self.widget_uid(),
                &scope.path,
                CrawradScrollBoxAction::ReachedEnd,
            );
        }
        let dragged = match event {
            Event::TouchUpdate(e) if !crate::drop_list::is_open() => {
                self.handle_touches(cx, &e.touches)
            }
            _ => None,
        };
        match (dragged, event) {
            // The children see a dragging finger far away: a drag that began
            // on a button scrolls the box and is never that button's click.
            (Some(uid), Event::TouchUpdate(e)) => {
                let mut away = e.clone();
                for t in away.touches.iter_mut().filter(|t| t.uid == uid) {
                    t.abs = dvec2(FAR_AWAY, FAR_AWAY);
                }
                self.view.handle_event(cx, &Event::TouchUpdate(away), scope);
            }
            _ => self.view.handle_event(cx, event, scope),
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let step = self.view.draw_walk(cx, scope, walk);
        let rect = self.view.area().rect(cx);
        let phone = is_phone(ScreenPlatform::current(), cx.current_pass_size().x);
        if phone && self.load_more.on() && rect.size.y > 0.0 {
            let text = "Loading more…";
            let measured = self
                .draw_footer
                .layout(cx, 0.0, 0.0, None, false, Align::default(), text)
                .size_in_lpxs;
            let footer_h = 44.0;
            let content_h = if self.content_height > 0.0 {
                self.content_height
            } else {
                rect.size.y
            };
            if content_h - self.pos.y <= rect.size.y + footer_h {
                let x = rect.pos.x + (rect.size.x - f64::from(measured.width)) * 0.5;
                let y = rect.pos.y
                    + (content_h - self.pos.y - footer_h * 0.5 - f64::from(measured.height) * 0.5)
                        .clamp(0.0, (rect.size.y - f64::from(measured.height)).max(0.0));
                self.draw_footer.draw_abs(cx, dvec2(x, y), text);
            }
            if scroll_reached_end(self.pos.y, content_h, rect.size.y) && !self.load_more.pending() {
                self.load_more.request(cx);
            }
        }
        step
    }
}

impl CrawradScrollBox {
    /// Feeds the touches to the drag; returns the finger that is (or was, on
    /// its lift) dragging the content, which the children must not see.
    fn handle_touches(&mut self, cx: &mut Cx, touches: &[TouchPoint]) -> Option<u64> {
        let rect = self.view.area().rect(cx);
        let mut dragged = None;
        for touch in touches {
            match touch.state {
                TouchState::Start => {
                    self.drag
                        .down(touch.uid, touch.abs, rect.contains(touch.abs));
                }
                TouchState::Move => {
                    if let Some(delta) = self.drag.moved(touch.uid, touch.abs) {
                        let content = dvec2(
                            if self.content_width > 0.0 {
                                self.content_width
                            } else {
                                rect.size.x
                            },
                            if self.content_height > 0.0 {
                                self.content_height
                            } else {
                                rect.size.y
                            },
                        );
                        self.pos = clamp_scroll(self.pos, delta, content, rect.size);
                        self.view.set_scroll_pos(cx, self.pos);
                        self.view.redraw(cx);
                    }
                }
                TouchState::Stop => {
                    let was_dragging = self.drag.up(touch.uid);
                    dragged = dragged.or(was_dragging.then_some(touch.uid));
                }
                _ => {}
            }
            if self.drag.is_dragging_finger(touch.uid) {
                dragged = Some(touch.uid);
            }
        }
        dragged
    }
}

impl CrawradScrollBoxRef {
    /// Whether the box is shown.
    pub fn is_visible(&self) -> bool {
        matches!(self.borrow(), Some(inner) if inner.visible)
    }

    /// Shows or hides the box and, with it, its children.
    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        let Some(mut inner) = self.borrow_mut() else {
            return;
        };
        inner.visible = visible;
        inner.view.set_visible(cx, visible);
        inner.redraw(cx);
    }

    pub fn set_load_more(&self, cx: &mut Cx, load_more: bool) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.load_more.set(load_more)
        {
            inner.view.redraw(cx);
        }
    }

    pub fn reached_end(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions(self.widget_uid())
            .map(|a| a.cast())
            .any(|a| matches!(a, CrawradScrollBoxAction::ReachedEnd))
    }
}

#[cfg(test)]
#[path = "test/touch_scroll/test.rs"]
mod tests;
