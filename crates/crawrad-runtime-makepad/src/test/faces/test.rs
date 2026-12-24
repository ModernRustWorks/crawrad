//! Which face a font asks for, and the nodes that carry it to a widget.

use super::*;

#[test]
fn each_pair_of_flags_is_a_face_of_its_own() {
    assert_eq!(Face::of(false, false), Face::Regular);
    assert_eq!(Face::of(true, false), Face::Bold);
    assert_eq!(Face::of(false, true), Face::Italic);
    assert_eq!(Face::of(true, true), Face::BoldItalic);
}

#[test]
fn a_monospaced_family_has_a_face_of_its_own() {
    assert_eq!(Face::of_font("Courier New", true, false), Face::Mono);
    assert_eq!(Face::of_font("JetBrains Mono", false, false), Face::Mono);
    assert_eq!(Face::of_font("Segoe UI", true, false), Face::Bold);
    assert_eq!(Face::of_font("", false, false), Face::Regular);
}

#[test]
fn the_family_lands_inside_the_text_style_of_the_text() {
    let family = [
        LiveNode::from_id_value(live_id!(font_family), LiveValue::Object),
        LiveNode::from_value(LiveValue::Close),
    ];
    let nodes = over_nodes(&family);
    let path = [
        live_id!(draw_text).as_field(),
        live_id!(text_style).as_field(),
        live_id!(font_family).as_field(),
    ];
    assert_eq!(nodes.child_by_path(0, &path), Some(3));
    assert_eq!(nodes.skip_node(0), nodes.len(), "every object is closed");
}

#[test]
fn a_title_nobody_styled_is_bold() {
    assert_eq!(Face::Regular.heading(), Face::Bold);
    assert_eq!(Face::Italic.heading(), Face::BoldItalic);
    assert_eq!(Face::Bold.heading(), Face::Bold);
    assert_eq!(Face::Mono.heading(), Face::Mono);
}
