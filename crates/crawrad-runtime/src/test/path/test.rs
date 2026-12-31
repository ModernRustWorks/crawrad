//! A path has the steps it was given, and moves whole.

use crate::painting::{Gradient, Path2d, PathStep};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Where each step ends.
fn ends(path: &Path2d) -> Vec<[f32; 2]> {
    path.steps()
        .iter()
        .filter_map(|step| match *step {
            PathStep::Move(to) | PathStep::Line(to) => Some(to),
            PathStep::Quad(_, to) | PathStep::Cubic(_, _, to) => Some(to),
            PathStep::Close => None,
        })
        .collect()
}

fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 0.001 && (a[1] - b[1]).abs() < 0.001
}

#[test]
fn an_arc_goes_the_way_it_is_told_and_stays_on_its_circle() {
    let mut path = Path2d::new();
    path.arc(10.0, 20.0, 5.0, 0.0, PI);
    let ends = ends(&path);
    assert!(near(ends[0], [15.0, 20.0]));
    assert!(near(ends[1], [10.0, 25.0]), "clockwise goes down first");
    assert!(near(ends[2], [5.0, 20.0]));

    let mut back = Path2d::new();
    back.arc(10.0, 20.0, 5.0, 0.0, -FRAC_PI_2);
    assert!(near(
        *super::tests::ends(&back).last().unwrap(),
        [10.0, 15.0]
    ));
}

#[test]
fn an_arc_longer_than_a_turn_is_one_turn() {
    let mut path = Path2d::new();
    path.arc(0.0, 0.0, 5.0, 0.0, 10.0 * TAU);
    assert_eq!(path.steps().len(), 5);
}

#[test]
fn a_path_that_starts_with_a_curve_starts_somewhere() {
    let mut path = Path2d::new();
    path.quadratic_curve_to(1.0, 2.0, 3.0, 4.0);
    assert_eq!(path.steps()[0], PathStep::Move([1.0, 2.0]));
}

#[test]
fn an_empty_path_stays_empty_whatever_is_done_to_it() {
    let mut path = Path2d::new();
    path.close_path();
    assert!(path.is_empty());
    assert!(path.rotated(1.0, 0.0, 0.0).is_empty());
    assert!(Path2d::polygon(&[]).is_empty());
}

#[test]
fn a_path_is_moved_turned_and_scaled_whole() {
    let line = Path2d::polygon(&[(10.0, 0.0), (20.0, 0.0)]);
    assert!(near(ends(&line.translated(1.0, 2.0))[1], [21.0, 2.0]));
    assert!(near(
        ends(&line.rotated(FRAC_PI_2, 0.0, 0.0))[1],
        [0.0, 20.0]
    ));
    assert!(near(
        ends(&line.scaled(2.0, 1.0, 10.0, 0.0))[1],
        [30.0, 0.0]
    ));
    assert!(near(
        ends(&line.scaled(2.0, 1.0, 10.0, 0.0))[0],
        [10.0, 0.0]
    ));
}

#[test]
fn a_corner_is_never_rounder_than_the_rectangle_allows() {
    let mut path = Path2d::new();
    path.round_rect(0.0, 0.0, 10.0, 4.0, 50.0);
    for [x, y] in ends(&path) {
        assert!((-0.001..=10.001).contains(&x) && (-0.001..=4.001).contains(&y));
    }
}

#[test]
fn the_colours_of_a_gradient_are_in_order_and_inside_it() {
    let red = [255, 0, 0, 255];
    let blue = [0, 0, 255, 255];
    let gradient = Gradient::linear(0.0, 0.0, 1.0, 0.0)
        .stop(7.0, blue)
        .stop(-3.0, red)
        .stop(f32::NAN, blue);
    assert_eq!(gradient.stops(), [(0.0, red), (0.0, blue), (1.0, blue)]);
}
