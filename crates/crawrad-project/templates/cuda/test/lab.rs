use super::*;

fn small() -> Lab {
    let mut lab = Lab::default();
    lab.whole(60, 40, 200);
    lab
}

#[test]
fn without_a_card_the_processor_draws_even_when_the_card_is_chosen() {
    let mut lab = small();
    lab.who = Who::Card;
    let picture = lab.draw().expect("a picture");
    assert_eq!(picture.len(), 60 * 40);
    assert!(lab.processor_took.is_some() && lab.card_took.is_none());
    assert_eq!(lab.compare(), Ok(picture));
    assert_eq!((lab.same, lab.times_faster()), (None, None));
}

#[test]
fn how_many_times_faster_is_one_time_over_the_other() {
    let mut lab = small();
    lab.processor_took = Some(Duration::from_millis(400));
    lab.card_took = Some(Duration::from_millis(8));
    let times = lab.times_faster().expect("both counted");
    assert!((times - 50.0).abs() < 1.0e-6);
}

#[test]
fn the_dive_goes_to_the_bottom_and_starts_again() {
    let mut lab = small();
    let start = lab.view.expect("a view");
    let mut steps = 0;
    while !lab.view.is_some_and(|view| view.is_finest()) {
        lab.dive();
        steps += 1;
        assert!(steps < 1000, "it never gets there");
    }
    let view = lab.view.expect("a view");
    let middle = view.left + view.step * 30.0;
    assert!((middle - DEEP.0).abs() < view.step * 30.0, "it is in sight");
    lab.dive();
    assert_eq!(lab.view, Some(start));
}

#[test]
fn the_points_that_never_escape_are_dark_and_the_others_opaque() {
    let picture = colours(&[0, 5, 200], 200);
    assert_eq!(picture[2], 0xFF0B_1020);
    assert!(picture.iter().all(|colour| colour >> 24 == 0xFF));
    assert_ne!(picture[0], picture[1]);
}
