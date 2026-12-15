//! The history graph's lanes, for the shapes a history really has.

use super::*;

fn sketches(nodes: &[Node]) -> Vec<(String, String)> {
    rows(nodes).iter().map(Row::sketch).collect()
}

fn node(hash: &str, parents: &[&str]) -> Node {
    (
        hash.to_string(),
        parents.iter().map(|p| p.to_string()).collect(),
    )
}

#[test]
fn a_straight_history_is_one_lane_that_ends_at_the_root() {
    let got = sketches(&[node("c", &["b"]), node("b", &["a"]), node("a", &[])]);
    assert_eq!(got[0], ("●".to_string(), "│".to_string()));
    assert_eq!(got[1], ("●".to_string(), "│".to_string()));
    assert_eq!(
        got[2],
        ("●".to_string(), String::new()),
        "nothing goes on under the root"
    );
}

#[test]
fn a_merge_opens_a_lane_and_the_fork_point_closes_it() {
    // m merges b into a line whose other parent is a; b was cut from a.
    let got = sketches(&[node("m", &["a", "b"]), node("b", &["a"]), node("a", &[])]);
    assert_eq!(got[0], ("●─╮".to_string(), "│ │".to_string()), "{got:?}");
    assert_eq!(got[1], ("│ ●".to_string(), "│ │".to_string()), "{got:?}");
    assert_eq!(got[2], ("●─╯".to_string(), String::new()), "{got:?}");
}

#[test]
fn a_stroke_crossing_a_lane_crosses_it() {
    // x merges z while a lane for y runs between them.
    let got = sketches(&[
        node("w", &["x", "y"]),
        node("x", &["p", "z"]),
        node("y", &["p"]),
        node("z", &["p"]),
        node("p", &[]),
    ]);
    assert_eq!(got[0].0, "●─╮");
    assert_eq!(got[1].0, "●─┼─╮", "{got:?}");
    assert_eq!(
        got[4].0, "●─┴─╯",
        "two lanes end in p, one past the other: {got:?}"
    );
}

#[test]
fn a_parent_past_the_window_keeps_its_lane_open() {
    // Only the newest commits are listed: the oldest one's parent is not.
    let got = sketches(&[node("b", &["a"]), node("a", &["older"])]);
    assert_eq!(got[1], ("●".to_string(), "│".to_string()));
}

#[test]
fn parents_are_read_as_git_writes_them() {
    let said = "m\u{1f}a b\0\nb\u{1f}a\0\na\u{1f}\0";
    let nodes = crate::log::parse_parents(said);
    assert_eq!(
        nodes,
        vec![node("m", &["a", "b"]), node("b", &["a"]), node("a", &[])]
    );
}

#[test]
fn a_row_says_what_crosses_each_half_for_the_panel_to_draw() {
    let got = rows(&[node("m", &["a", "b"]), node("b", &["a"]), node("a", &[])]);
    assert_eq!(
        got[0],
        Row {
            width: 2,
            node: 0,
            up: vec![],
            down: vec![0, 1],
            joins: vec![1]
        }
    );
    assert_eq!(
        got[1],
        Row {
            width: 2,
            node: 1,
            up: vec![0, 1],
            down: vec![0, 1],
            joins: vec![]
        }
    );
    assert_eq!(
        got[2],
        Row {
            width: 2,
            node: 0,
            up: vec![0, 1],
            down: vec![],
            joins: vec![1]
        }
    );
}
