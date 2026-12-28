//! What a generated TrackBar asks of Makepad's slider.

use crawrad_note::note;
use makepad_widgets::event::TouchState;
use makepad_widgets::*;

/// A slider moved by hand, and only by hand.
#[note("slider-slid-by-hand")]
pub trait SlidByHand {
    /// The value a press or a drag moved the slider to in `actions`.
    fn slid_by_hand(&self, actions: &Actions) -> Option<f64>;
}

impl SlidByHand for SliderRef {
    fn slid_by_hand(&self, actions: &Actions) -> Option<f64> {
        // `slided` also answers `TextSlide`: a number typed into the value
        // box, which a TrackBar does not show (CrawRAD #378). What nobody
        // sees must not move the bar.
        match actions
            .find_widget_action(self.widget_uid())
            .map(|a| a.cast::<SliderAction>())
        {
            Some(SliderAction::Slide(v)) => Some(v),
            // where [`press_track`] left it
            Some(SliderAction::StartSlide) => self.borrow().map(|slider| slider.value()),
            _ => None,
        }
    }
}

/// How far from the thumb a press still takes it where it is.
const THUMB: f64 = 8.0;

/// Takes the thumb to a press on the track, before the slider sees it: Makepad's drags
/// from where the thumb was, and does nothing with the press itself. `ends` is how far
/// from each end of the bar the thumb stops.
pub fn press_track(cx: &mut Cx, event: &Event, slider: &SliderRef, range: (f64, f64), ends: f64) {
    let at = match event {
        Event::MouseDown(e) if e.button.is_primary() => e.abs,
        Event::TouchUpdate(e) => {
            let mut touches = e.touches.iter();
            match touches.find(|t| matches!(t.state, TouchState::Start)) {
                Some(touch) => touch.abs,
                None => return,
            }
        }
        _ => return,
    };
    let Some(mut slider) = slider.borrow_mut() else {
        return;
    };
    let bar = slider.area().rect(cx);
    if slider.disabled(cx) || !bar.contains(at) {
        return;
    }
    let at = at - bar.pos;
    let (at, long) = match slider.axis {
        DragAxis::Horizontal => (at.x, bar.size.x),
        DragAxis::Vertical => (bar.size.y - at.y, bar.size.y),
    };
    if let Some(value) = pressed(at, long, ends, range, slider.value()) {
        slider.set_value(cx, value);
    }
}

/// The value under a press `at` this far along a bar this `long`, `None` on the thumb.
fn pressed(at: f64, long: f64, ends: f64, (min, max): (f64, f64), value: f64) -> Option<f64> {
    let room = long - ends * 2.0;
    if max <= min || room <= 0.0 {
        return None;
    }
    let thumb = ends + (value - min) / (max - min) * room;
    if (at - thumb).abs() <= THUMB {
        return None;
    }
    let part = ((at - ends) / room).clamp(0.0, 1.0);
    Some((min + part * (max - min)).round())
}

#[cfg(test)]
#[path = "test/slider/test.rs"]
mod tests;
