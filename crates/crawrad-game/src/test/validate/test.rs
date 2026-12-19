use crate::flow::{
    CollideHandler, Entity, Flow, Key, KeyHandler, Rect, Scene, Transition, Trigger, Visual,
};
use crate::validate::{Problem, validate};

fn sample_entity(name: &str, collides: bool) -> Entity {
    Entity {
        name: name.to_string(),
        rect: Rect {
            x: 0.0,
            y: 0.0,
            w: 10.0,
            h: 10.0,
        },
        visual: Visual::Box {
            color: "#ffffff".to_string(),
        },
        collides,
    }
}

fn sample_scene(name: &str) -> Scene {
    Scene {
        name: name.to_string(),
        entities: vec![sample_entity("player", true), sample_entity("wall", true)],
        on_enter: None,
        on_update: None,
        on_exit: None,
        on_key: Vec::new(),
        on_collide: Vec::new(),
        at: None,
    }
}

fn valid_flow() -> Flow {
    Flow {
        version: 1,
        start: "Title".to_string(),
        scenes: vec![sample_scene("Title"), sample_scene("Playing")],
        transitions: vec![Transition {
            from: "Title".to_string(),
            to: "Playing".to_string(),
            trigger: Trigger::Key(Key::Space),
        }],
    }
}

#[test]
fn valid_flow_has_no_problems() {
    assert!(validate(&valid_flow()).is_empty());
}

#[test]
fn problem_missing_start() {
    let mut flow = valid_flow();
    flow.start = String::new();
    assert!(validate(&flow).contains(&Problem::MissingStart));
}

#[test]
fn problem_unknown_start() {
    let mut flow = valid_flow();
    flow.start = "Nope".to_string();
    assert!(validate(&flow).contains(&Problem::UnknownStart {
        start: "Nope".to_string(),
    }));
}

#[test]
fn problem_unknown_transition_scene() {
    let mut flow = valid_flow();
    flow.transitions.push(Transition {
        from: "Playing".to_string(),
        to: "Credits".to_string(),
        trigger: Trigger::Key(Key::Enter),
    });
    assert!(validate(&flow).contains(&Problem::UnknownTransitionScene {
        from: "Playing".to_string(),
        to: "Credits".to_string(),
        unknown: "Credits".to_string(),
    }));
}

#[test]
fn problem_unreachable_scene_is_warning() {
    let mut flow = valid_flow();
    flow.scenes.push(sample_scene("Secret"));
    let problems = validate(&flow);
    let expected = Problem::UnreachableScene {
        scene: "Secret".to_string(),
    };
    assert!(problems.contains(&expected));
    assert!(expected.is_warning());
}

#[test]
fn problem_duplicate_scene() {
    let mut flow = valid_flow();
    flow.scenes.push(sample_scene("Title"));
    assert!(validate(&flow).contains(&Problem::DuplicateScene {
        scene: "Title".to_string(),
    }));
}

#[test]
fn problem_duplicate_entity() {
    let mut flow = valid_flow();
    flow.scenes[0].entities.push(sample_entity("player", false));
    assert!(validate(&flow).contains(&Problem::DuplicateEntity {
        scene: "Title".to_string(),
        entity: "player".to_string(),
    }));
}

#[test]
fn problem_duplicate_handler() {
    let mut flow = valid_flow();
    flow.scenes[0].on_enter = Some("shared_fn".to_string());
    flow.scenes[1].on_update = Some("shared_fn".to_string());
    assert!(validate(&flow).contains(&Problem::DuplicateHandler {
        handler: "shared_fn".to_string(),
    }));
}

#[test]
fn problem_invalid_identifier() {
    let mut flow = valid_flow();
    flow.scenes[0].on_key.push(KeyHandler {
        key: Key::Space,
        handler: "BadName".to_string(),
    });
    assert!(validate(&flow).contains(&Problem::InvalidIdentifier {
        kind: "handler",
        name: "BadName".to_string(),
    }));
}

#[test]
fn problem_unknown_collide_entity() {
    let mut flow = valid_flow();
    flow.scenes[1].on_collide.push(CollideHandler {
        a: "player".to_string(),
        b: "ghost".to_string(),
        handler: "hit_ghost".to_string(),
    });
    assert!(validate(&flow).contains(&Problem::UnknownCollideEntity {
        scene: "Playing".to_string(),
        handler: "hit_ghost".to_string(),
        entity: "ghost".to_string(),
    }));
}

#[test]
fn problem_non_colliding_entity() {
    let mut flow = valid_flow();
    flow.scenes[1].entities.push(sample_entity("hud", false));
    flow.scenes[1].on_collide.push(CollideHandler {
        a: "player".to_string(),
        b: "hud".to_string(),
        handler: "hit_hud".to_string(),
    });
    assert!(validate(&flow).contains(&Problem::NonCollidingEntity {
        scene: "Playing".to_string(),
        handler: "hit_hud".to_string(),
        entity: "hud".to_string(),
    }));
}

#[test]
fn problem_non_positive_timer() {
    let mut flow = valid_flow();
    flow.transitions.push(Transition {
        from: "Playing".to_string(),
        to: "Title".to_string(),
        trigger: Trigger::Timer(0.0),
    });
    assert!(validate(&flow).contains(&Problem::NonPositiveTimer {
        from: "Playing".to_string(),
        to: "Title".to_string(),
        seconds: 0.0,
    }));
}
