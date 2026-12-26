use super::*;

fn rect(x: f64, width: f64) -> Rect {
    Rect {
        pos: dvec2(x, 0.0),
        size: dvec2(width, 30.0),
    }
}

/// A tab half behind the end of the strip, or before its beginning, is one to be listed:
/// its name cannot be read.
#[test]
fn a_tab_is_in_sight_only_when_it_is_whole() {
    let strip = rect(100.0, 400.0);
    assert!(fits(rect(100.0, 90.0), strip) && fits(rect(410.0, 90.0), strip));
    assert!(!fits(rect(411.0, 90.0), strip));
    assert!(!fits(rect(60.0, 90.0), strip));
    assert!(!fits(rect(700.0, 90.0), strip));
    // Not drawn yet
    assert!(!fits(rect(100.0, 0.0), strip));
}
