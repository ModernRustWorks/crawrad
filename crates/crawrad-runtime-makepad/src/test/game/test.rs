use makepad_widgets::{KeyCode, dvec2, vec4};

use crate::game::{
    Ctx, Entity, Key, Look, Sketch, TouchMapper, key_from_makepad, letterbox, parse_hex_color,
    touch_stick_keys,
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
fn touch_stick_and_tap_mapping() {
    assert_eq!(
        touch_stick_keys(dvec2(-20.0, -20.0), true),
        [Some(Key::A), Some(Key::W)]
    );
    assert_eq!(
        touch_stick_keys(dvec2(20.0, 20.0), true),
        [Some(Key::D), Some(Key::S)]
    );
    assert_eq!(
        touch_stick_keys(dvec2(20.0, 0.0), false),
        [Some(Key::Right), None]
    );
    assert_eq!(
        touch_stick_keys(dvec2(-20.0, 20.0), false),
        [Some(Key::Left), Some(Key::Down)]
    );
    assert_eq!(touch_stick_keys(dvec2(4.0, -4.0), true), [None, None]);

    // Tap -> Space
    let mut tap = TouchMapper::default();
    tap.down(1, dvec2(100.0, 100.0), 0.0, 800.0);
    assert_eq!(tap.moved(1, dvec2(102.0, 102.0)), [None, None]);
    assert_eq!(tap.up(1), Some(Key::Space));
    assert_eq!(tap.active_keys(), [None, None]);

    // Drag right on the right half holds Right only
    let mut right_drag = TouchMapper::default();
    right_drag.down(2, dvec2(600.0, 200.0), 0.0, 800.0);
    assert_eq!(
        right_drag.moved(2, dvec2(620.0, 202.0)),
        [Some(Key::Right), None]
    );
    assert_eq!(right_drag.up(2), None);
    assert_eq!(right_drag.active_keys(), [None, None]);

    // Drag up-left on the left half holds A and W, back inside slop releases both,
    // side is fixed at touch-down even if the finger crosses the middle, and release clears everything.
    let mut left_drag = TouchMapper::default();
    left_drag.down(3, dvec2(350.0, 200.0), 0.0, 800.0);
    assert_eq!(
        left_drag.moved(3, dvec2(330.0, 180.0)),
        [Some(Key::A), Some(Key::W)]
    );
    assert_eq!(left_drag.moved(3, dvec2(352.0, 198.0)), [None, None]);
    assert_eq!(
        left_drag.moved(3, dvec2(500.0, 220.0)),
        [Some(Key::D), Some(Key::S)]
    );
    assert_eq!(left_drag.active_keys(), [Some(Key::D), Some(Key::S)]);
    assert_eq!(left_drag.up(3), None);
    assert_eq!(left_drag.active_keys(), [None, None]);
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

#[test]
fn entity_quad_computes_bounding_box_and_rect_sets_box() {
    let color = vec4(0.2, 0.4, 0.6, 1.0);
    let corners = [
        (300.0, 200.0),
        (500.0, 200.0),
        (650.0, 450.0),
        (150.0, 450.0),
    ];
    let quad = Entity::quad(corners, color);
    assert_eq!(quad.x, 150.0);
    assert_eq!(quad.y, 200.0);
    assert_eq!(quad.w, 500.0);
    assert_eq!(quad.h, 250.0);
    assert!(quad.visible);
    assert_eq!(quad.look, Look::Quad { corners, color });

    let rect = Entity::rect(10.0, 20.0, 30.0, 40.0, color);
    assert_eq!(rect.x, 10.0);
    assert_eq!(rect.y, 20.0);
    assert_eq!(rect.w, 30.0);
    assert_eq!(rect.h, 40.0);
    assert!(rect.visible);
    assert_eq!(rect.look, Look::Box(color));
}

#[test]
fn sketch_preserves_order_looks_and_clears() {
    let mut sketch = Sketch::default();
    assert!(sketch.shapes().is_empty());

    let c1 = vec4(1.0, 0.0, 0.0, 1.0);
    let c2 = vec4(0.0, 1.0, 0.0, 1.0);
    let c3 = vec4(0.0, 0.0, 1.0, 1.0);
    let corners = [(10.0, 10.0), (40.0, 10.0), (50.0, 30.0), (0.0, 30.0)];

    sketch.rect(5.0, 6.0, 7.0, 8.0, c1);
    sketch.quad(corners, c2);
    sketch.text(12.0, 14.0, "LAP 1", 20.0, c3);

    let shapes = sketch.shapes();
    assert_eq!(shapes.len(), 3);
    assert_eq!(shapes[0].look, Look::Box(c1));
    assert_eq!(shapes[1].look, Look::Quad { corners, color: c2 });
    assert_eq!(
        shapes[2].look,
        Look::Text {
            text: "LAP 1".to_string(),
            size: 20.0,
            color: c3,
        }
    );

    sketch.clear();
    assert!(sketch.shapes().is_empty());
}

#[test]
fn a_text_is_written_again_and_a_box_is_not() {
    let white = vec4(1.0, 1.0, 1.0, 1.0);
    let mut entity = Entity::rect(0.0, 0.0, 10.0, 10.0, white);
    let before = entity.clone();
    entity.set_text("COINS 1");
    assert_eq!(entity, before);
    let text = |said: &str| Look::Text {
        text: said.to_string(),
        size: 24.0,
        color: white,
    };
    entity.look = text("COINS 0");
    entity.set_text("COINS 1");
    assert_eq!(entity.look, text("COINS 1"));
}
