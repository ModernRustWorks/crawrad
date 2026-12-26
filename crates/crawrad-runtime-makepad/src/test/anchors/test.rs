use super::*;

const DESIGN: (f64, f64, f64, f64) = (20.0, 30.0, 100.0, 24.0);

fn a(left: bool, top: bool, right: bool, bottom: bool) -> Anchors {
    Anchors {
        left,
        top,
        right,
        bottom,
    }
}

#[test]
fn the_caption_bar_comes_out_of_the_window_before_the_form_grows() {
    let design = dvec2(640.0, 420.0);
    assert_eq!(grown(dvec2(640.0, 420.0), false, design), dvec2(0.0, 0.0));
    assert_eq!(
        grown(dvec2(700.0, 447.0), true, design),
        dvec2(60.0, 0.0),
        "27 of the 447 are Makepad's own caption bar"
    );
}

#[test]
fn the_default_anchors_keep_the_control_where_it_was_designed() {
    let g = dvec2(60.0, 40.0);
    assert_eq!(rect(DESIGN, Anchors::default(), g), DESIGN);
}

#[test]
fn anchored_on_both_sides_it_stretches_and_on_the_far_side_it_follows() {
    let g = dvec2(60.0, 40.0);
    assert_eq!(
        rect(DESIGN, a(true, true, true, true), g),
        (20.0, 30.0, 160.0, 64.0)
    );
    assert_eq!(
        rect(DESIGN, a(false, false, true, true), g),
        (80.0, 70.0, 100.0, 24.0)
    );
}

#[test]
fn a_shrunk_window_floors_the_painted_size_at_one() {
    let g = dvec2(-500.0, -500.0);
    let (_, _, w, h) = rect(DESIGN, a(true, true, true, true), g);
    assert_eq!((w, h), (1.0, 1.0));
}

fn geom(maximized: bool, position: DVec2, inner: DVec2, dpi: f64) -> WindowGeom {
    WindowGeom {
        dpi_factor: dpi,
        can_fullscreen: false,
        xr_is_presenting: false,
        is_fullscreen: maximized,
        is_topmost: false,
        position,
        inner_size: inner,
        outer_size: inner,
    }
}

#[test]
fn a_maximized_window_on_windows_loses_the_frame_that_hangs_off_screen() {
    let g = geom(true, dvec2(-7.0, -7.0), dvec2(1934.0, 1094.0), 1.0);
    assert_eq!(trimmed(&g, true), dvec2(1920.0, 1080.0));
}

#[test]
fn the_overhang_is_counted_in_physical_pixels() {
    let g = geom(true, dvec2(-12.0, -12.0), dvec2(1296.0, 736.0), 1.5);
    assert_eq!(trimmed(&g, true), dvec2(1280.0, 720.0));
}

#[test]
fn a_window_that_is_not_maximized_keeps_its_size() {
    let g = geom(false, dvec2(-7.0, -7.0), dvec2(800.0, 600.0), 1.0);
    assert_eq!(trimmed(&g, true), dvec2(800.0, 600.0));
}

#[test]
fn elsewhere_maximized_keeps_its_size() {
    let g = geom(true, dvec2(-7.0, -7.0), dvec2(1934.0, 1094.0), 1.0);
    assert_eq!(trimmed(&g, false), dvec2(1934.0, 1094.0));
}

#[test]
fn a_glyph_stands_in_the_middle_with_its_caption() {
    // 16 of picture, 4 of room and 40 of caption in 100: 20 px each side
    let button = (10.0, 352.0, 100.0, 32.0);
    assert_eq!(glyph_origin(button, 40.0), (30.0, 360.0));
    // A caption that does not fit never pushes the picture out by the left
    assert_eq!(glyph_origin(button, 400.0), (10.0, 360.0));
}

#[test]
fn a_glyph_with_no_caption_sits_in_the_middle_of_its_button() {
    // #406: a 32 px icon-only button, a 16 px glyph: 8 px each side.
    assert_eq!(glyph_origin((10.0, 352.0, 32.0, 32.0), 0.0), (18.0, 360.0));
    // Narrower than the glyph: never left of the button.
    assert_eq!(glyph_origin((10.0, 0.0, 12.0, 16.0), 0.0), (10.0, 0.0));
}
