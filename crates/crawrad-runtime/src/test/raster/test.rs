//! What a path looks like, pixel by pixel, and what one that cannot be drawn does.

use crate::painting::{
    Canvas, Gradient, LineCap, PaintCommand, Path2d, PathDrawing, Raster, RasterBox, rasterize,
};

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

fn picture(paint: impl FnOnce(&mut Canvas)) -> Option<Raster> {
    at_scale(1.0, (0.0, 0.0), paint)
}

fn at_scale(scale: f32, corner: (f32, f32), paint: impl FnOnce(&mut Canvas)) -> Option<Raster> {
    let mut canvas = Canvas::new(40.0, 40.0);
    paint(&mut canvas);
    let drawings: Vec<&PathDrawing> = canvas
        .commands()
        .iter()
        .map(|c| match c {
            PaintCommand::Path(drawing) => drawing,
            other => panic!("not a path: {other:?}"),
        })
        .collect();
    let place = RasterBox {
        size: (40.0, 40.0),
        scale,
        corner,
    };
    rasterize(&drawings, place)
}

/// The pixel at `(x, y)` of the box; nothing outside the picture.
fn pixel(picture: &Raster, x: usize, y: usize) -> [u8; 4] {
    if x < picture.left || y < picture.top {
        return [0; 4];
    }
    let (x, y) = (x - picture.left, y - picture.top);
    if x >= picture.width || y >= picture.height {
        return [0; 4];
    }
    let at = (y * picture.width + x) * 4;
    picture.pixels[at..at + 4].try_into().expect("four bytes")
}

fn square(x: f32, y: f32, side: f32) -> Path2d {
    let mut path = Path2d::new();
    path.rect(x, y, side, side);
    path
}

#[test]
fn a_path_is_filled_inside_and_only_there() {
    let picture = picture(|c| {
        c.set_fill_style(RED);
        c.fill_path(&Path2d::polygon(&[(0.0, 0.0), (30.0, 0.0), (0.0, 30.0)]));
    })
    .expect("drawn");
    assert_eq!(pixel(&picture, 5, 5), RED);
    assert_eq!(pixel(&picture, 25, 25), [0; 4]);
    let edge = pixel(&picture, 15, 14)[3];
    assert!(edge > 0 && edge < 255, "a slanted edge is soft: {edge}");
}

#[test]
fn a_part_inside_another_is_a_hole_only_when_asked() {
    let mut ring = square(0.0, 0.0, 30.0);
    ring.rect(10.0, 10.0, 10.0, 10.0);
    let middle = |even_odd: bool| {
        let picture = picture(|c| {
            c.set_fill_style(RED);
            if even_odd {
                c.fill_path_with_holes(&ring);
            } else {
                c.fill_path(&ring);
            }
        });
        pixel(&picture.expect("drawn"), 15, 15)
    };
    assert_eq!(middle(false), RED);
    assert_eq!(middle(true), [0; 4]);
}

#[test]
fn a_gradient_goes_from_one_colour_to_the_other_and_fills_the_old_shapes_too() {
    let fade = Gradient::linear(0.0, 0.0, 40.0, 0.0)
        .stop(0.0, RED)
        .stop(1.0, BLUE);
    let picture = picture(|c| {
        c.set_fill_gradient(fade);
        c.fill_rect(0.0, 0.0, 40.0, 10.0);
        c.fill_circle(20.0, 30.0, 8.0);
    })
    .expect("drawn");
    let [start, middle, end] = [0, 20, 39].map(|x| pixel(&picture, x, 5));
    assert!(start[0] > 240 && start[2] < 15, "{start:?}");
    assert!(middle[0].abs_diff(middle[2]) < 12, "{middle:?}");
    assert!(end[2] > 240 && end[0] < 15, "{end:?}");
    assert_eq!(pixel(&picture, 20, 30)[3], 255);
}

