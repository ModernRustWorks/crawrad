//! **The pointer events of ANY control** (every class that
//! declares them).
//!
//! The catalogue declares `OnMouseDown` / `OnMouseUp` / `OnMouseMove` /
//! `OnMouseEnter` / `OnMouseLeave` on many classes, and the Makepad target
//! delivered none of them: makepad 1.0.0's widgets handle the hits inside and
//! report only their own actions (a `Button` says `Clicked`, never where the
//! pointer was). Wrapping each widget would mean one hand-written wrapper per
//! class, and taking the pointer capture from the widget would break its own
//! click.
//!
//! So the generated `App` only OBSERVES the raw events (`Event::MouseDown` /
//! `MouseUp` / `MouseMove` / `MouseLeave`) — the widgets still get every one of
//! them — and a [`PointerRouter`] tells which control each one belongs to, from
//! the rects of the controls that have a handler. The rules are the classic
//! RAD ones:
//!
//! - an event goes to the TOPMOST control under the pointer (the last of the
//!   list: the generator lists them in drawing order);
//! - `x` / `y` are local to that control;
//! - the release goes to the control the press went to, even outside it (the
//!   mouse capture);
//! - `Enter` / `Leave` are the change of the control under the pointer, and
//!   leaving the window leaves it;
//! - a second click on the same control within half a second is a double
//!   click.

use crawrad_note::note;
use crawrad_runtime::{Gesture, SwipeDirection, TouchInput, TouchRecogniser};
use makepad_widgets::makepad_platform::event::TouchState;
use makepad_widgets::*;

#[note("events-pointer")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pointer {
    Down,
    Up,
    Move,
    Enter,
    Leave,
    /// A press and a release on the same control (the release inside it).
    Click,
    /// A second click on the same control within [`DOUBLE_CLICK_SECONDS`].
    DblClick,
    /// The wheel turned with the pointer over the control, by [`wheel_delta`].
    Wheel(i32),
    /// A touch held in place for at least 0.5 s.
    LongPress,
    /// A directional touch swipe within 0.6 s.
    Swipe(SwipeDirection),
}

thread_local! {
    static HELD: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// The mouse buttons that are down now.
pub fn held_buttons() -> MouseButton {
    MouseButton::from_bits_retain(HELD.get())
}

/// Follows the mouse buttons. The app shows it every event, before its forms see it.
pub fn watch_buttons(event: &Event) {
    match event {
        Event::MouseDown(e) => HELD.set(HELD.get() | e.button.bits()),
        Event::MouseUp(e) => HELD.set(HELD.get() & !e.button.bits()),
        // A button let go in another window is told to nobody
        Event::AppLostFocus => HELD.set(0),
        _ => {}
    }
}

#[note("events-double-click-seconds")]
pub const DOUBLE_CLICK_SECONDS: f64 = 0.5;

#[note("events-clickrecord")]
pub type ClickRecord = Option<(usize, f64)>;

#[note("events-second-click")]
pub fn second_click(last: &mut ClickRecord, row: usize, now: f64) -> bool {
    let double = matches!(*last, Some((r, t)) if r == row && now - t <= DOUBLE_CLICK_SECONDS);
    *last = if double { None } else { Some((row, now)) };
    double
}

/// How far the wheel turned, as `OnMouseWheel` tells it: 120 a notch, more than
/// zero away from the user. `scroll_y` is how far the content goes, which is the
/// other way round. A step of a trackpad smaller than one still counts as one.
pub fn wheel_delta(scroll_y: f64) -> i32 {
    let away = -scroll_y;
    if away == 0.0 {
        return 0;
    }
    (away.abs().max(1.0).round() * away.signum()) as i32
}

#[note("events-raw")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Raw {
    Down,
    Up,
    Move,
    /// The wheel turned, by [`wheel_delta`].
    Wheel(i32),
    /// The pointer left the window.
    Out,
}

