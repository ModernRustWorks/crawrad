use crate::{Flow, Key, add_entity, add_scene, scene_events, unwire_event, validate, wire_event};

fn piece(name: &str) -> crate::Entity {
    crate::Entity {
        name: name.to_string(),
        rect: crate::Rect {
            x: 0.0,
            y: 0.0,
            w: 40.0,
            h: 40.0,
        },
        visual: crate::Visual::Box {
            color: "#ffffff".to_string(),
        },
        collides: false,
    }
}

fn play() -> Flow {
    let mut flow = Flow {
        version: 1,
        start: String::new(),
        scenes: Vec::new(),
        transitions: Vec::new(),
    };
    add_scene(&mut flow, Some("Play")).unwrap();
    add_entity(&mut flow, "Play", piece("player")).unwrap();
    add_entity(&mut flow, "Play", piece("coin")).unwrap();
    flow
}

#[test]
fn a_key_and_a_collision_are_written_as_they_are_said() {
    let mut flow = play();
    for said in ["Key Left", "left", "OnKey Left"] {
        let handler = wire_event(&mut flow, "Play", said).unwrap();
        assert_eq!(handler, "play_on_key_left");
    }
    for said in [
        "player hits coin",
        "coin hits player",
        "OnCollide player\u{00d7}coin",
    ] {
        let handler = wire_event(&mut flow, "Play", said).unwrap();
        assert_eq!(handler, "play_on_player_hits_coin");
    }
    let scene = &flow.scenes[0];
    assert_eq!((scene.on_key.len(), scene.on_collide.len()), (1, 1));
    assert_eq!(scene.on_key[0].key, Key::Left);
    assert!(scene.entities.iter().all(|e| e.collides));
    // The events bring no problem that the scene did not have.
    assert_eq!(validate(&flow), validate(&play()));
}

#[test]
fn what_is_not_an_event_is_refused_with_the_way_to_write_it() {
    let mut flow = play();
    let mut said = |event| wire_event(&mut flow, "Play", event).unwrap_err();
    assert!(said("Key Q").contains("`Key Left` or `player hits coin`"));
    assert!(said("player hits wall").contains("it has player, coin"));
    assert!(said("coin hits coin").contains("itself"));
    assert!(said("").contains("Key Left"));
}

#[test]
fn every_row_of_the_inspector_can_lose_its_handler() {
    let mut flow = play();
    for event in ["OnEnter", "OnUpdate", "OnExit", "Key A", "player hits coin"] {
        wire_event(&mut flow, "Play", event).unwrap();
    }
    for row in scene_events(&flow, 0) {
        unwire_event(&mut flow, "Play", &row.label).unwrap();
        assert!(unwire_event(&mut flow, "Play", &row.label).is_err());
    }
    assert!(scene_events(&flow, 0).iter().all(|r| r.handler.is_none()));
}
