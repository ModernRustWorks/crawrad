use makepad_widgets::{Rect, dvec2};

use crate::canvas_pane::Pane;

const ROOM: Rect = Rect {
    pos: dvec2(100.0, 50.0),
    size: dvec2(1000.0, 700.0),
};
const FIELD: (f64, f64) = (800.0, 600.0);

#[test]
fn a_point_goes_to_the_screen_and_back() {
    let mut pane = Pane::default();
    pane.scale_to(ROOM, 1.5, Some(dvec2(300.0, 200.0)), FIELD);
    let shown = pane.shown_at(ROOM, 40.0, 60.0);
    let (x, y) = pane.point_at(ROOM, shown);
    assert!((x - 40.0).abs() < 1e-9 && (y - 60.0).abs() < 1e-9);
}

#[test]
fn fitting_puts_the_canvas_in_the_middle_of_its_room() {
    let mut pane = Pane::default();
    pane.fit(ROOM, dvec2(0.0, 0.0), dvec2(800.0, 600.0), FIELD);
    assert_eq!(pane.scale, 1.0);
    let (a, b) = (
        pane.shown_at(ROOM, 0.0, 0.0),
        pane.shown_at(ROOM, 800.0, 600.0),
    );
    assert_eq!((a + b) * 0.5, ROOM.pos + ROOM.size * 0.5);
}

#[test]
fn the_dots_are_on_the_grid_and_never_too_near() {
    let mut pane = Pane::default();
    for scale in [0.1, 0.5, 1.0, 3.0] {
        pane.scale_to(ROOM, scale, None, FIELD);
        let dots = pane.dots(ROOM, 20.0);
        let (x, y) = pane.point_at(ROOM, dots[0]);
        for v in [x, y] {
            let off = (v / 20.0 - (v / 20.0).round()).abs();
            assert!(off < 1e-6, "{scale}: {v} is not on the grid");
        }
        assert!(dots[1].y - dots[0].y >= 12.0, "{scale}");
    }
}
