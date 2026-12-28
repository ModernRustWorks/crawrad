use crate::rail::{RAIL, visible};
use crawrad_actions::Panel;

#[test]
fn visible_with_form_equals_rail() {
    assert_eq!(visible(true, false), RAIL.to_vec());
}

#[test]
fn visible_without_form_omits_inspector_and_keeps_order() {
    let panels = visible(false, false);
    assert!(!panels.contains(&Panel::Inspector));
    let expected: Vec<Panel> = RAIL
        .iter()
        .copied()
        .filter(|p| *p != Panel::Inspector)
        .collect();
    assert_eq!(panels, expected);
}

#[test]
fn a_game_shows_the_inspector_and_no_components() {
    for has_form in [true, false] {
        let panels = visible(has_form, true);
        assert!(panels.contains(&Panel::Inspector));
        assert!(!panels.contains(&Panel::Components));
        assert_eq!(panels.len(), RAIL.len() - 1);
    }
}
