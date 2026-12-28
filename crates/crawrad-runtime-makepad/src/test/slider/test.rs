//! Where a press on the track of a bar takes its thumb.

use super::pressed;

/// A bar of 216 points whose thumb stops 8 from each end, at the middle of 0 to 100.
fn at(point: f64) -> Option<f64> {
    pressed(point, 216.0, 8.0, (0.0, 100.0), 50.0)
}

#[test]
fn a_press_on_the_track_takes_the_thumb_there() {
    assert_eq!(at(66.0), Some(29.0));
    assert_eq!(at(158.0), Some(75.0));
    assert_eq!(at(1.0), Some(0.0), "before the first value");
    assert_eq!(at(215.0), Some(100.0), "after the last one");
}

#[test]
fn a_press_on_the_thumb_leaves_it_where_it_is() {
    assert_eq!(at(108.0), None);
    assert_eq!(at(101.0), None);
}

#[test]
fn a_bar_with_no_values_or_no_room_stays() {
    assert_eq!(pressed(50.0, 216.0, 8.0, (5.0, 5.0), 5.0), None);
    assert_eq!(pressed(5.0, 12.0, 8.0, (0.0, 10.0), 0.0), None);
}
