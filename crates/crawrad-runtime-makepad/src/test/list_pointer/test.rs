use std::cell::Cell;

use makepad_widgets::makepad_platform::event::{TouchPoint, TouchState, TouchUpdateEvent};
use makepad_widgets::*;

use crate::list_pointer::{ListPointer, ListPointerReader, scrolled};

fn touch(uid: u64, state: TouchState, y: f64) -> TouchPoint {
    TouchPoint {
        state,
        abs: dvec2(50.0, y),
        time: 0.0,
        uid,
        rotation_angle: 0.0,
        force: 1.0,
        radius: dvec2(1.0, 1.0),
        handled: Cell::new(Area::Empty),
        sweep_lock: Cell::new(Area::Empty),
    }
}

fn update(touches: Vec<TouchPoint>) -> Event {
    Event::TouchUpdate(TouchUpdateEvent {
        time: 0.0,
        window_id: CxWindowPool::id_zero(),
        modifiers: KeyModifiers::default(),
        touches,
    })
}

fn one(state: TouchState, y: f64) -> Event {
    update(vec![touch(7, state, y)])
}

#[test]
fn a_tap_picks_where_the_finger_left() {
    let mut reader = ListPointerReader::default();
    assert_eq!(reader.read(&one(TouchState::Start, 100.0), 20.0), None);
    assert_eq!(reader.read(&one(TouchState::Move, 104.0), 20.0), None);
    assert_eq!(
        reader.read(&one(TouchState::Stop, 104.0), 20.0),
        Some(ListPointer::Pick(dvec2(50.0, 104.0)))
    );
}

#[test]
fn the_release_of_the_tap_that_opened_the_list_picks_nothing() {
    let mut reader = ListPointerReader::default();
    assert_eq!(reader.read(&one(TouchState::Stop, 100.0), 20.0), None);
}

#[test]
fn a_drag_scrolls_row_by_row_and_never_picks() {
    let mut reader = ListPointerReader::default();
    let from = dvec2(50.0, 200.0);
    reader.read(&one(TouchState::Start, 200.0), 20.0);
    assert_eq!(
        reader.read(&one(TouchState::Move, 150.0), 20.0),
        Some(ListPointer::Scroll { from, rows: 2 })
    );
    // the half row left over counts for the next move
    assert_eq!(
        reader.read(&one(TouchState::Move, 140.0), 20.0),
        Some(ListPointer::Scroll { from, rows: 1 })
    );
    assert_eq!(
        reader.read(&one(TouchState::Move, 200.0), 20.0),
        Some(ListPointer::Scroll { from, rows: -3 })
    );
    // back where it began, and still not a tap
    assert_eq!(reader.read(&one(TouchState::Stop, 200.0), 20.0), None);
}

#[test]
fn a_second_finger_is_ignored_and_a_lost_one_is_forgotten() {
    let mut reader = ListPointerReader::default();
    reader.read(&one(TouchState::Start, 100.0), 20.0);
    let both = update(vec![
        touch(8, TouchState::Stop, 300.0),
        touch(7, TouchState::Stable, 100.0),
    ]);
    assert_eq!(reader.read(&both, 20.0), None);
    let other = update(vec![touch(8, TouchState::Start, 300.0)]);
    assert_eq!(reader.read(&other, 20.0), None);
    assert_eq!(reader.read(&one(TouchState::Stop, 100.0), 20.0), None);
}

#[test]
fn scrolling_stops_at_both_ends() {
    assert_eq!(scrolled(0, -3, 5, 12), 0);
    assert_eq!(scrolled(2, 3, 5, 12), 5);
    assert_eq!(scrolled(5, 9, 5, 12), 7);
    assert_eq!(scrolled(0, 2, 5, 3), 0);
}
