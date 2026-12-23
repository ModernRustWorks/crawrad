//! The colour a check box, a radio button and a slider show their value with,
//! and the size of the mark of the first two.

use std::collections::BTreeMap;

use crate::{Color, Value};

/// The key of the colour, which only the Makepad target draws.
pub const ACCENT_COLOR: &str = "makepad.AccentColor";

/// The key of the side of the mark.
pub const BOX_SIZE: &str = "makepad.BoxSize";

/// The key of the room between the mark and its words.
pub const BOX_GAP: &str = "makepad.BoxGap";

/// The accent of a control with these `props`; nothing when the theme's is left.
pub fn accent_color(props: &BTreeMap<String, Value>) -> Option<Color> {
    match props.get(ACCENT_COLOR) {
        Some(Value::Color(own)) if own.a > 0 => Some(*own),
        _ => None,
    }
}

/// The side of the mark of a control with these `props`, and the room before
/// its words, in pixels.
pub fn mark_size(props: &BTreeMap<String, Value>) -> (f32, f32) {
    let read = |key: &str, default: i64, least: i64| match props.get(key) {
        Some(Value::Int(n)) => (*n).clamp(least, 100) as f32,
        _ => default as f32,
    };
    (
        read(BOX_SIZE, DEFAULT_BOX_SIZE, 6),
        read(BOX_GAP, DEFAULT_BOX_GAP, 0),
    )
}

/// The side of a mark when nothing says otherwise.
pub const DEFAULT_BOX_SIZE: i64 = 14;

/// The room before the words when nothing says otherwise.
pub const DEFAULT_BOX_GAP: i64 = 5;

#[cfg(test)]
#[path = "test/accent/test.rs"]
mod tests;
