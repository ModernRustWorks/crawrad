//! What a generated TrackBar asks of Makepad's slider.

use crawrad_note::note;
use makepad_widgets::*;

/// A slider moved by hand, and only by hand.
#[note("slider-slid-by-hand")]
pub trait SlidByHand {
    /// The value a drag moved the slider to in `actions`.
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
            _ => None,
        }
    }
}
