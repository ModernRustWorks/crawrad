use makepad_widgets::{KeyCode, dvec2, vec4};

use crate::game::{
    Ctx, Entity, Key, Look, TouchMapper, key_from_makepad, letterbox, parse_hex_color,
    touch_drag_key,
};

#[test]
fn parse_hex_color_parses_rgb_and_rgba() {
    assert_eq!(parse_hex_color("#ff0000"), vec4(1.0, 0.0, 0.0, 1.0));
    assert_eq!(parse_hex_color("#00ff00"), vec4(0.0, 1.0, 0.0, 1.0));
    assert_eq!(parse_hex_color("#0000ff00"), vec4(0.0, 0.0, 1.0, 0.0));
}

#[test]
fn entity_overlaps_and_center() {
    let a = Entity {
        x: 10.0,
        y: 20.0,
        w: 20.0,
        h: 40.0,
        visible: true,
        look: Look::Box(vec4(1.0, 1.0, 1.0, 1.0)),
    };
    let b = Entity {
        x: 25.0,
        y: 50.0,
        w: 10.0,
        h: 10.0,
        visible: true,
        look: Look::Box(vec4(1.0, 1.0, 1.0, 1.0)),
    };
    let hidden = Entity {
        visible: false,
        ..b.clone()
    };
    let far = Entity {
        x: 200.0,
        ..b.clone()
    };
    assert!(a.overlaps(&b));
    assert!(!a.overlaps(&hidden));
    assert!(!a.overlaps(&far));
    assert_eq!(a.center(), (20.0, 40.0));
}

#[test]
fn letterbox_preserves_aspect_ratio() {
    let (ox, oy, scale) = letterbox(1600.0, 600.0);
    assert_eq!(scale, 1.0);
    assert_eq!(ox, 400.0);
    assert_eq!(oy, 0.0);

    let (ox2, oy2, scale2) = letterbox(800.0, 1200.0);
    assert_eq!(scale2, 1.0);
    assert_eq!(ox2, 0.0);
    assert_eq!(oy2, 300.0);
}

#[test]
fn key_mapping_covers_supported_keys() {
    assert_eq!(key_from_makepad(KeyCode::Space), Some(Key::Space));
    assert_eq!(key_from_makepad(KeyCode::ReturnKey), Some(Key::Enter));
    assert_eq!(key_from_makepad(KeyCode::Escape), Some(Key::Escape));
    assert_eq!(key_from_makepad(KeyCode::ArrowUp), Some(Key::Up));
    assert_eq!(key_from_makepad(KeyCode::ArrowDown), Some(Key::Down));
    assert_eq!(key_from_makepad(KeyCode::ArrowLeft), Some(Key::Left));
    assert_eq!(key_from_makepad(KeyCode::ArrowRight), Some(Key::Right));
    assert_eq!(key_from_makepad(KeyCode::KeyW), Some(Key::W));
    assert_eq!(key_from_makepad(KeyCode::KeyS), Some(Key::S));
    assert_eq!(key_from_makepad(KeyCode::KeyA), Some(Key::A));
    assert_eq!(key_from_makepad(KeyCode::KeyD), Some(Key::D));
    assert_eq!(key_from_makepad(KeyCode::KeyZ), None);
}

#[test]
fn touch_drag_and_tap_mapping() {
    assert_eq!(touch_drag_key(100.0, -10.0, 800.0), Some(Key::W));
    assert_eq!(touch_drag_key(100.0, 10.0, 800.0), Some(Key::S));
    assert_eq!(touch_drag_key(600.0, -10.0, 800.0), Some(Key::Up));
    assert_eq!(touch_drag_key(600.0, 10.0, 800.0), Some(Key::Down));

    let mut tap = TouchMapper::default();
    tap.down(1, dvec2(100.0, 100.0));
    assert_eq!(tap.moved(1, dvec2(102.0, 102.0), 0.0, 800.0), None);
    assert_eq!(tap.up(1), Some(Key::Space));

    let mut drag = TouchMapper::default();
    drag.down(2, dvec2(100.0, 200.0));
    assert_eq!(drag.moved(2, dvec2(100.0, 180.0), 0.0, 800.0), Some(Key::W));
    assert_eq!(drag.up(2), None);
}

#[test]
fn ctx_test_helpers_set_keys() {
    let empty = Ctx::test();
    assert!(!empty.pressed(Key::Space));
    assert!(!empty.down(Key::Space));

    let with_space = Ctx::test_with_key(Key::Space);
    assert!(with_space.pressed(Key::Space));
    assert!(with_space.down(Key::Space));
    assert!(!with_space.pressed(Key::Enter));
}
