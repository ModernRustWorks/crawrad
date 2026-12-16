use super::{Gesture, SwipeDirection, TouchInput, TouchRecogniser};

#[test]
fn tap_within_threshold_fires_tap() {
    let mut r = TouchRecogniser::default();
    assert_eq!(
        r.feed(TouchInput::Down {
            x: 100.0,
            y: 100.0,
            time: 1.0
        }),
        None
    );
    assert_eq!(
        r.feed(TouchInput::Move {
            x: 104.0,
            y: 103.0,
            time: 1.1
        }),
        None
    );
    assert_eq!(
        r.feed(TouchInput::Up {
            x: 105.0,
            y: 104.0,
            time: 1.2
        }),
        Some(Gesture::Tap)
    );
}

#[test]
fn long_press_fires_once_on_move_and_suppresses_tap_on_up() {
    let mut r = TouchRecogniser::default();
    assert_eq!(
        r.feed(TouchInput::Down {
            x: 50.0,
            y: 50.0,
            time: 0.0
        }),
        None
    );
    assert_eq!(
        r.feed(TouchInput::Move {
            x: 52.0,
            y: 51.0,
            time: 0.5
        }),
        Some(Gesture::LongPress)
    );
    assert_eq!(
        r.feed(TouchInput::Up {
            x: 52.0,
            y: 51.0,
            time: 0.6
        }),
        None
    );
}

#[test]
fn long_press_fires_on_up_when_no_move_occurred() {
    let mut r = TouchRecogniser::default();
    r.feed(TouchInput::Down {
        x: 50.0,
        y: 50.0,
        time: 0.0,
    });
    assert_eq!(
        r.feed(TouchInput::Up {
            x: 55.0,
            y: 55.0,
            time: 0.55
        }),
        Some(Gesture::LongPress)
    );
}

#[test]
fn moving_at_least_10px_cancels_long_press() {
    let mut r = TouchRecogniser::default();
    r.feed(TouchInput::Down {
        x: 50.0,
        y: 50.0,
        time: 0.0,
    });
    assert_eq!(
        r.feed(TouchInput::Move {
            x: 60.0,
            y: 50.0,
            time: 0.3
        }),
        None
    );
    assert_eq!(
        r.feed(TouchInput::Up {
            x: 50.0,
            y: 50.0,
            time: 0.6
        }),
        None
    );
}

#[test]
fn swipe_directions_and_thresholds() {
    let cases = [
        (
            (0.0, 0.0),
            (-48.0, 0.0),
            0.3,
            Some(Gesture::Swipe(SwipeDirection::Left)),
        ),
        (
            (0.0, 0.0),
            (48.0, 24.0),
            0.3,
            Some(Gesture::Swipe(SwipeDirection::Right)),
        ),
        (
            (0.0, 0.0),
            (0.0, -50.0),
            0.6,
            Some(Gesture::Swipe(SwipeDirection::Up)),
        ),
        (
            (0.0, 0.0),
            (10.0, 60.0),
            0.2,
            Some(Gesture::Swipe(SwipeDirection::Down)),
        ),
        // Too short
        ((0.0, 0.0), (47.9, 0.0), 0.2, None),
        // Too diagonal (ratio < 2)
        ((0.0, 0.0), (50.0, 26.0), 0.2, None),
        // Too slow (> 0.6s)
        ((0.0, 0.0), (80.0, 0.0), 0.61, None),
    ];
    for ((sx, sy), (ex, ey), dt, expected) in cases {
        let mut r = TouchRecogniser::default();
        r.feed(TouchInput::Down {
            x: sx,
            y: sy,
            time: 0.0,
        });
        assert_eq!(
            r.feed(TouchInput::Up {
                x: ex,
                y: ey,
                time: dt
            }),
            expected,
            "start=({sx},{sy}) end=({ex},{ey}) dt={dt}"
        );
    }
}

#[test]
fn platform_long_press_suppresses_tap_on_up() {
    let mut r = TouchRecogniser::default();
    r.feed(TouchInput::Down {
        x: 20.0,
        y: 20.0,
        time: 0.0,
    });
    assert!(r.trigger_long_press(22.0, 21.0));
    assert!(!r.trigger_long_press(22.0, 21.0));
    assert_eq!(
        r.feed(TouchInput::Up {
            x: 22.0,
            y: 21.0,
            time: 0.7
        }),
        None
    );
}
