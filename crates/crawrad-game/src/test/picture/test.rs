use crate::flow::{
    CollideHandler, Entity, Flow, Key, KeyHandler, Rect, Scene, Transition, Trigger, Visual,
};
use crate::picture::{picture, scene_events, scene_file};

const PONG_FLOW: &str = include_str!("../../../../../examples/games/pong/pong/pong.crawflow");

fn empty_scene(name: &str) -> Scene {
    Scene {
        name: name.to_string(),
        entities: Vec::new(),
        on_enter: None,
        on_update: None,
        on_exit: None,
        on_key: Vec::new(),
        on_collide: Vec::new(),
        at: None,
    }
}

fn box_entity(name: &str) -> Entity {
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
        collides: false,
    }
}

#[test]
fn pong_flow_ranks_and_back_arrow_and_stacked_labels() {
    let flow = Flow::from_json(PONG_FLOW).expect("valid pong.crawflow");
    let pic = picture(&flow, Some(1));

    assert_eq!(pic.nodes.len(), flow.scenes.len());
    assert_eq!(pic.nodes[0].rect.x, 120.0); // Title
    assert_eq!(pic.nodes[1].rect.x, 440.0); // Playing
    assert_eq!(pic.nodes[2].rect.x, 760.0); // GameOver
    assert!(pic.nodes[0].start);
    assert!(!pic.nodes[1].start);

    // GameOver -> Title is backward: points go below both boxes.
    let back = &pic.arrows[2];
    let max_box_bottom =
        (pic.nodes[0].rect.y + pic.nodes[0].rect.h).max(pic.nodes[2].rect.y + pic.nodes[2].rect.h);
    assert!(back.points.iter().any(|&(_, y)| y > max_box_bottom));
    assert_eq!(back.label, "Key Enter");

    // Second GameOver -> Title transition has a line of its own, 26 px down.
    let back2 = &pic.arrows[3];
    assert_eq!(back2.label, "After 3 s");
    assert_ne!(back.label_at, back2.label_at);
    assert!((back2.label_at.1 - back.label_at.1 - 26.0).abs() < 1e-6);

    assert_eq!(pic.panel_title(), "Playing Scene");
    let labels: Vec<&str> = pic.events().iter().map(|e| e.label.as_str()).collect();
    assert_eq!(
        labels,
        vec![
            "OnEnter",
            "OnUpdate",
            "OnExit",
            "OnCollide ball\u{00d7}left",
            "OnCollide ball\u{00d7}right",
            "If someone_won",
        ]
    );
}

#[test]
fn starter_loop_and_trigger_labels_and_self_loop() {
    let mut title = empty_scene("Title");
    title.on_enter = Some("enter_title".to_string());
    title.on_key.push(KeyHandler {
        key: Key::Space,
        handler: "start_game".to_string(),
    });
    let mut playing = empty_scene("Playing");
    playing.on_collide.push(CollideHandler {
        a: "ball".to_string(),
        b: "paddle".to_string(),
        handler: "bounce".to_string(),
    });
    let gameover = empty_scene("GameOver");

    let flow = Flow {
        version: 1,
        start: "Title".to_string(),
        scenes: vec![title, playing, gameover],
        transitions: vec![
            Transition {
                from: "Title".to_string(),
                to: "Playing".to_string(),
                trigger: Trigger::Key(Key::Space),
            },
            Transition {
                from: "Playing".to_string(),
                to: "Playing".to_string(),
                trigger: Trigger::Timer(1.5),
            },
            Transition {
                from: "Playing".to_string(),
                to: "GameOver".to_string(),
                trigger: Trigger::Condition("x".to_string()),
            },
            Transition {
                from: "GameOver".to_string(),
                to: "Title".to_string(),
                trigger: Trigger::Timer(3.0),
            },
        ],
    };

    let pic = picture(&flow, Some(0));
    assert_eq!(pic.nodes[0].rect.x, 120.0);
    assert_eq!(pic.nodes[1].rect.x, 440.0);
    assert_eq!(pic.nodes[2].rect.x, 760.0);
    assert_eq!(pic.nodes[2].lines, vec!["(empty)"]);
    // A scene drawn from code is not an empty one.
    assert_eq!(pic.nodes[0].lines, vec!["2 events in code"]);
    assert_eq!(pic.nodes[1].lines, vec!["1 event in code"]);

    assert_eq!(pic.arrows[0].label, "Key Space");
    assert_eq!(pic.arrows[1].label, "After 1.5 s");
    assert_eq!(pic.arrows[2].label, "If x");
    assert_eq!(pic.arrows[3].label, "After 3 s");

    // Self-loop has 4 points, middle two above the box's top edge.
    let self_loop = &pic.arrows[1];
    assert_eq!(self_loop.points.len(), 4);
    let box_top = pic.nodes[1].rect.y;
    assert!(self_loop.points[1].1 < box_top);
    assert!(self_loop.points[2].1 < box_top);

    // scene_events order and out-of-range
    let rows = scene_events(&flow, 0);
    let ev0: Vec<&str> = rows.iter().map(|e| e.label.as_str()).collect();
    assert_eq!(ev0, vec!["OnEnter", "OnUpdate", "OnExit", "OnKey Space"]);
    assert!(scene_events(&flow, 99).is_empty());
}

