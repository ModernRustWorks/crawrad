use crate::{FlowArrow, FlowNode, FlowPicture, FlowRect, PORT_RADIUS, pill_width};

#[test]
fn rect_contains_includes_edges_and_excludes_outside() {
    let r = FlowRect {
        x: 10.0,
        y: 20.0,
        w: 100.0,
        h: 50.0,
    };
    assert!(r.contains(10.0, 20.0));
    assert!(r.contains(110.0, 70.0));
    assert!(r.contains(50.0, 40.0));
    assert!(!r.contains(9.9, 20.0));
    assert!(!r.contains(110.1, 70.0));
    assert!(!r.contains(50.0, 19.9));
    assert!(!r.contains(50.0, 70.1));
}

#[test]
fn node_at_picks_last_overlapping_node() {
    let pic = FlowPicture {
        nodes: vec![
            FlowNode {
                rect: FlowRect {
                    x: 0.0,
                    y: 0.0,
                    w: 100.0,
                    h: 100.0,
                },
                title: "First".to_string(),
                ..Default::default()
            },
            FlowNode {
                rect: FlowRect {
                    x: 50.0,
                    y: 50.0,
                    w: 100.0,
                    h: 100.0,
                },
                title: "Second".to_string(),
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    assert_eq!(pic.node_at(10.0, 10.0), Some(0));
    assert_eq!(pic.node_at(75.0, 75.0), Some(1));
    assert_eq!(pic.node_at(160.0, 160.0), None);
}

#[test]
fn extent_of_empty_picture_is_margin_only() {
    let pic = FlowPicture::default();
    assert_eq!(pic.extent(), (60.0, 60.0));
}

#[test]
fn extent_includes_nodes_and_arrows_plus_margin() {
    let pic = FlowPicture {
        nodes: vec![FlowNode {
            rect: FlowRect {
                x: 120.0,
                y: 60.0,
                w: 220.0,
                h: 90.0,
            },
            ..Default::default()
        }],
        arrows: vec![FlowArrow {
            points: vec![(340.0, 105.0), (400.0, 200.0)],
            label: "Key Space".to_string(),
            label_at: (370.0, 150.0),
            ..Default::default()
        }],
        ..Default::default()
    };
    assert_eq!(pic.extent(), (460.0, 260.0));
}

#[test]
fn route_arrows_handles_forward_backward_vertical_self_and_stacking() {
    let mut pic = FlowPicture {
        nodes: vec![
            FlowNode {
                rect: FlowRect {
                    x: 100.0,
                    y: 100.0,
                    w: 220.0,
                    h: 80.0,
                },
                ..Default::default()
            },
            FlowNode {
                rect: FlowRect {
                    x: 420.0,
                    y: 160.0,
                    w: 220.0,
                    h: 80.0,
                },
                ..Default::default()
            },
            FlowNode {
                rect: FlowRect {
                    x: 150.0,
                    y: 260.0,
                    w: 220.0,
                    h: 80.0,
                },
                ..Default::default()
            },
        ],
        arrows: vec![
            FlowArrow {
                from: 0,
                to: 1,
                label: "Fwd".into(),
                ..Default::default()
            },
            FlowArrow {
                from: 1,
                to: 0,
                label: "Back1".into(),
                ..Default::default()
            },
            FlowArrow {
                from: 1,
                to: 0,
                label: "Back2".into(),
                ..Default::default()
            },
            FlowArrow {
                from: 0,
                to: 2,
                label: "Vert".into(),
                ..Default::default()
            },
            FlowArrow {
                from: 0,
                to: 0,
                label: "Self".into(),
                ..Default::default()
            },
        ],
        ..Default::default()
    };

    pic.route_arrows();

    // Forward with different y uses elbow.
    assert_eq!(pic.arrows[0].points.len(), 4);
    assert_eq!(pic.arrows[0].points[0], (320.0, 140.0));
    assert_eq!(pic.arrows[0].points[3], (420.0, 200.0));

    // Backward goes below both boxes, the second on its own line.
    let max_bottom = 180.0_f64.max(240.0);
    assert!(pic.arrows[1].points.iter().any(|&(_, y)| y > max_bottom));
    assert!((pic.arrows[2].label_at.1 - pic.arrows[1].label_at.1 - 26.0).abs() < 1e-6);

    // Overlapping X -> vertical.
    assert_eq!(pic.arrows[3].points, vec![(235.0, 180.0), (235.0, 260.0)]);

    // Self-loop goes above the box.
    assert_eq!(pic.arrows[4].points.len(), 4);
    assert!(pic.arrows[4].points[1].1 < 100.0);
}

#[test]
fn backward_arrow_runs_under_a_box_standing_in_its_way() {
    let node = |x: f64, y: f64| FlowNode {
        rect: FlowRect {
            x,
            y,
            w: 220.0,
            h: 60.0,
        },
        ..Default::default()
    };
    // GameOver (right) back to Title (left), with a box below and between them.
    let mut pic = FlowPicture {
        nodes: vec![node(100.0, 60.0), node(700.0, 60.0), node(400.0, 300.0)],
        arrows: vec![FlowArrow {
            from: 1,
            to: 0,
            ..Default::default()
        }],
        ..Default::default()
    };
    pic.route_arrows();
    let run_y = pic.arrows[0].points[1].1;
    assert!(
        run_y > 360.0,
        "the run at y={run_y} crosses the box at 300..360"
    );
    assert_eq!(pic.arrows[0].label_at.1, run_y);
}

#[test]
fn port_at_hits_within_radius_plus_margin_and_misses_outside() {
    let pic = FlowPicture {
        nodes: vec![FlowNode {
            rect: FlowRect {
                x: 100.0,
                y: 50.0,
                w: 200.0,
                h: 80.0,
            },
            title: "Title".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let (px, py) = pic.nodes[0].port();
    assert_eq!((px, py), (300.0, 90.0));
    assert_eq!(pic.port_at(px, py), Some(0));
    assert_eq!(pic.port_at(px + PORT_RADIUS + 2.5, py), Some(0));
    assert_eq!(pic.port_at(px + PORT_RADIUS + 4.0, py), None);
}

#[test]
fn arrow_at_hits_pill_or_line_and_misses_far_away() {
    let pic = FlowPicture {
        nodes: vec![
            FlowNode {
                title: "Title".into(),
                ..Default::default()
            },
            FlowNode {
                title: "Play".into(),
                ..Default::default()
            },
        ],
        arrows: vec![FlowArrow {
            from: 0,
            to: 1,
            points: vec![(100.0, 100.0), (300.0, 100.0)],
            label: "Key Space".into(),
            label_at: (200.0, 100.0),
        }],
        ..Default::default()
    };
    assert_eq!(pill_width("Key Space"), 9.0 * 6.8 + 16.0);
    // Pill hit (within 20px height, outside 5px line tolerance).
    assert_eq!(pic.arrow_at(200.0, 108.0), Some(0));
    // Line hit away from the pill.
    assert_eq!(pic.arrow_at(120.0, 104.0), Some(0));
    // Far away miss.
    assert_eq!(pic.arrow_at(120.0, 130.0), None);
}

#[test]
fn transition_title_and_panel_title_reflect_selected_arrow() {
    let mut pic = FlowPicture {
        nodes: vec![
            FlowNode {
                title: "Title".into(),
                ..Default::default()
            },
            FlowNode {
                title: "Play".into(),
                ..Default::default()
            },
        ],
        arrows: vec![FlowArrow {
            from: 0,
            to: 1,
            ..Default::default()
        }],
        selected: Some(0),
        selected_arrow: Some(0),
        ..Default::default()
    };
    assert_eq!(pic.transition_title(), "Transition Title \u{2192} Play");
    assert_eq!(pic.panel_title(), "Transition Title \u{2192} Play");
    pic.selected_arrow = None;
    assert_eq!(pic.transition_title(), "");
    assert_eq!(pic.panel_title(), "Title Scene");
}

#[test]
fn the_bounds_hold_every_scene() {
    let node = |x: f64, y: f64| FlowNode {
        rect: FlowRect {
            x,
            y,
            w: 100.0,
            h: 60.0,
        },
        ..FlowNode::default()
    };
    let picture = FlowPicture {
        nodes: vec![node(40.0, 30.0), node(500.0, 300.0)],
        ..FlowPicture::default()
    };
    let (left, top, right, bottom) = picture.bounds().expect("two scenes");
    assert!(left <= 40.0 && top <= 30.0);
    assert!(right >= 600.0 && bottom >= 360.0);
}

#[test]
fn scenes_out_of_line_are_joined_by_straight_lines() {
    let node = |x: f64, y: f64| FlowNode {
        rect: FlowRect {
            x,
            y,
            w: 220.0,
            h: 62.0,
        },
        ..FlowNode::default()
    };
    let arrow = |from, to| FlowArrow {
        from,
        to,
        label: "Key Space".into(),
        ..FlowArrow::default()
    };
    for shift in [-200.0, -20.0, 0.0, 35.0, 210.0] {
        let mut picture = FlowPicture {
            nodes: vec![node(400.0, 100.0), node(400.0 + shift, 400.0)],
            arrows: vec![arrow(0, 1), arrow(1, 0)],
            ..FlowPicture::default()
        };
        picture.route_arrows();
        for arrow in &picture.arrows {
            for pair in arrow.points.windows(2) {
                let straight = pair[0].0 == pair[1].0 || pair[0].1 == pair[1].1;
                assert!(straight, "{shift}: {:?}", arrow.points);
            }
        }
    }
}
