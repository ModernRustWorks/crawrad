//! Transient `Toast` overlay widget for Makepad.

use crawrad_runtime::toast::{
    PressOwner, PressStep, ToastQueue, bar_width, drain_requests, notify_action,
};
use makepad_widgets::makepad_platform::event::TouchState;
use makepad_widgets::*;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;

    pub CrawradToastOverlayBase = {{CrawradToastOverlay}} {}

    pub CrawradToastOverlay = <CrawradToastOverlayBase> {
        width: Fill, height: Fill,
        bar: <RoundedView> {
            visible: false,
            width: Fill, height: 48.0,
            flow: Right,
            align: { y: 0.5 },
            padding: { left: 16.0, right: 12.0 },
            spacing: 8.0,
            show_bg: true,
            draw_bg: {
                color: (CRAWRAD_COLOR_TOAST_BG),
                border_radius: 6.0,
            }
            message = <Label> {
                width: Fill, height: Fit,
                draw_text: {
                    color: (CRAWRAD_COLOR_TOAST_TEXT),
                    text_style: <THEME_FONT_REGULAR> { font_size: 10.0 }
                }
                text: ""
            }
            action_btn = <ButtonFlatter> {
                text: "",
                visible: false,
                width: Fit, height: Fit,
                padding: { left: 10.0, right: 6.0, top: 8.0, bottom: 8.0 },
                draw_bg: {
                    color: #00000000,
                    color_hover: #00000010,
                    color_down: #00000020,
                }
                draw_text: {
                    color: (CRAWRAD_COLOR_TOAST_ACTION),
                    color_hover: (CRAWRAD_COLOR_TOAST_ACTION),
                    color_down: (CRAWRAD_COLOR_TOAST_ACTION_DOWN),
                    color_focus: (CRAWRAD_COLOR_TOAST_ACTION),
                    text_style: <THEME_FONT_BOLD> { font_size: 10.0 }
                }
            }
        }
    }
}

/// What `event` means to a press on `bar`.
fn press_step(event: &Event, bar: Option<Rect>) -> PressStep {
    let on_bar = |at: DVec2| bar.is_some_and(|rect| rect.contains(at));
    match event {
        Event::MouseDown(e) => PressStep::Down {
            inside: on_bar(e.abs),
        },
        Event::MouseMove(_) => PressStep::Move,
        Event::MouseUp(_) => PressStep::Up,
        Event::TouchUpdate(e) => {
            if let Some(first) = e
                .touches
                .iter()
                .find(|t| matches!(t.state, TouchState::Start))
            {
                return PressStep::Down {
                    inside: on_bar(first.abs),
                };
            }
            if e.touches
                .iter()
                .all(|t| matches!(t.state, TouchState::Stop))
            {
                PressStep::Up
            } else {
                PressStep::Move
            }
        }
        _ => PressStep::Unrelated,
    }
}

/// Overlay widget rendering at most one transient toast at the bottom of the top-most screen.
#[derive(Live, LiveHook, Widget)]
pub struct CrawradToastOverlay {
    #[walk]
    walk: Walk,
    /// Its own list, so that it is drawn over the screens and not among them.
    #[live]
    list: DrawList2d,
    #[redraw]
    #[live]
    bar: View,
    #[visible]
    #[live(true)]
    pub visible: bool,
    #[live(false)]
    pub disabled: bool,
    #[rust]
    queue: ToastQueue,
    #[rust]
    timer: Option<Timer>,
    #[rust]
    bottom_inset: f64,
    #[rust]
    bar_rect: Option<Rect>,
    #[rust]
    press: PressOwner,
}

impl CrawradToastOverlay {
    fn sync_timer(&mut self, cx: &mut Cx) {
        if self.queue.is_active() {
            if self.timer.is_none() {
                self.timer = Some(cx.start_interval(0.1));
            }
        } else if let Some(t) = self.timer.take() {
            cx.stop_timer(t);
        }
    }
}

