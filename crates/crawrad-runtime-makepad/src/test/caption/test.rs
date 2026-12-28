//! The window opens as tall as the form plus the bar drawn inside it (#420).

use super::*;
use crate::anchors::grown;

#[test]
fn the_form_keeps_its_height_under_the_title_bar() {
    let form = dvec2(640.0, 420.0);
    for caption in [true, false] {
        let opened = opening_size(form, caption);
        // Nothing grew: every anchored control opens at its design place.
        assert_eq!(grown(opened, caption, form), dvec2(0.0, 0.0));
    }
    assert_eq!(opening_size(form, false), form);
}

/// The smallest window holds the smallest form AND its title bar.
#[test]
fn the_smallest_window_counts_the_title_bar() {
    let bar = crate::anchors::CAPTION_BAR;
    let smallest = dvec2(300.0, 200.0);
    assert_eq!(opening_size(smallest, true), dvec2(300.0, 200.0 + bar));
    assert_eq!(opening_size(smallest, false), smallest);
}
