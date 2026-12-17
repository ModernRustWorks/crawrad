//! Pure touch gesture recogniser (tap, long press, swipe).

/// Direction of a swipe gesture (`OnSwipe`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwipeDirection {
    Left,
    Right,
    Up,
    Down,
}

/// Result of recognising a touch sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gesture {
    Tap,
    LongPress,
    Swipe(SwipeDirection),
}

/// A single touch sample in logical pixels and seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TouchInput {
    Down { x: f32, y: f32, time: f64 },
    Move { x: f32, y: f32, time: f64 },
    Up { x: f32, y: f32, time: f64 },
}

/// Minimum hold duration (in seconds) for a long press.
pub const LONG_PRESS_MIN_SECONDS: f64 = 0.5;
/// Maximum pointer travel (in logical px) allowed for a long press or tap.
pub const LONG_PRESS_MAX_TRAVEL_PX: f32 = 10.0;
/// Minimum travel along the dominant axis (in logical px) for a swipe.
pub const SWIPE_MIN_DISTANCE_PX: f32 = 48.0;
/// Maximum duration (in seconds) for a swipe.
pub const SWIPE_MAX_SECONDS: f64 = 0.6;
/// Minimum ratio between dominant and secondary axes for a swipe.
pub const SWIPE_AXIS_RATIO: f32 = 2.0;

/// Pure state machine that turns a sequence of [`TouchInput`] events into a [`Gesture`].
///
/// # Examples
///
/// ```
/// use crawrad_runtime::touch::{Gesture, SwipeDirection, TouchInput, TouchRecogniser};
///
/// let mut r = TouchRecogniser::default();
/// assert_eq!(r.feed(TouchInput::Down { x: 10.0, y: 10.0, time: 0.0 }), None);
/// assert_eq!(
///     r.feed(TouchInput::Up { x: 80.0, y: 12.0, time: 0.2 }),
///     Some(Gesture::Swipe(SwipeDirection::Right))
/// );
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TouchRecogniser {
    active: bool,
    start_x: f32,
    start_y: f32,
    start_time: f64,
    max_travel: f32,
    long_press_fired: bool,
}

impl TouchRecogniser {
    /// Creates a new idle recogniser.
    pub const fn new() -> Self {
        Self {
            active: false,
            start_x: 0.0,
            start_y: 0.0,
            start_time: 0.0,
            max_travel: 0.0,
            long_press_fired: false,
        }
    }

    /// Feeds one touch event and returns a recognised [`Gesture`], if any.
    pub fn feed(&mut self, input: TouchInput) -> Option<Gesture> {
        match input {
            TouchInput::Down { x, y, time } => {
                self.active = true;
                self.start_x = x;
                self.start_y = y;
                self.start_time = time;
                self.max_travel = 0.0;
                self.long_press_fired = false;
                None
            }
            TouchInput::Move { x, y, time } => {
                if !self.active {
                    return None;
                }
                let dist = (x - self.start_x).hypot(y - self.start_y);
                self.max_travel = self.max_travel.max(dist);
                if !self.long_press_fired
                    && time - self.start_time >= LONG_PRESS_MIN_SECONDS
                    && self.max_travel < LONG_PRESS_MAX_TRAVEL_PX
                {
                    self.long_press_fired = true;
                    return Some(Gesture::LongPress);
                }
                None
            }
            TouchInput::Up { x, y, time } => {
                if !self.active {
                    return None;
                }
                self.active = false;
                let dx = x - self.start_x;
                let dy = y - self.start_y;
                let dist = dx.hypot(dy);
                self.max_travel = self.max_travel.max(dist);
                if self.long_press_fired {
                    return None;
                }
                let elapsed = time - self.start_time;
                if elapsed >= LONG_PRESS_MIN_SECONDS && self.max_travel < LONG_PRESS_MAX_TRAVEL_PX {
                    self.long_press_fired = true;
                    return Some(Gesture::LongPress);
                }
                if let Some(dir) = classify_swipe(dx, dy, elapsed) {
                    return Some(Gesture::Swipe(dir));
                }
                if self.max_travel < LONG_PRESS_MAX_TRAVEL_PX {
                    return Some(Gesture::Tap);
                }
                None
            }
        }
    }

    /// Marks a platform-reported long press if the touch is active and within the travel limit.
    pub fn trigger_long_press(&mut self, x: f32, y: f32) -> bool {
        if !self.active || self.long_press_fired {
            return false;
        }
        let dist = (x - self.start_x).hypot(y - self.start_y);
        self.max_travel = self.max_travel.max(dist);
        if self.max_travel < LONG_PRESS_MAX_TRAVEL_PX {
            self.long_press_fired = true;
            true
        } else {
            false
        }
    }

    /// Resets the recogniser to idle.
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

/// Classifies a displacement `(dx, dy)` over `elapsed` seconds as a [`SwipeDirection`].
///
/// # Examples
///
/// ```
/// use crawrad_runtime::touch::{SwipeDirection, classify_swipe};
///
/// assert_eq!(classify_swipe(-60.0, 5.0, 0.25), Some(SwipeDirection::Left));
/// assert_eq!(classify_swipe(30.0, 0.0, 0.25), None);
/// ```
pub fn classify_swipe(dx: f32, dy: f32, elapsed: f64) -> Option<SwipeDirection> {
    if elapsed > SWIPE_MAX_SECONDS {
        return None;
    }
    let ax = dx.abs();
    let ay = dy.abs();
    let (dominant, other) = if ax >= ay { (ax, ay) } else { (ay, ax) };
    if dominant < SWIPE_MIN_DISTANCE_PX || dominant < SWIPE_AXIS_RATIO * other {
        return None;
    }
    if ax >= ay {
        Some(if dx < 0.0 {
            SwipeDirection::Left
        } else {
            SwipeDirection::Right
        })
    } else {
        Some(if dy < 0.0 {
            SwipeDirection::Up
        } else {
            SwipeDirection::Down
        })
    }
}

#[cfg(test)]
#[path = "test/touch/test.rs"]
mod test;