#[note("events-pointerhit")]
#[derive(Clone, Debug)]
pub struct PointerHit {
    pub control: usize,
    pub kind: Pointer,
    pub x: f32,
    pub y: f32,
    /// Where the pointer is in the window (a tooltip is placed there).
    pub at: DVec2,
    /// The mouse button, for `Down` and `Up`.
    pub button: Option<MouseButton>,
    pub modifiers: KeyModifiers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TouchStepKind {
    Down,
    Move,
    Up,
    LongPress,
}

struct TouchStep {
    kind: TouchStepKind,
    at: DVec2,
    modifiers: KeyModifiers,
    gesture: Option<Gesture>,
}

/// Tracks the active finger on the form and recognises tap, long press, and swipe.
#[derive(Clone, Debug, Default, PartialEq, Copy)]
pub struct FormTouch {
    recogniser: TouchRecogniser,
    uid: Option<u64>,
}

impl FormTouch {
    /// Feeds a Makepad event and returns the recognised gesture and position in logical px, if any.
    pub fn handle(&mut self, event: &Event) -> Option<(Gesture, DVec2)> {
        // a drag on an open list is not a swipe on the form
        if crate::drop_list::is_open() {
            return None;
        }
        self.step_touch(event)
            .and_then(|step| step.gesture.map(|g| (g, step.at)))
    }

