use crate::edit::{
    add_scene, add_transition, move_scene, next_free_trigger, parse_trigger, remove_scene,
    remove_transition, rename_scene, set_start, set_trigger, wire_event,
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

#[test]
fn set_trigger_validates_index_timer_and_duplicates() {
    let mut flow = sample_flow();
    add_transition(&mut flow, "Title", "Playing", Trigger::Timer(2.0)).unwrap();

    set_trigger(&mut flow, 1, Trigger::Timer(5.0)).unwrap();
    assert_eq!(flow.transitions[1].trigger, Trigger::Timer(5.0));

    // Setting to the same trigger it already has is allowed.
    set_trigger(&mut flow, 1, Trigger::Timer(5.0)).unwrap();

    // Duplicate of another transition is refused.
    let dup = set_trigger(&mut flow, 1, Trigger::Key(Key::Space)).unwrap_err();
    assert!(dup.contains("already exists"), "{dup}");

    let bad_timer = set_trigger(&mut flow, 1, Trigger::Timer(0.0)).unwrap_err();
    assert!(bad_timer.contains("greater than 0"), "{bad_timer}");

    let oob = set_trigger(&mut flow, 9, Trigger::Key(Key::Enter)).unwrap_err();
    assert!(oob.contains("0..2"), "{oob}");
}

#[test]
fn parse_trigger_accepts_all_forms_and_round_trips_labels() {
    use crate::picture::picture;

    assert_eq!(
        parse_trigger("Key Space").unwrap(),
        Trigger::Key(Key::Space)
    );
    assert_eq!(parse_trigger("  space ").unwrap(), Trigger::Key(Key::Space));
    assert_eq!(
        parse_trigger("KEY enter").unwrap(),
        Trigger::Key(Key::Enter)
    );
    assert_eq!(parse_trigger("After 3 s").unwrap(), Trigger::Timer(3.0));
    assert_eq!(parse_trigger("after 2.5s").unwrap(), Trigger::Timer(2.5));
    assert_eq!(parse_trigger("Timer 3").unwrap(), Trigger::Timer(3.0));
    assert_eq!(parse_trigger("3 s").unwrap(), Trigger::Timer(3.0));
    assert_eq!(
        parse_trigger("If ball_lost").unwrap(),
        Trigger::Condition("ball_lost".into())
    );
    assert_eq!(
        parse_trigger("condition game_over").unwrap(),
        Trigger::Condition("game_over".into())
    );

    // Round-trip every label form produced by picture().
    let mut flow = sample_flow();
    add_transition(&mut flow, "Title", "Playing", Trigger::Timer(3.0)).unwrap();
    add_transition(&mut flow, "Title", "Playing", Trigger::Timer(2.5)).unwrap();
    add_transition(
        &mut flow,
        "Title",
        "Playing",
        Trigger::Condition("won_round".into()),
    )
    .unwrap();
    let pic = picture(&flow, None);
    for (tr, arrow) in flow.transitions.iter().zip(pic.arrows.iter()) {
        assert_eq!(
            parse_trigger(&arrow.label).unwrap(),
            tr.trigger,
            "{}",
            arrow.label
        );
    }

    for bad in [
        "",
        "Key Unknown",
        "After 0 s",
        "After -2 s",
        "If BadName",
        "If fn",
    ] {
        let err = parse_trigger(bad).unwrap_err();
        assert!(
            err.contains("Key Space") && err.contains("After 3 s"),
            "{bad}: {err}"
        );
    }
}

#[test]
fn next_free_trigger_skips_used_triggers() {
    let mut flow = sample_flow();
    assert_eq!(
        next_free_trigger(&flow, "Title", "Playing"),
        Trigger::Key(Key::Enter)
    );
    add_transition(&mut flow, "Title", "Playing", Trigger::Key(Key::Enter)).unwrap();
    assert_eq!(
        next_free_trigger(&flow, "Title", "Playing"),
        Trigger::Timer(2.0)
    );
    add_transition(&mut flow, "Title", "Playing", Trigger::Timer(2.0)).unwrap();
    assert_eq!(
        next_free_trigger(&flow, "Title", "Playing"),
        Trigger::Timer(3.0)
    );
    // Different pair starts fresh at Key(Space).
    assert_eq!(
        next_free_trigger(&flow, "Playing", "Title"),
        Trigger::Key(Key::Space)
    );
}

#[test]
fn wire_event_sets_handler_is_idempotent_and_validates() {
    let mut flow = sample_flow();
    assert_eq!(
        wire_event(&mut flow, "Title", "OnEnter").unwrap(),
        "title_on_enter"
    );
    assert_eq!(flow.scenes[0].on_enter.as_deref(), Some("title_on_enter"));

    // Idempotent when already wired.
    flow.scenes[0].on_update = Some("custom_tick".into());
    assert_eq!(
        wire_event(&mut flow, "Title", "OnUpdate").unwrap(),
        "custom_tick"
    );

    assert_eq!(
        wire_event(&mut flow, "Playing", "OnExit").unwrap(),
        "playing_on_exit"
    );

    let bad_scene = wire_event(&mut flow, "Nope", "OnEnter").unwrap_err();
    assert!(bad_scene.contains("Title, Playing"), "{bad_scene}");

    let bad_ev = wire_event(&mut flow, "Title", "OnKey Space").unwrap_err();
    assert!(bad_ev.contains("OnEnter, OnUpdate and OnExit"), "{bad_ev}");
}
