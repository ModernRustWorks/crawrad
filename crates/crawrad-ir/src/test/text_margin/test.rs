use std::collections::BTreeMap;

use super::{TEXT_MARGIN, text_margin};
use crate::Value;

#[test]
fn a_field_keeps_six_pixels_until_it_says_otherwise() {
    let mut props = BTreeMap::new();
    assert_eq!(text_margin(&props), 6.0);
    for (written, drawn) in [(10, 10.0), (0, 0.0), (-4, 0.0)] {
        props.insert(TEXT_MARGIN.to_string(), Value::Int(written));
        assert_eq!(text_margin(&props), drawn);
    }
}
