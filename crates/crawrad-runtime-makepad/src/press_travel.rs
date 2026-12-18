//! **A press that travelled is a drag, not a tap** (#314).
//!
//! A `PortalList` scrolls when a finger (or the mouse) drags it, but the row
//! under the press still hears its finger-up and reports a click: dragging a
//! CheckListBox to scroll it ticked the row the finger lifted on. The list
//! watches the raw press with [`PressTravel`] and drops a row's click when the
//! press travelled past [`TAP_SLOP`].

use makepad_widgets::makepad_platform::event::TouchState;
use makepad_widgets::*;

/// How far a press may wander and still be a tap, in logical px.
pub const TAP_SLOP: f64 = 8.0;

/// Where the last press inside an area began, and whether it travelled.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PressTravel {
    start: Option<DVec2>,
    dragged: bool,
}

impl PressTravel {
    /// A press began at `at`; only a press `inside` the area is watched.
    pub fn down(&mut self, at: DVec2, inside: bool) {
        self.start = inside.then_some(at);
        self.dragged = false;
    }

    /// The pressing pointer is at `at` now.
    pub fn moved(&mut self, at: DVec2) {
        if let Some(start) = self.start
            && (at - start).length() > TAP_SLOP
        {
            self.dragged = true;
        }
    }

    /// Whether the current (or just lifted) press travelled: its click is a
    /// drag's end and must not count.
    pub fn dragged(&self) -> bool {
        self.dragged
    }

    /// The watched press lifted at `at`: where, if it was watched.
    pub fn up(&mut self, at: DVec2) -> Option<DVec2> {
        self.start.take().map(|_| at)
    }

    /// Feeds the raw pointer events of an area at `rect`; returns where the
    /// watched press lifted, on the event that lifts it.
    pub fn observe(&mut self, event: &Event, rect: Rect) -> Option<DVec2> {
        match event {
            Event::MouseDown(e) => self.down(e.abs, rect.contains(e.abs)),
            Event::MouseMove(e) => self.moved(e.abs),
            Event::MouseUp(e) => return self.up(e.abs),
            Event::TouchUpdate(e) => {
                let mut lifted = None;
                for t in &e.touches {
                    match t.state {
                        TouchState::Start => self.down(t.abs, rect.contains(t.abs)),
                        TouchState::Move => self.moved(t.abs),
                        TouchState::Stop => lifted = lifted.or(self.up(t.abs)),
                        TouchState::Stable => {}
                    }
                }
                return lifted;
            }
            _ => {}
        }
        None
    }
}

#[cfg(test)]
#[path = "test/press_travel/test.rs"]
mod tests;
