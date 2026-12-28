//! The accent colour and the size of a mark.

use std::collections::BTreeMap;

use super::{ACCENT_COLOR, BOX_GAP, BOX_SIZE, accent_color, mark_size};
use crate::{Color, Value};

#[test]
fn a_transparent_accent_leaves_the_theme() {
    let mut props = BTreeMap::new();
    assert_eq!(accent_color(&props), None);
    props.insert(ACCENT_COLOR.into(), Value::Color(Color::transparent()));
    assert_eq!(accent_color(&props), None);
    let own = Color::rgb(0xF2, 0xBC, 0x4A);
    props.insert(ACCENT_COLOR.into(), Value::Color(own));
    assert_eq!(accent_color(&props), Some(own));
}

#[test]
fn a_mark_has_its_size_and_its_gap() {
    let mut props = BTreeMap::new();
    assert_eq!(mark_size(&props), (14.0, 5.0));
    props.insert(BOX_SIZE.into(), Value::Int(16));
    props.insert(BOX_GAP.into(), Value::Int(9));
    assert_eq!(mark_size(&props), (16.0, 9.0));
    props.insert(BOX_SIZE.into(), Value::Int(-3));
    props.insert(BOX_GAP.into(), Value::Int(-3));
    assert_eq!(mark_size(&props), (6.0, 0.0));
}
