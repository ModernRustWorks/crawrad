use super::*;

const SMALL: View = View {
    left: -2.0,
    top: -1.25,
    step: 0.03,
    width: 90,
    height: 70,
    limit: 300,
};

#[test]
fn the_middle_never_escapes_and_the_corner_does_at_once() {
    assert_eq!(processor::escape(0.0, 0.0, 500), 500);
    assert_eq!(processor::escape(-1.0, 0.0, 500), 500);
    assert_eq!(processor::escape(2.0, 2.0, 500), 1);
}

#[test]
fn every_line_is_in_its_place() {
    let turns = processor::count(SMALL);
    assert_eq!(turns.len(), SMALL.points());
    for (x, y) in [(0, 0), (89, 0), (0, 69), (44, 35), (89, 69)] {
        let alone = processor::escape(
            SMALL.left + SMALL.step * x as f32,
            SMALL.top + SMALL.step * y as f32,
            SMALL.limit,
        );
        assert_eq!(turns[y * 90 + x], alone, "{x}, {y}");
    }
    let nothing = View { width: 0, ..SMALL };
    assert!(processor::count(nothing).is_empty());
}

#[test]
fn closer_keeps_the_point_in_its_place_and_stops_at_the_finest() {
    let whole = View::whole(800, 600, 100);
    let near = whole.closer(200.0, 150.0, 2.0);
    let at = |view: View| (view.left + 200.0 * view.step, view.top + 150.0 * view.step);
    assert!((at(whole).0 - at(near).0).abs() < 1.0e-5);
    assert!((at(whole).1 - at(near).1).abs() < 1.0e-5);
    assert!(near.step < whole.step);
    let last = near.closer(0.0, 0.0, 1.0e9);
    assert!(last.is_finest() && !near.is_finest());
    let wide = whole.sized(1000, 600);
    assert_eq!(wide.left, whole.left - 100.0 * whole.step);
    assert_eq!((wide.top, wide.points()), (whole.top, 600_000));
}

/// Where there is no card there is nothing to compare, and the test says so.
#[test]
fn the_card_counts_the_same_as_the_processor() {
    match Card::open().expect("the card works") {
        Some(card) => assert_eq!(card.count(SMALL), Ok(processor::count(SMALL))),
        None => println!("there is no card to compare with"),
    }
}
