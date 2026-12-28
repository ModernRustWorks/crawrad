use crate::entity::{add_entity, order_entity, remove_entity, set_entity};
use crate::flow::{CollideHandler, Entity, Flow, Rect, Scene, Visual};
use crate::validate::validate;

fn a_box(name: &str) -> Entity {
    Entity {
        name: name.to_string(),
        rect: Rect {
            x: 10.0,
            y: 20.0,
            w: 80.0,
            h: 40.0,
        },
        visual: Visual::Box {
            color: "#ff8800".to_string(),
        },
        collides: true,
    }
}

fn a_text(name: &str) -> Entity {
    Entity {
        visual: Visual::Text {
            text: "Ready".to_string(),
            size: 32.0,
            color: "#ffffff".to_string(),
        },
        collides: false,
        ..a_box(name)
    }
}

fn game() -> Flow {
    let scene = Scene {
        name: "Title".to_string(),
        ..Scene::default()
    };
    Flow {
        version: 1,
        start: "Title".to_string(),
        scenes: vec![scene],
        transitions: Vec::new(),
    }
}

/// `ball` hits `wall`.
fn game_with_a_hit() -> Flow {
    let mut flow = game();
    for name in ["ball", "wall", "floor"] {
        add_entity(&mut flow, "Title", a_box(name)).unwrap();
    }
    flow.scenes[0].on_collide.push(CollideHandler {
        a: "ball".to_string(),
        b: "wall".to_string(),
        handler: "ball_hits_wall".to_string(),
    });
    flow
}

fn names(flow: &Flow) -> Vec<&str> {
    flow.scenes[0]
        .entities
        .iter()
        .map(|e| e.name.as_str())
        .collect()
}

#[test]
fn a_piece_with_no_name_takes_the_first_that_is_free() {
    let mut flow = game();
    let mut glass = a_box("");
    glass.visual = Visual::Box {
        color: "#ff880080".to_string(),
    };
    assert_eq!(add_entity(&mut flow, "Title", glass).unwrap(), "box1");
    assert_eq!(add_entity(&mut flow, "Title", a_box("")).unwrap(), "box2");
    assert_eq!(add_entity(&mut flow, "Title", a_text("")).unwrap(), "text1");
    remove_entity(&mut flow, "Title", "box1").unwrap();
    assert_eq!(add_entity(&mut flow, "Title", a_box("")).unwrap(), "box1");
    assert!(validate(&flow).is_empty());
}

#[test]
fn a_wrong_piece_is_refused_and_nothing_changes() {
    let mut flow = game_with_a_hit();
    let before = flow.clone();
    let sized = |w, h| Entity {
        rect: Rect {
            x: 0.0,
            y: 0.0,
            w,
            h,
        },
        ..a_box("new")
    };
    let colored = |c: &str| Entity {
        visual: Visual::Box {
            color: c.to_string(),
        },
        ..a_box("new")
    };
    let lettered = |size| Entity {
        visual: Visual::Text {
            text: String::new(),
            size,
            color: "#ffffff".to_string(),
        },
        ..a_box("new")
    };
    for (piece, says) in [
        (a_box("ball"), "already has a piece named `ball`"),
        (a_box("Big Ball"), "snake_case"),
        (a_box("move"), "snake_case"),
        (sized(0.0, 10.0), "above zero"),
        (sized(10.0, f64::NAN), "above zero"),
        (colored("red"), "#rrggbb"),
        (colored("#12345"), "#rrggbb"),
        (colored("#12345g"), "#rrggbb"),
        (lettered(0.0), "above zero"),
    ] {
        let added = add_entity(&mut flow, "Title", piece.clone()).unwrap_err();
        assert!(added.contains(says), "{added}");
        let set = set_entity(&mut flow, "Title", "floor", piece).unwrap_err();
        assert!(set.contains(says), "{set}");
        assert_eq!(flow, before);
    }
}

#[test]
fn a_new_name_is_followed_by_the_collisions() {
    let mut flow = game_with_a_hit();
    set_entity(&mut flow, "Title", "ball", a_box("puck")).unwrap();
    assert_eq!(names(&flow), ["puck", "wall", "floor"]);
    let hit = &flow.scenes[0].on_collide[0];
    assert_eq!((hit.a.as_str(), hit.b.as_str()), ("puck", "wall"));
    assert!(validate(&flow).is_empty());
}

#[test]
fn a_piece_in_a_collision_goes_on_colliding() {
    let mut flow = game_with_a_hit();
    let still = |name: &str| Entity {
        collides: false,
        ..a_box(name)
    };
    let why = set_entity(&mut flow, "Title", "wall", still("wall")).unwrap_err();
    assert!(why.contains("ball_hits_wall"), "{why}");
    assert!(flow.scenes[0].entities[1].collides);
    set_entity(&mut flow, "Title", "floor", still("floor")).unwrap();
    assert!(!flow.scenes[0].entities[2].collides);
}

#[test]
fn removing_a_piece_removes_its_collisions() {
    let mut flow = game_with_a_hit();
    remove_entity(&mut flow, "Title", "floor").unwrap();
    assert_eq!(flow.scenes[0].on_collide.len(), 1);
    remove_entity(&mut flow, "Title", "wall").unwrap();
    assert!(flow.scenes[0].on_collide.is_empty());
    assert_eq!(names(&flow), ["ball"]);
    assert!(validate(&flow).is_empty());
}

#[test]
fn the_order_is_what_is_drawn_first() {
    let mut flow = game_with_a_hit();
    order_entity(&mut flow, "Title", "floor", 0).unwrap();
    assert_eq!(names(&flow), ["floor", "ball", "wall"]);
    order_entity(&mut flow, "Title", "floor", 99).unwrap();
    assert_eq!(names(&flow), ["ball", "wall", "floor"]);
}

#[test]
fn a_piece_or_a_scene_that_is_not_there_is_said() {
    let mut flow = game_with_a_hit();
    let why = remove_entity(&mut flow, "Title", "sun").unwrap_err();
    assert!(why.contains("ball, wall, floor"), "{why}");
    let why = order_entity(&mut flow, "Nowhere", "ball", 0).unwrap_err();
    assert!(why.contains("Title"), "{why}");
}
