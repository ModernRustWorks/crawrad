//! The colours of a button that has its own.

use super::{button_edge, tinted};

#[test]
fn a_strong_colour_is_its_own_edge_and_a_dark_one_gets_a_lighter() {
    let red = [0.81, 0.23, 0.13, 1.0];
    assert_eq!(button_edge(red), red);
    let dark = [0.14, 0.15, 0.16, 1.0];
    let edge = button_edge(dark);
    assert!((0..3).all(|i| edge[i] > dark[i]), "{edge:?}");
    assert_eq!(edge[3], 1.0);
}

#[test]
fn a_tint_goes_to_white_or_to_black_and_keeps_the_alpha() {
    let grey = [0.5, 0.5, 0.5, 0.4];
    assert_eq!(tinted(grey, 0.5), [0.75, 0.75, 0.75, 0.4]);
    assert_eq!(tinted(grey, -0.5), [0.25, 0.25, 0.25, 0.4]);
}