impl CrawradToastOverlay {
    fn take_input(&mut self, cx: &mut Cx, event: &Event) -> bool {
        if self.disabled || !self.visible || !self.queue.is_active() {
            self.press = PressOwner::default();
            return false;
        }
        if !self.press.take(press_step(event, self.bar_rect)) {
            return false;
        }
        let actions = cx.capture_actions(|cx| {
            self.bar.handle_event(cx, event, &mut Scope::empty());
        });
        if self.bar.button(id!(action_btn)).clicked(&actions)
            && let Some(source_id) = self.queue.dismiss()
        {
            notify_action(source_id);
            self.sync_timer(cx);
            self.redraw(cx);
            self.bar_rect = None;
        }
        true
    }
}

impl Widget for CrawradToastOverlay {
    crate::crawrad_disabled!();

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.disabled || !self.visible || !self.queue.is_active() {
            return;
        }
        // The pointer arrives through `handle_input`, before the screens.
        if press_step(event, None) == PressStep::Unrelated {
            self.bar.handle_event(cx, event, scope);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            self.bar_rect = None;
            return DrawStep::done();
        }
        let Some(active) = self.queue.current() else {
            self.bar_rect = None;
            return DrawStep::done();
        };
        let host = cx.walk_turtle(walk);
        let bar_w = bar_width(host.size.x, &active.text, &active.action);
        let left = ((host.size.x - bar_w) / 2.0).max(0.0);
        let bar_h = 48.0;
        let top = (host.size.y - bar_h - 14.0 - self.bottom_inset).max(0.0);
        self.bar_rect = Some(Rect {
            pos: dvec2(host.pos.x + left, host.pos.y + top),
            size: dvec2(bar_w, bar_h),
        });
        self.bar.set_visible(cx, true);
        self.bar.label(id!(message)).set_text(cx, &active.text);
        let action_btn = self.bar.button(id!(action_btn));
        if active.action.is_empty() {
            action_btn.set_visible(cx, false);
        } else {
            action_btn.set_visible(cx, true);
            action_btn.set_text(cx, &active.action);
        }
        let bar_walk = Walk {
            width: Size::Fixed(bar_w),
            height: Size::Fixed(bar_h),
            margin: Margin {
                left,
                top,
                right: 0.0,
                bottom: 0.0,
            },
            ..Walk::default()
        };
        self.list.begin_always(cx);
        let _ = self.bar.draw_walk(cx, scope, bar_walk);
        self.list.end(cx);
        DrawStep::done()
    }
}

impl CrawradToastOverlayRef {
    /// Returns `true` when the toast overlay is visible.
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    /// Shows or hides the toast overlay.
    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.visible != visible
        {
            inner.visible = visible;
            inner.redraw(cx);
        }
    }

    /// Gives the toast the first look at a pointer event. `true` when the press
    /// began on it: nothing under the toast may see that press.
    pub fn handle_input(&self, cx: &mut Cx, event: &Event) -> bool {
        self.borrow_mut()
            .is_some_and(|mut inner| inner.take_input(cx, event))
    }

    /// Drains queued toast requests and updates the bottom inset (e.g. `TabBar` height).
    pub fn drain_requests(&self, cx: &mut Cx, bottom_inset: f64) {
        let reqs = drain_requests();
        let Some(mut inner) = self.borrow_mut() else {
            return;
        };
        let mut changed = (inner.bottom_inset - bottom_inset).abs() > 0.5;
        inner.bottom_inset = bottom_inset;
        if !reqs.is_empty() {
            let now = cx.seconds_since_app_start();
            for req in reqs {
                inner.queue.push(req, now);
            }
            inner.sync_timer(cx);
            changed = true;
        }
        if changed && inner.queue.is_active() {
            inner.redraw(cx);
        }
    }

    /// Advances the toast expiration timer on tick events.
    pub fn handle_timer(&self, cx: &mut Cx, event: &Event) {
        let Some(mut inner) = self.borrow_mut() else {
            return;
        };
        if let Some(t) = inner.timer
            && t.is_event(event).is_some()
        {
            let now = cx.seconds_since_app_start();
            if inner.queue.advance(now) {
                inner.bar_rect = None;
                inner.sync_timer(cx);
                inner.redraw(cx);
            }
        }
    }
}
