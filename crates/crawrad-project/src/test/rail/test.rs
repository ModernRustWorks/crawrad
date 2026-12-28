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
fn a_game_has_the_toolbox_only_with_a_scene_open() {
    let panels = visible(false, true);
    assert!(panels.contains(&Panel::Inspector));
    assert!(!panels.contains(&Panel::Components));
    assert_eq!(panels.len(), RAIL.len() - 1);
    assert_eq!(visible(true, true), RAIL.to_vec());
}
