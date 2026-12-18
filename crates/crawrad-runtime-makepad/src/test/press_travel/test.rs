//! Unit tests for telling a tap from a drag.

use makepad_widgets::dvec2;

use super::{PressTravel, TAP_SLOP};

#[test]
fn a_still_press_is_a_tap() {
    let mut p = PressTravel::default();
    p.down(dvec2(10.0, 10.0), true);
    p.moved(dvec2(10.0, 10.0 + TAP_SLOP));
    assert!(!p.dragged());
}

#[test]
fn a_press_that_travelled_is_a_drag_until_the_next_press() {
    let mut p = PressTravel::default();
    p.down(dvec2(10.0, 10.0), true);
    p.moved(dvec2(10.0, 30.0));
    assert!(p.dragged());
    p.down(dvec2(50.0, 50.0), true);
    assert!(!p.dragged());
}

#[test]
fn a_press_outside_is_never_watched() {
    let mut p = PressTravel::default();
    p.down(dvec2(10.0, 10.0), false);
    p.moved(dvec2(10.0, 300.0));
    assert!(!p.dragged());
}

#[test]
fn the_lift_of_a_watched_press_is_reported_once() {
    let mut p = PressTravel::default();
    p.down(dvec2(10.0, 10.0), true);
    assert_eq!(p.up(dvec2(12.0, 11.0)), Some(dvec2(12.0, 11.0)));
    assert_eq!(p.up(dvec2(12.0, 11.0)), None);
    p.down(dvec2(10.0, 10.0), false);
    assert_eq!(p.up(dvec2(10.0, 10.0)), None);
}
