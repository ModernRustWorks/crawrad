use crate::flow_view::{ZOOM_MIN, clamp_pan, fit_zoom, next_zoom, zoomed_pan};
use makepad_widgets::dvec2;

#[test]
fn clamp_pan_keeps_origin_inside_bounds() {
    assert_eq!(
        clamp_pan(0.0, 0.0, (900.0, 400.0), (600.0, 400.0)),
        (0.0, 0.0)
    );
}

#[test]
fn clamp_pan_prevents_leaving_viewport_completely() {
    let (px, py) = clamp_pan(5000.0, -5000.0, (900.0, 400.0), (600.0, 400.0));
    assert_eq!(px, 820.0);
    assert_eq!(py, -320.0);
}

#[test]
fn zooming_keeps_what_is_under_the_mouse_in_its_place() {
    let (pan, at) = (dvec2(30.0, -12.0), dvec2(200.0, 140.0));
    let next = zoomed_pan(pan, at, 1.0, 1.5);
    assert_eq!((at + next) / 1.5, at + pan);
    assert_eq!(zoomed_pan(next, at, 1.5, 1.0), pan);
}

#[test]
fn a_large_flow_fits_whole_and_a_small_one_keeps_its_size() {
    let room = dvec2(900.0, 600.0);
    let size = dvec2(4000.0, 1200.0);
    let scale = fit_zoom(size, room);
    assert!(
        size.x * scale <= room.x && size.y * scale <= room.y,
        "{scale}"
    );
    assert_eq!(fit_zoom(dvec2(300.0, 200.0), room), 1.0);
    assert_eq!(fit_zoom(dvec2(1.0e9, 10.0), room), ZOOM_MIN);
}

#[test]
fn the_steps_of_scale_go_both_ways() {
    assert!(next_zoom(1.0, true) > 1.0);
    assert!(next_zoom(1.0, false) < 1.0);
}
