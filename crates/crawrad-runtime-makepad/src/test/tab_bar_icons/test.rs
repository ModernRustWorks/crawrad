use super::icon_steps_for;

/// The canvas and the application draw the same names.
#[test]
fn every_tab_icon_has_its_own_drawing_on_the_canvas() {
    let unknown = format!("{:?}", icon_steps_for("no-such-icon"));
    for name in crate::tab_bar::TAB_ICONS {
        assert_ne!(
            format!("{:?}", icon_steps_for(name)),
            unknown,
            "`{name}` is drawn in the application and not on the canvas"
        );
    }
}