    fn step_touch(&mut self, event: &Event) -> Option<TouchStep> {
        match event {
            Event::TouchUpdate(e) => {
                if let Some(uid) = self.uid {
                    let t = e.touches.iter().find(|t| t.uid == uid)?;
                    match t.state {
                        TouchState::Move => {
                            let gesture = self.recogniser.feed(TouchInput::Move {
                                x: t.abs.x as f32,
                                y: t.abs.y as f32,
                                time: e.time,
                            });
                            Some(TouchStep {
                                kind: TouchStepKind::Move,
                                at: t.abs,
                                modifiers: e.modifiers,
                                gesture,
                            })
                        }
                        TouchState::Stop => {
                            self.uid = None;
                            let gesture = self.recogniser.feed(TouchInput::Up {
                                x: t.abs.x as f32,
                                y: t.abs.y as f32,
                                time: e.time,
                            });
                            Some(TouchStep {
                                kind: TouchStepKind::Up,
                                at: t.abs,
                                modifiers: e.modifiers,
                                gesture,
                            })
                        }
                        TouchState::Start | TouchState::Stable => None,
                    }
                } else {
                    let t = e
                        .touches
                        .iter()
                        .find(|t| matches!(t.state, TouchState::Start))?;
                    self.uid = Some(t.uid);
                    let gesture = self.recogniser.feed(TouchInput::Down {
                        x: t.abs.x as f32,
                        y: t.abs.y as f32,
                        time: e.time,
                    });
                    Some(TouchStep {
                        kind: TouchStepKind::Down,
                        at: t.abs,
                        modifiers: e.modifiers,
                        gesture,
                    })
                }
            }
            Event::LongPress(e) => {
                if self.uid == Some(e.uid)
                    && self
                        .recogniser
                        .trigger_long_press(e.abs.x as f32, e.abs.y as f32)
                {
                    Some(TouchStep {
                        kind: TouchStepKind::LongPress,
                        at: e.abs,
                        modifiers: KeyModifiers::default(),
                        gesture: Some(Gesture::LongPress),
                    })
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

#[note("events-pointerrouter")]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointerRouter {
    hovered: Option<usize>,
    pressed: Option<usize>,
    /// The last click: the control and when, for the double click.
    last_click: Option<(usize, u64)>,
    touch: FormTouch,
    touch_control: Option<usize>,
    suppress_click: bool,
    /// Whether a menu is open over the controls.
    covered: bool,
}

fn pointer_hit(
    rects: &[(usize, Rect)],
    control: usize,
    kind: Pointer,
    at: DVec2,
    button: Option<MouseButton>,
    modifiers: KeyModifiers,
) -> PointerHit {
    let origin = rects
        .iter()
        .find(|(c, _)| *c == control)
        .map(|(_, r)| r.pos)
        .unwrap_or_default();
    let p = at - origin;
    PointerHit {
        control,
        kind,
        x: p.x as f32,
        y: p.y as f32,
        at,
        button,
        modifiers,
    }
}

#[note("events-topmost")]
fn topmost(at: DVec2, rects: &[(usize, Rect)]) -> Option<(usize, Rect)> {
    rects.iter().rev().find(|(_, r)| r.contains(at)).copied()
}

impl PointerRouter {
    /// Says whether a menu is open over the controls: what is pressed then is the menu,
    /// not the control under it.
    pub fn cover(&mut self, covered: bool) {
        self.covered = covered;
    }

    /// The control the pointer is on at `at`.
    fn under(&self, at: DVec2, rects: &[(usize, Rect)]) -> Option<usize> {
        let found = topmost(at, rects).filter(|_| !self.covered);
        found.map(|(control, _)| control)
    }

    #[note("events-pointerrouter-route-at")]
    pub fn route_at(
        &mut self,
        raw: Raw,
        at: DVec2,
        time: f64,
        rects: &[(usize, Rect)],
    ) -> Vec<(usize, Pointer, DVec2)> {
        let local = |i: usize| {
            let r = rects
                .iter()
                .find(|(c, _)| *c == i)
                .map(|(_, r)| r.pos)
                .unwrap_or_default();
            at - r
        };
        let under = self.under(at, rects);
        let mut out = Vec::new();
        match raw {
            Raw::Down => {
                self.pressed = under;
                if let Some(i) = under {
                    out.push((i, Pointer::Down, local(i)));
                }
            }
            Raw::Up => {
                let pressed = self.pressed.take();
                if let Some(i) = pressed.or(under) {
                    out.push((i, Pointer::Up, local(i)));
                }
                // released on the very control it was pressed on: a click
                if let Some(i) = pressed.filter(|p| under == Some(*p)) {
                    out.push((i, Pointer::Click, local(i)));
                    // the second click on the same control, soon enough
                    let ms = (time * 1000.0) as u64;
                    match self.last_click {
                        Some((c, t))
                            if c == i
                                && ms.saturating_sub(t) as f64 <= DOUBLE_CLICK_SECONDS * 1000.0 =>
                        {
                            out.push((i, Pointer::DblClick, local(i)));
                            self.last_click = None;
                        }
                        _ => self.last_click = Some((i, ms)),
                    }
                }
            }
            Raw::Move => {
                // while a button is held, the control it was pressed on has the
                // pointer: a drag goes on outside it, and starts nothing elsewhere
                let under = self.pressed.or(under);
                if under != self.hovered {
                    if let Some(i) = self.hovered {
                        out.push((i, Pointer::Leave, local(i)));
                    }
                    if let Some(i) = under {
                        out.push((i, Pointer::Enter, local(i)));
                    }
                    self.hovered = under;
                }
                if let Some(i) = under {
                    out.push((i, Pointer::Move, local(i)));
                }
            }
            Raw::Wheel(delta) => {
                if let Some(i) = under.filter(|_| delta != 0) {
                    out.push((i, Pointer::Wheel(delta), local(i)));
                }
            }
            Raw::Out => {
                if let Some(i) = self.hovered.take() {
                    out.push((i, Pointer::Leave, local(i)));
                }
            }
        }
        out
    }

    /// Forgets the press at a mouse move that comes with no button `held`: the
    /// release went to a dialog opened by the press, and never came here.
    pub fn check_press(&mut self, event: &Event, held: bool) {
        if !held && matches!(event, Event::MouseMove(_)) {
            self.pressed = None;
        }
    }

    /// Whether a touch gesture (long press or swipe) suppressed the trailing click.
    pub fn click_suppressed(&self) -> bool {
        self.suppress_click
    }

    #[note("events-pointerrouter-route")]
    pub fn route(&mut self, event: &Event, rects: &[(usize, Rect)]) -> Vec<PointerHit> {
        // what is painted below an open list is not what the pointer is on
        if crate::drop_list::is_open() {
            return Vec::new();
        }
        if let Some(step) = self.touch.step_touch(event) {
            let mut out = Vec::new();
            match step.kind {
                TouchStepKind::Down => {
                    self.suppress_click = false;
                    let under = self.under(step.at, rects);
                    self.touch_control = under;
                    self.pressed = under;
                    if let Some(i) = under {
                        out.push(pointer_hit(
                            rects,
                            i,
                            Pointer::Down,
                            step.at,
                            Some(MouseButton::PRIMARY),
                            step.modifiers,
                        ));
                    }
                }
                TouchStepKind::Move | TouchStepKind::LongPress => {
                    if step.gesture == Some(Gesture::LongPress)
                        && let Some(i) = self.touch_control
                    {
                        self.suppress_click = true;
                        out.push(pointer_hit(
                            rects,
                            i,
                            Pointer::LongPress,
                            step.at,
                            None,
                            step.modifiers,
                        ));
                    }
                }
                TouchStepKind::Up => {
                    self.pressed = None;
                    if let Some(i) = self.touch_control.take() {
                        out.push(pointer_hit(
                            rects,
                            i,
                            Pointer::Up,
                            step.at,
                            Some(MouseButton::PRIMARY),
                            step.modifiers,
                        ));
                        match step.gesture {
                            Some(Gesture::LongPress) | Some(Gesture::Swipe(_)) => {
                                let kind = match step.gesture {
                                    Some(Gesture::Swipe(dir)) => Pointer::Swipe(dir),
                                    _ => Pointer::LongPress,
                                };
                                self.suppress_click = true;
                                out.push(pointer_hit(
                                    rects,
                                    i,
                                    kind,
                                    step.at,
                                    None,
                                    step.modifiers,
                                ));
                            }
                            Some(Gesture::Tap) if self.under(step.at, rects) == Some(i) => {
                                out.push(pointer_hit(
                                    rects,
                                    i,
                                    Pointer::Click,
                                    step.at,
                                    Some(MouseButton::PRIMARY),
                                    step.modifiers,
                                ));
                            }
                            Some(Gesture::Tap) | None => {}
                        }
                    }
                }
            }
            return out;
        }
        if matches!(event, Event::MouseDown(_)) {
            self.suppress_click = false;
        }
        let (raw, at, time, button, modifiers) = match event {
            Event::MouseDown(e) => (Raw::Down, e.abs, e.time, Some(e.button), e.modifiers),
            Event::MouseUp(e) => (Raw::Up, e.abs, e.time, Some(e.button), e.modifiers),
            Event::MouseMove(e) => (Raw::Move, e.abs, e.time, None, e.modifiers),
            Event::MouseLeave(e) => (Raw::Out, e.abs, e.time, None, e.modifiers),
            Event::Scroll(e) => (
                Raw::Wheel(wheel_delta(e.scroll.y)),
                e.abs,
                e.time,
                None,
                e.modifiers,
            ),
            _ => return Vec::new(),
        };
        self.route_at(raw, at, time, rects)
            .into_iter()
            .map(|(control, kind, p)| PointerHit {
                control,
                kind,
                x: p.x as f32,
                y: p.y as f32,
                at,
                button: matches!(kind, Pointer::Down | Pointer::Up)
                    .then_some(button)
                    .flatten(),
                modifiers,
            })
            .collect()
    }
}

#[note("events-sizewatch")]
#[derive(Clone, Debug, Default)]
pub struct SizeWatch {
    sizes: Vec<(usize, DVec2)>,
}

impl SizeWatch {
    #[note("events-sizewatch-resized")]
    pub fn resized(&mut self, sizes: &[(usize, DVec2)]) -> Vec<usize> {
        let mut out = Vec::new();
        for &(c, size) in sizes {
            if size == DVec2::default() {
                continue;
            }
            match self.sizes.iter_mut().find(|(i, _)| *i == c) {
                Some((_, s)) if *s != size => {
                    *s = size;
                    out.push(c);
                }
                Some(_) => {}
                None => self.sizes.push((c, size)),
            }
        }
        out
    }
}

#[note("events-focus")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    /// The control got the focus (`OnEnter`).
    Enter,
    /// The control lost it (`OnExit`).
    Exit,
    KeyDown,
    KeyUp,
    /// A typed character (`OnKeyPress`), dead keys already resolved.
    Char,
}

#[note("events-focushit")]
#[derive(Clone, Debug)]
pub struct FocusHit {
    pub control: usize,
    pub kind: Focus,
    /// The key, for `KeyDown` / `KeyUp`.
    pub key: Option<KeyCode>,
    /// The character, for `Char`.
    pub ch: Option<char>,
    pub modifiers: KeyModifiers,
}

#[note("events-focusrouter")]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FocusRouter {
    focused: Option<usize>,
    /// The control whose widget had the keyboard focus at the last event:
    /// only a CHANGE of it moves the focus, so a press on a panel is not
    /// undone by the edit that keeps the keyboard.
    key_focus: Option<usize>,
    /// The form left the keyboard with nobody: told at the next event.
    left: bool,
}

impl FocusRouter {
    /// The form's code left the keyboard with nobody. The control that had the
    /// focus gets its `Exit` at the next event, and hears no more keys.
    ///
    /// The keyboard going away by itself is another thing, and changes
    /// nothing: a drop-down list takes it while it is open.
    pub fn leave(&mut self) {
        self.left = true;
    }

    #[note("events-focusrouter-focused")]
    pub fn focused(&self) -> Option<usize> {
        self.focused
    }

    #[note("events-focusrouter-focus")]
    pub fn focus(&mut self, to: usize) -> Vec<(usize, Focus)> {
        if self.focused == Some(to) {
            return Vec::new();
        }
        let mut out = Vec::new();
        if let Some(old) = self.focused.replace(to) {
            out.push((old, Focus::Exit));
        }
        out.push((to, Focus::Enter));
        out
    }

    #[note("events-focusrouter-route")]
    pub fn route(
        &mut self,
        event: &Event,
        pointer: &[PointerHit],
        focusable: &[usize],
        key_focus: Option<usize>,
    ) -> Vec<FocusHit> {
        let hit = |control: usize, kind: Focus, modifiers: KeyModifiers| FocusHit {
            control,
            kind,
            key: None,
            ch: None,
            modifiers,
        };
        let mut out = Vec::new();
        if std::mem::take(&mut self.left)
            && let Some(old) = self.focused.take()
        {
            self.key_focus = key_focus;
            out.push(hit(old, Focus::Exit, KeyModifiers::default()));
        }
        for p in pointer {
            if p.kind == Pointer::Down && focusable.contains(&p.control) {
                for (c, k) in self.focus(p.control) {
                    out.push(hit(c, k, p.modifiers));
                }
            }
        }
        // the Tab that moved it returned before this router ran: the change
        // is seen on the next event, its own key release
        if key_focus != self.key_focus {
            self.key_focus = key_focus;
            if let Some(c) = key_focus.filter(|c| focusable.contains(c)) {
                for (c, k) in self.focus(c) {
                    out.push(hit(c, k, KeyModifiers::default()));
                }
            }
        }
        let Some(to) = self.focused else {
            return out;
        };
        match event {
            Event::KeyDown(e) => out.push(FocusHit {
                key: Some(e.key_code),
                ..hit(to, Focus::KeyDown, e.modifiers)
            }),
            Event::KeyUp(e) => out.push(FocusHit {
                key: Some(e.key_code),
                ..hit(to, Focus::KeyUp, e.modifiers)
            }),
            Event::TextInput(e) => {
                for ch in e.input.chars() {
                    out.push(FocusHit {
                        ch: Some(ch),
                        ..hit(to, Focus::Char, KeyModifiers::default())
                    });
                }
            }
            _ => {}
        }
        out
    }
}
#[cfg(test)]
#[path = "test/events/test.rs"]
mod tests;
