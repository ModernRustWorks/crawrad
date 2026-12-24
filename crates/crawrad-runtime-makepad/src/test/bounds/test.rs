use super::*;

fn held(left: bool, top: bool, right: bool, bottom: bool) -> Anchors {
    Anchors {
        left,
        top,
        right,
        bottom,
    }
}

/// A panel over the whole form with a button at its foot, and a still label.
fn designed() -> [Designed; 3] {
    let one = |parent, bounds, anchors| Designed {
        parent,
        bounds,
        anchors,
    };
    [
        one(None, [0.0, 0.0, 400.0, 300.0], held(true, true, true, true)),
        one(
            Some(0),
            [300.0, 260.0, 90.0, 30.0],
            held(false, false, true, true),
        ),
        one(
            None,
            [10.0, 10.0, 50.0, 20.0],
            held(true, true, false, false),
        ),
    ]
}

fn start() -> ([Designed; 3], [Box4; 3], Bounds) {
    let designed = designed();
    (designed, designed.map(|one| one.bounds), Bounds::default())
}

#[test]
fn nothing_moves_until_something_does() {
    let (designed, mut boxes, mut bounds) = start();
    assert!(bounds.follow(&mut boxes, &designed).is_empty());
}

#[test]
fn what_a_panel_holds_follows_it_and_comes_back() {
    let (designed, mut boxes, mut bounds) = start();
    bounds.form_grew(dvec2(100.0, 50.0));
    assert_eq!(bounds.follow(&mut boxes, &designed), [0, 1]);
    assert_eq!(boxes[0], [0.0, 0.0, 500.0, 350.0]);
    assert_eq!(boxes[1], [400.0, 310.0, 90.0, 30.0]);
    assert!(bounds.follow(&mut boxes, &designed).is_empty(), "only once");
    bounds.form_grew(dvec2(-450.0, 0.0));
    bounds.follow(&mut boxes, &designed);
    bounds.form_grew(dvec2(0.0, 0.0));
    bounds.follow(&mut boxes, &designed);
    assert_eq!(boxes, designed.map(|one| one.bounds));
}

#[test]
fn the_code_of_the_user_has_the_last_word() {
    let (designed, mut boxes, mut bounds) = start();
    boxes[0][2] = 200.0;
    assert_eq!(bounds.follow(&mut boxes, &designed), [0, 1]);
    assert_eq!(boxes[1][0], 100.0, "the button follows the panel");
    // Both at once: each is where the code said
    boxes[0][2] = 300.0;
    boxes[1][0] = 7.0;
    bounds.follow(&mut boxes, &designed);
    assert_eq!((boxes[0][2], boxes[1][0]), (300.0, 7.0));
    // And it goes on from there
    bounds.form_grew(dvec2(10.0, 0.0));
    bounds.follow(&mut boxes, &designed);
    assert_eq!((boxes[0][2], boxes[1][0]), (310.0, 17.0));
}
