//! The room between a field's border and its text.

use std::collections::BTreeMap;

use crate::Value;

/// The key of the property, which only the Makepad target draws.
pub const TEXT_MARGIN: &str = "makepad.TextMargin";

/// The room a field has when nothing says otherwise.
pub const DEFAULT_TEXT_MARGIN: i64 = 6;

/// The room at each side of the text of a field with these `props`, in pixels.
pub fn text_margin(props: &BTreeMap<String, Value>) -> f32 {
    let own = match props.get(TEXT_MARGIN) {
        Some(Value::Int(n)) => *n,
        _ => DEFAULT_TEXT_MARGIN,
    };
    own.clamp(0, 200) as f32
}

#[cfg(test)]
#[path = "test/text_margin/test.rs"]
mod tests;