#[test]
fn entity_lines_truncate_text_and_cap_at_four() {
    let mut s = empty_scene("Busy");
    s.entities.push(Entity {
        name: "banner".to_string(),
        rect: Rect {
            x: 0.0,
            y: 0.0,
            w: 10.0,
            h: 10.0,
        },
        visual: Visual::Text {
            text: "1234567890123456789012345".to_string(),
            size: 16.0,
            color: "#ffffff".to_string(),
        },
        collides: false,
    });
    for i in 1..6 {
        s.entities.push(box_entity(&format!("e{i}")));
    }
    let flow = Flow {
        version: 1,
        start: "Busy".to_string(),
        scenes: vec![s],
        transitions: Vec::new(),
    };
    let pic = picture(&flow, None);
    assert_eq!(pic.nodes[0].lines.len(), 4);
    assert_eq!(
        pic.nodes[0].lines[0],
        "Text \"1234567890123456789012\u{2026}\""
    );
    assert_eq!(pic.nodes[0].lines[1], "Box e1");
    assert_eq!(pic.nodes[0].lines[2], "Box e2");
    assert_eq!(pic.nodes[0].lines[3], "+3 more");
}

#[test]
fn scene_file_uses_snake_case() {
    assert_eq!(scene_file("GameOver"), "src/game/game_over.rs");
    assert_eq!(scene_file("Title"), "src/game/title.rs");
}

#[test]
fn scene_with_at_uses_saved_position() {
    let mut title = empty_scene("Title");
    title.at = Some((300.0, 220.0));
    let flow = Flow {
        version: 1,
        start: "Title".to_string(),
        scenes: vec![title, empty_scene("Playing")],
        transitions: Vec::new(),
    };
    let pic = picture(&flow, None);
    assert_eq!(pic.nodes[0].rect.x, 300.0);
    assert_eq!(pic.nodes[0].rect.y, 220.0);
    assert_eq!(pic.nodes[1].rect.x, 440.0);
}

/// Every line and every label of a finished game can be told from the others.
#[test]
fn a_whole_game_has_no_line_or_label_over_another() {
    const DUSK: &str =
        include_str!("../../../../../examples/games/dusk_drive/dusk_drive/dusk_drive.crawflow");
    let pic = picture(&Flow::from_json(DUSK).expect("a flow"), None);
    let pill = |i: usize| {
        let a = &pic.arrows[i];
        let w = crawrad_flow_view::pill_width(&a.label);
        (a.label_at.0 - w / 2.0, a.label_at.1 - 10.0, w, 20.0)
    };
    let apart = |a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)| {
        a.0 + a.2 <= b.0 || b.0 + b.2 <= a.0 || a.1 + a.3 <= b.1 || b.1 + b.3 <= a.1
    };
    // A segment as a box, without its ends: there it touches a scene, or turns.
    let segments = |i: usize| {
        let ps = &pic.arrows[i].points;
        let boxed = |s: &[(f64, f64)]| {
            let ((ax, ay), (bx, by)) = (s[0], s[1]);
            let (x, y) = (ax.min(bx), ay.min(by));
            let (w, h) = ((ax - bx).abs(), (ay - by).abs());
            if w > h {
                (x + 1.0, y, (w - 2.0).max(0.0), 0.1)
            } else {
                (x, y + 1.0, 0.1, (h - 2.0).max(0.0))
            }
        };
        ps.windows(2).map(boxed).collect::<Vec<_>>()
    };
    for i in 0..pic.arrows.len() {
        let name = &pic.arrows[i].label;
        for node in &pic.nodes {
            let r = (node.rect.x, node.rect.y, node.rect.w, node.rect.h);
            assert!(apart(pill(i), r), "{i} {name} over {}", node.title);
            for s in segments(i) {
                assert!(apart(s, r), "{i} {name} crosses {}", node.title);
            }
        }
        for j in (0..pic.arrows.len()).filter(|&j| j != i) {
            assert!(apart(pill(i), pill(j)), "{i} {name} over label {j}");
            // Two that leave by the same dot fork from one stem.
            let fork = pic.arrows[i].from == pic.arrows[j].from;
            for s in segments(i) {
                let clear = segments(j).iter().all(|&t| {
                    let along = (s.2 > s.3) == (t.2 > t.3);
                    !along || apart(s, t)
                });
                assert!(fork || clear, "{i} {name} shares a line with {j}");
            }
        }
    }
}
