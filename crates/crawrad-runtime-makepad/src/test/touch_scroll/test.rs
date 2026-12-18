//! Unit tests for pure touch-drag scrolling and clamping.

use makepad_widgets::dvec2;

use super::{DRAG_SLOP, DragScroll, clamp_scroll};

#[test]
fn no_delta_before_slop_and_first_delta_counts_from_start() {
    let mut drag = DragScroll::default();
    let start = dvec2(100.0, 200.0);
    drag.down(1, start, true);
    assert!(!drag.is_dragging());

    // Movement within DRAG_SLOP produces no delta and does not start dragging.
    assert_eq!(drag.moved(1, dvec2(100.0, 200.0 + DRAG_SLOP)), None);
    assert!(!drag.is_dragging());

    // Once past DRAG_SLOP, the first delta is counted from `start`.
    let at1 = dvec2(100.0, 210.0);
    assert_eq!(drag.moved(1, at1), Some(start - at1));
    assert!(drag.is_dragging());

    // Later deltas are `last - at`.
    let at2 = dvec2(105.0, 225.0);
    assert_eq!(drag.moved(1, at2), Some(at1 - at2));
}

#[test]
fn outside_touch_never_scrolls_and_second_finger_is_ignored() {
    let mut outside = DragScroll::default();
    outside.down(1, dvec2(10.0, 10.0), false);
    assert_eq!(outside.moved(1, dvec2(10.0, 100.0)), None);
    assert!(!outside.is_dragging());
    assert!(!outside.up(1));

    let mut drag = DragScroll::default();
    drag.down(1, dvec2(50.0, 50.0), true);
    drag.down(2, dvec2(60.0, 60.0), true);

    assert_eq!(drag.moved(2, dvec2(60.0, 120.0)), None);
    assert!(!drag.up(2));

    let at = dvec2(50.0, 70.0);
    assert_eq!(drag.moved(1, at), Some(dvec2(0.0, -20.0)));
    assert!(drag.up(1));
}

#[test]
fn up_returns_true_after_drag_and_false_after_still_tap() {
    let mut tap = DragScroll::default();
    tap.down(7, dvec2(40.0, 40.0), true);
    assert_eq!(tap.moved(7, dvec2(43.0, 40.0)), None);
    assert!(!tap.up(7));
    assert!(!tap.is_dragging());

    let mut drag = DragScroll::default();
    drag.down(7, dvec2(40.0, 40.0), true);
    assert!(drag.moved(7, dvec2(40.0, 60.0)).is_some());
    assert!(drag.up(7));
    assert!(!drag.is_dragging());
}

#[test]
fn clamp_scroll_stays_within_bounds_and_handles_both_axes_independently() {
    let view = dvec2(200.0, 150.0);
    let content = dvec2(500.0, 300.0);

    // Clamps below 0 and above max on each axis.
    assert_eq!(
        clamp_scroll(dvec2(10.0, 10.0), dvec2(-30.0, 400.0), content, view),
        dvec2(0.0, 150.0)
    );
    assert_eq!(
        clamp_scroll(dvec2(250.0, 20.0), dvec2(100.0, -50.0), content, view),
        dvec2(300.0, 0.0)
    );

    // When content is smaller than the view on one or both axes, max is 0 there.
    let small_x = dvec2(120.0, 300.0);
    assert_eq!(
        clamp_scroll(dvec2(0.0, 50.0), dvec2(40.0, 40.0), small_x, view),
        dvec2(0.0, 90.0)
    );
    let smaller = dvec2(100.0, 100.0);
    assert_eq!(
        clamp_scroll(dvec2(10.0, 10.0), dvec2(50.0, 50.0), smaller, view),
        dvec2(0.0, 0.0)
    );
}

#[test]
fn only_the_dragging_finger_is_hidden_from_the_children() {
    let mut drag = DragScroll::default();
    drag.down(7, dvec2(50.0, 50.0), true);
    // a still press is a tap: the children must see it
    assert!(!drag.is_dragging_finger(7));
    drag.moved(7, dvec2(50.0, 80.0));
    assert!(drag.is_dragging_finger(7));
    assert!(!drag.is_dragging_finger(8));
    assert!(drag.up(7));
    assert!(!drag.is_dragging_finger(7));
}

#[test]
fn scroll_reached_end_checks_44lp_threshold() {
    use super::scroll_reached_end;
    assert!(!scroll_reached_end(0.0, 0.0, 400.0));
    assert!(!scroll_reached_end(0.0, 800.0, 0.0));
    assert!(!scroll_reached_end(300.0, 800.0, 400.0));
    assert!(!scroll_reached_end(355.9, 800.0, 400.0));
    assert!(scroll_reached_end(356.0, 800.0, 400.0));
    assert!(scroll_reached_end(400.0, 800.0, 400.0));
    assert!(scroll_reached_end(0.0, 200.0, 400.0));
}
