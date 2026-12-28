use super::hint_at;
use makepad_widgets::dvec2;

#[test]
fn a_hint_stays_inside_the_window() {
    let window = dvec2(800.0, 600.0);
    assert_eq!(
        hint_at(dvec2(20.0, 60.0), window, "Explorer"),
        dvec2(32.0, 80.0)
    );
    let corner = hint_at(dvec2(790.0, 590.0), window, "Close this panel");
    assert!(corner.x + 16.0 * 7.0 <= 800.0, "{corner:?}");
    assert!(corner.y < 590.0 && corner.y > 500.0, "{corner:?}");
}
