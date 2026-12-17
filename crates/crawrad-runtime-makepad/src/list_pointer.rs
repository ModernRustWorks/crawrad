//! **The pointer over an open drop-down list**, by mouse or by finger.
//!
//! An open list is drawn over the form, outside its field's area, so the
//! field's own hits never see it: the list reads the raw events here. A mouse
//! picks on release. A finger picks only if it did not travel; one that
//! travelled was scrolling the list.

use crawrad_runtime::touch::LONG_PRESS_MAX_TRAVEL_PX;
use makepad_widgets::makepad_platform::event::{TouchPoint, TouchState};
use makepad_widgets::*;

/// What the pointer did to an open list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ListPointer {
    /// The mouse is over this point.
    Hover(DVec2),
    /// A click or a tap ended at this point.
    Pick(DVec2),
    /// A finger that went down at `from` dragged the rows this many places.
    Scroll { from: DVec2, rows: isize },
}

#[derive(Clone, Copy, Debug)]
struct Finger {
    uid: u64,
    start: DVec2,
    /// Where the last whole row was scrolled.
    anchor_y: f64,
    travelled: bool,
}

/// Follows the one finger that counts for the list.
#[derive(Clone, Copy, Debug, Default)]
pub struct ListPointerReader {
    finger: Option<Finger>,
}

impl ListPointerReader {
    /// Forgets the finger: the list was opened or closed.
    pub fn reset(&mut self) {
        self.finger = None;
    }

    /// What `event` means to a list whose rows are `row_h` high.
    pub fn read(&mut self, event: &Event, row_h: f64) -> Option<ListPointer> {
        match event {
            Event::MouseMove(e) => Some(ListPointer::Hover(e.abs)),
            Event::MouseUp(e) => Some(ListPointer::Pick(e.abs)),
            Event::TouchUpdate(e) => self.read_touches(&e.touches, row_h),
            _ => None,
        }
    }

    fn read_touches(&mut self, touches: &[TouchPoint], row_h: f64) -> Option<ListPointer> {
        let Some(mut finger) = self.finger else {
            let first = touches
                .iter()
                .find(|t| matches!(t.state, TouchState::Start))?;
            self.finger = Some(Finger {
                uid: first.uid,
                start: first.abs,
                anchor_y: first.abs.y,
                travelled: false,
            });
            return None;
        };
        let Some(touch) = touches.iter().find(|t| t.uid == finger.uid) else {
            // the system took the finger away without saying it was lifted
            self.finger = None;
            return None;
        };
        if matches!(touch.state, TouchState::Stop) {
            self.finger = None;
            return (!finger.travelled).then_some(ListPointer::Pick(touch.abs));
        }
        finger.travelled |=
            (touch.abs - finger.start).length() > f64::from(LONG_PRESS_MAX_TRAVEL_PX);
        let mut rows = 0;
        if finger.travelled && row_h > 0.0 {
            // the rows follow the finger: dragging up shows the ones below
            rows = ((finger.anchor_y - touch.abs.y) / row_h) as isize;
            finger.anchor_y -= rows as f64 * row_h;
        }
        self.finger = Some(finger);
        (rows != 0).then_some(ListPointer::Scroll {
            from: finger.start,
            rows,
        })
    }
}

/// The first row shown after scrolling `rows` places, kept inside the list.
pub fn scrolled(offset: usize, rows: isize, visible: usize, len: usize) -> usize {
    offset
        .saturating_add_signed(rows)
        .min(len.saturating_sub(visible))
}

#[cfg(test)]
#[path = "test/list_pointer/test.rs"]
mod test;
