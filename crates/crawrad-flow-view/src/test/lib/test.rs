use crate::{FlowArrow, FlowNode, FlowPicture, FlowRect};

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
        }],
        ..Default::default()
    };
    assert_eq!(pic.extent(), (460.0, 260.0));
}
