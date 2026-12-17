//! The scroll of the design surface, without a window.

use super::*;

const PHONE: RectIr = RectIr {
    x: 0.0,
    y: 0.0,
    w: 390.0,
    h: 844.0,
};

#[test]
fn the_extent_reaches_a_control_left_outside_the_form() {
    assert_eq!(
        content_extent(PHONE, std::iter::empty()),
        dvec2(390.0, 844.0)
    );
    let outside = RectIr::new(500.0, 20.0, 80.0, 24.0);
    let inside = RectIr::new(10.0, 10.0, 80.0, 24.0);
    assert_eq!(
        content_extent(PHONE, [inside, outside].into_iter()),
        dvec2(580.0, 844.0)
    );
}

#[test]
fn the_scroll_stops_at_the_end_and_is_zero_when_the_form_fits() {
    let (total, view) = (dvec2(414.0, 868.0), dvec2(1100.0, 620.0));
    assert_eq!(
        clamp_scroll(dvec2(90.0, 5000.0), total, view),
        dvec2(0.0, 248.0)
    );
    assert_eq!(
        clamp_scroll(dvec2(0.0, -40.0), total, view),
        dvec2(0.0, 0.0)
    );
    assert_eq!(
        clamp_scroll(dvec2(0.0, 100.0), total, view),
        dvec2(0.0, 100.0)
    );
}

#[test]
fn fit_shows_the_whole_form_without_bars() {
    let view = dvec2(1100.0, 620.0);
    let scale = fit_scale(dvec2(390.0, 844.0), view);
    assert!(scale < 1.0, "a phone form does not fit at 100%: {scale}");
    assert!(844.0 * f64::from(scale) + SCROLL_MARGIN <= view.y + 0.1);
    assert!(
        844.0 * (f64::from(scale) + 0.011) + SCROLL_MARGIN > view.y,
        "it uses the room there is"
    );
}

#[test]
fn fit_never_enlarges_nor_leaves_the_scale_range() {
    assert_eq!(fit_scale(dvec2(200.0, 100.0), dvec2(1100.0, 620.0)), 1.0);
    assert_eq!(
        fit_scale(dvec2(9000.0, 9000.0), dvec2(300.0, 300.0)),
        LEAST_SCALE
    );
    assert_eq!(
        fit_scale(dvec2(390.0, 844.0), dvec2(0.0, 0.0)),
        1.0,
        "not drawn yet"
    );
}

#[test]
fn shift_turns_the_wheel_sideways() {
    assert_eq!(wheel_delta(dvec2(0.0, 60.0), false), dvec2(0.0, 60.0));
    assert_eq!(wheel_delta(dvec2(0.0, 60.0), true), dvec2(60.0, 0.0));
    assert_eq!(
        wheel_delta(dvec2(30.0, 0.0), true),
        dvec2(30.0, 0.0),
        "a wheel that is already sideways stays so"
    );
}
