//! The colour window: one for the whole program, so one test walks it all.

use super::*;

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

fn pick_blue() {
    with_open(|m| m.pick(Color::rgb(0, 0, 255)));
}

#[test]
fn the_window_answers_who_asked() {
    let (first, second) = (PendingColor::default(), PendingColor::default());
    assert!(!close(ModalResult::Ok), "nothing is open yet");

    // OK brings the colour chosen in it, once.
    first.open("", RED);
    assert_eq!(with_open(|m| m.title.clone()).as_deref(), Some("Color"));
    pick_blue();
    assert!(close(ModalResult::Ok));
    assert_eq!(first.take(), Some((ModalResult::Ok, BLUE)));
    assert_eq!(first.take(), None);

    // Cancel brings the colour it opened on, whatever was tried.
    first.open("Line", RED);
    pick_blue();
    assert_eq!(
        with_open(|m| m.recent.clone()),
        Some(vec![Color::rgb(0, 0, 255)])
    );
    close(ModalResult::Cancel);
    assert_eq!(first.take(), Some((ModalResult::Cancel, RED)));

    // Another component asks: the first is told it was cancelled.
    first.open("", RED);
    second.open("", BLUE);
    assert_eq!(first.take(), Some((ModalResult::Cancel, RED)));
    assert_eq!(second.take(), None);

    // With no person at it.
    assert!(close_with("#336699"));
    let chosen = [0x33, 0x66, 0x99, 255];
    assert_eq!(second.take(), Some((ModalResult::Ok, chosen)));
    for no_colour in ["", "blue-ish"] {
        second.open("", BLUE);
        close_with(no_colour);
        assert_eq!(second.take(), Some((ModalResult::Cancel, BLUE)));
    }
}
