use crate::edit::{
    add_scene, add_transition, move_scene, remove_scene, remove_transition, rename_scene, set_start,
};
use crate::flow::{Flow, Key, Scene, Transition, Trigger};

fn sample_flow() -> Flow {
    let mk = |name: &str| Scene {
        name: name.to_string(),
        entities: Vec::new(),
        on_enter: None,
        on_update: None,
        on_exit: None,
        on_key: Vec::new(),
        on_collide: Vec::new(),
        at: None,
    };
    Flow {
        version: 1,
        start: "Title".to_string(),
        scenes: vec![mk("Title"), mk("Playing")],
        transitions: vec![Transition {
            from: "Title".to_string(),
            to: "Playing".to_string(),
            trigger: Trigger::Key(Key::Space),
        }],
    }
}

#[test]
fn add_scene_picks_free_default_and_validates_names() {
    let mut flow = sample_flow();
    assert_eq!(add_scene(&mut flow, None).unwrap(), "Scene2");
    assert_eq!(add_scene(&mut flow, None).unwrap(), "Scene3");
    assert_eq!(add_scene(&mut flow, Some("Bonus")).unwrap(), "Bonus");

    let before = flow.clone();
    let bad_case = add_scene(&mut flow, Some("bad_name")).unwrap_err();
    assert!(bad_case.contains("UpperCamelCase"), "{bad_case}");
    assert_eq!(flow, before);

    let dup = add_scene(&mut flow, Some("Title")).unwrap_err();
    assert!(dup.contains("already exists"), "{dup}");
    assert_eq!(flow, before);
}

#[test]
fn rename_scene_updates_start_and_transitions() {
    let mut flow = sample_flow();
    rename_scene(&mut flow, "Title", "Intro").unwrap();
    assert_eq!(flow.start, "Intro");
    assert_eq!(flow.scenes[0].name, "Intro");
    assert_eq!(flow.transitions[0].from, "Intro");

    let before = flow.clone();
    let err = rename_scene(&mut flow, "Missing", "Other").unwrap_err();
    assert!(err.contains("Intro, Playing"), "{err}");
    assert_eq!(flow, before);
}

#[test]
fn remove_scene_refuses_start_and_drops_touching_transitions() {
    let mut flow = sample_flow();
    let before = flow.clone();
    let err = remove_scene(&mut flow, "Title").unwrap_err();
    assert!(err.contains("make another scene the start first"), "{err}");
    assert_eq!(flow, before);

    remove_scene(&mut flow, "Playing").unwrap();
    assert_eq!(flow.scenes.len(), 1);
    assert!(flow.transitions.is_empty());
}

#[test]
fn set_start_and_move_scene_work_and_clamp() {
    let mut flow = sample_flow();
    set_start(&mut flow, "Playing").unwrap();
    assert_eq!(flow.start, "Playing");

    move_scene(&mut flow, "Playing", -20.0, 140.0).unwrap();
    assert_eq!(flow.scenes[1].at, Some((0.0, 140.0)));

    let err = set_start(&mut flow, "Nope").unwrap_err();
    assert!(err.contains("Title, Playing"), "{err}");
}

#[test]
fn add_and_remove_transition_validate_and_reject_duplicates() {
    let mut flow = sample_flow();
    let dup = add_transition(&mut flow, "Title", "Playing", Trigger::Key(Key::Space)).unwrap_err();
    assert!(dup.contains("already exists"), "{dup}");

    let idx = add_transition(&mut flow, "Playing", "Title", Trigger::Timer(2.0)).unwrap();
    assert_eq!(idx, 1);
    assert_eq!(flow.transitions.len(), 2);

    remove_transition(&mut flow, 1).unwrap();
    assert_eq!(flow.transitions.len(), 1);

    let err = remove_transition(&mut flow, 9).unwrap_err();
    assert!(err.contains("0..1"), "{err}");
}