#[test]
fn a_line_has_a_gradient_of_its_own_and_the_old_outlines_stay_where_they_were() {
    let fade = Gradient::linear(0.0, 0.0, 40.0, 0.0)
        .stop(0.0, RED)
        .stop(1.0, BLUE);
    let drawn = picture(|c| {
        c.set_stroke_gradient(fade.clone());
        c.set_line_width(4.0);
        c.stroke_rect(0.0, 0.0, 40.0, 20.0);
        c.stroke_circle(20.0, 30.0, 8.0);
        c.move_to(0.0, 10.0);
        c.line_to(40.0, 10.0);
    })
    .expect("drawn");
    assert_eq!(pixel(&drawn, 0, 5)[3], 255, "inside the rectangle");
    assert_eq!(pixel(&drawn, 5, 5), [0; 4], "only its line");
    assert_eq!(pixel(&drawn, 20, 23)[3], 255, "inside the circle");
    assert_eq!(pixel(&drawn, 20, 30), [0; 4]);
    let (start, end) = (pixel(&drawn, 1, 10), pixel(&drawn, 38, 10));
    assert!(start[0] > 230 && end[2] > 230, "{start:?} {end:?}");

    let mut canvas = Canvas::new(10.0, 10.0);
    canvas.set_stroke_gradient(fade);
    canvas.set_stroke_style(BLUE);
    canvas.line_to(5.0, 5.0);
    assert!(matches!(canvas.commands(), [PaintCommand::Line { .. }]));
}

#[test]
fn a_plain_colour_puts_the_gradient_away() {
    let mut canvas = Canvas::new(10.0, 10.0);
    canvas.set_fill_gradient(Gradient::radial(5.0, 5.0, 5.0).stop(0.0, RED));
    canvas.set_fill_style(BLUE);
    canvas.fill_rect(0.0, 0.0, 10.0, 10.0);
    assert!(matches!(
        canvas.commands(),
        [PaintCommand::Rect {
            fill: Some(BLUE),
            ..
        }]
    ));
}

#[test]
fn a_gradient_with_no_colour_draws_nothing_and_one_with_no_length_its_last() {
    let none = picture(|c| {
        c.set_fill_gradient(Gradient::linear(0.0, 0.0, 10.0, 0.0));
        c.fill_path(&square(0.0, 0.0, 10.0));
    });
    assert!(none.is_none_or(|p| p.pixels.iter().all(|b| *b == 0)));

    let shapes = [
        Gradient::linear(5.0, 5.0, 5.0, 5.0),
        Gradient::radial(5.0, 5.0, 0.0),
        Gradient::radial(5.0, 5.0, -4.0),
    ];
    for gradient in shapes {
        let drawn = picture(|c| {
            c.set_fill_gradient(gradient.stop(0.0, RED).stop(1.0, BLUE));
            c.fill_path(&square(0.0, 0.0, 10.0));
        });
        assert_eq!(pixel(&drawn.expect("drawn"), 8, 8), BLUE);
    }
}

#[test]
fn a_line_is_as_wide_as_asked_and_ends_as_asked() {
    let line = |cap: LineCap| {
        picture(|c| {
            c.set_stroke_style(RED);
            c.set_line_width(10.0);
            c.set_line_cap(cap);
            let mut path = Path2d::new();
            path.move_to(10.0, 20.0);
            path.line_to(30.0, 20.0);
            c.stroke_path(&path);
        })
        .expect("drawn")
    };
    for cap in [LineCap::Butt, LineCap::Round, LineCap::Square] {
        let drawn = line(cap);
        assert_eq!(pixel(&drawn, 20, 16), RED);
        assert_eq!(pixel(&drawn, 20, 26), [0; 4]);
    }
    assert_eq!(pixel(&line(LineCap::Butt), 32, 20), [0; 4]);
    assert_eq!(pixel(&line(LineCap::Round), 32, 20), RED);
    assert_eq!(pixel(&line(LineCap::Round), 34, 15), [0; 4]);
    assert_eq!(pixel(&line(LineCap::Square), 34, 15), RED);
}

#[test]
fn dashes_leave_spaces_and_dashes_that_make_no_sense_leave_a_whole_line() {
    let at = |dash: &[f32], offset: f32, x: usize| {
        let drawn = picture(|c| {
            c.set_stroke_style(RED);
            c.set_line_width(4.0);
            c.set_line_cap(LineCap::Butt);
            c.set_line_dash(dash, offset);
            let mut path = Path2d::new();
            path.move_to(0.0, 20.0);
            path.line_to(40.0, 20.0);
            c.stroke_path(&path);
        });
        pixel(&drawn.expect("drawn"), x, 20)[3]
    };
    assert_eq!(
        (at(&[10.0, 10.0], 0.0, 5), at(&[10.0, 10.0], 0.0, 15)),
        (255, 0)
    );
    assert_eq!(
        (at(&[10.0, 10.0], 10.0, 5), at(&[10.0, 10.0], 10.0, 15)),
        (0, 255)
    );
    assert_eq!((at(&[10.0], 0.0, 5), at(&[10.0], 0.0, 15)), (255, 0));
    for wrong in [&[][..], &[0.0, 0.0], &[-5.0, 3.0], &[f32::NAN, 4.0]] {
        assert_eq!(
            (at(wrong, 0.0, 5), at(wrong, 0.0, 15)),
            (255, 255),
            "{wrong:?}"
        );
    }
}

#[test]
fn what_cannot_be_drawn_draws_nothing() {
    let nan = f32::NAN;
    let endless = f32::INFINITY;
    let paths = [
        Path2d::new(),
        Path2d::polygon(&[(1.0, 1.0)]),
        Path2d::polygon(&[(0.0, 0.0), (nan, 5.0), (5.0, 5.0)]),
        Path2d::polygon(&[(0.0, 0.0), (endless, 5.0), (5.0, 5.0)]),
        square(100.0, 100.0, 20.0),
        square(-100.0, -100.0, 20.0),
        square(5.0, 5.0, 10.0).rotated(nan, 0.0, 0.0),
        square(5.0, 5.0, 10.0).scaled(0.0, 0.0, 0.0, 0.0),
    ];
    for path in paths {
        let drawn = picture(|c| {
            c.fill_path(&path);
        });
        assert!(
            drawn.is_none_or(|p| p.pixels.iter().all(|b| *b == 0)),
            "{path:?}"
        );
    }
    let no_width = picture(|c| {
        c.set_line_width(0.0);
        c.stroke_path(&square(5.0, 5.0, 10.0));
    });
    assert_eq!(no_width, None);
}

#[test]
fn one_path_that_cannot_be_drawn_does_not_take_the_others_with_it() {
    let drawn = picture(|c| {
        c.set_fill_style(RED);
        c.fill_path(&Path2d::polygon(&[(0.0, 0.0), (f32::NAN, 5.0), (5.0, 5.0)]));
        c.fill_path(&square(5.0, 5.0, 10.0));
    });
    assert_eq!(pixel(&drawn.expect("drawn"), 8, 8), RED);
}

#[test]
fn a_path_much_larger_than_the_box_costs_the_box() {
    let drawn = picture(|c| {
        c.set_fill_style(RED);
        c.fill_path(&square(-5000.0, -5000.0, 10_000.0));
    })
    .expect("drawn");
    assert_eq!((drawn.width, drawn.height), (40, 40));
    assert_eq!(pixel(&drawn, 39, 39), RED);
}

#[test]
fn a_finer_screen_gets_more_pixels_and_a_box_between_two_pixels_is_drawn_there() {
    let paint = |c: &mut Canvas| {
        c.set_fill_style(RED);
        c.fill_path(&square(10.0, 10.0, 10.0));
    };
    let fine = at_scale(2.0, (0.0, 0.0), paint).expect("drawn");
    assert_eq!((fine.left, fine.width), (20, 20));
    let between = at_scale(1.0, (0.5, 0.0), paint).expect("drawn");
    let edge = pixel(&between, 10, 15)[3];
    assert!(edge.abs_diff(128) < 4, "half of the pixel: {edge}");
}

#[test]
fn what_shows_through_is_multiplied_once() {
    let drawn = picture(|c| {
        c.set_fill_style(RED);
        c.set_global_alpha(0.5);
        c.fill_path(&square(0.0, 0.0, 10.0));
    });
    let [r, g, b, a] = pixel(&drawn.expect("drawn"), 5, 5);
    assert!(a.abs_diff(128) < 3 && r.abs_diff(128) < 3 && (g, b) == (0, 0));
}
