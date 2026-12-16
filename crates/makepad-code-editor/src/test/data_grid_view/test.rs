use makepad_widgets::{DVec2, dvec2};

use crate::data_grid_view::{
    cell_at_point, cell_rect, chip_text, clip_text, compute_column_widths, pending_labels,
};

#[test]
fn chip_text_formats_unary_and_binary_ops() {
    assert_eq!(chip_text("city", 0, "Lisbon"), "city = Lisbon");
    assert_eq!(chip_text("city", 1, "Porto"), "city != Porto");
    assert_eq!(chip_text("city", 2, "Lis"), "city contains Lis");
    assert_eq!(chip_text("email", 6, "ignored"), "email is null");
    assert_eq!(chip_text("email", 7, ""), "email not null");
}

#[test]
fn column_widths_measures_clamps_and_stretches_last() {
    let cols = vec!["id".into(), "email".into(), "bio".into()];
    let key = vec!["id".into()];
    let rows = vec![vec![
        Some("1".into()),
        Some("ana@example.com".into()),
        Some("x".repeat(100)),
    ]];
    let widths = compute_column_widths(&cols, &key, &rows, 8.0, 700.0);
    assert_eq!(widths.len(), 3);
    assert_eq!(widths[0], 68.0); // (2 + 4) * 8 + 20 = 68 (clamped >= 56)
    assert_eq!(widths[1], 140.0); // 15 * 8 + 20 = 140
    assert_eq!(widths[2], 700.0 - 68.0 - 140.0); // stretched from 360 to fill 700
}

#[test]
fn clip_text_adds_ellipsis_when_cut() {
    assert_eq!(clip_text("hello", 10), "hello");
    assert_eq!(clip_text("hello", 5), "hello");
    assert_eq!(clip_text("ana@example.com", 8), "ana@exa…");
    assert_eq!(clip_text("abc", 1), "…");
    assert_eq!(clip_text("abc", 0), "");
}

#[test]
fn cell_rect_and_hit_test_with_scroll() {
    let widths = vec![80.0, 120.0, 100.0];
    let origin = dvec2(10.0, 50.0);
    let scroll = dvec2(20.0, 26.0);
    let r = cell_rect(2, 1, &widths, 28.0, 26.0, origin, scroll).unwrap();
    assert_eq!(r.pos, dvec2(70.0, 104.0));
    assert_eq!(r.size, dvec2(120.0, 26.0));

    assert_eq!(
        cell_at_point(
            DVec2 { x: 100.0, y: 110.0 },
            &widths,
            5,
            28.0,
            26.0,
            origin,
            scroll
        ),
        Some((2, 1))
    );
    // Point on header returns None.
    assert_eq!(
        cell_at_point(
            DVec2 { x: 100.0, y: 60.0 },
            &widths,
            5,
            28.0,
            26.0,
            origin,
            scroll
        ),
        None
    );
}

#[test]
fn pending_labels_singular_and_plural() {
    assert_eq!(
        pending_labels(1),
        ("1 change not saved".into(), "Save 1 change".into())
    );
    assert_eq!(
        pending_labels(3),
        ("3 changes not saved".into(), "Save 3 changes".into())
    );
}

#[test]
fn the_chips_row_grows_with_each_chip_and_is_empty_with_none() {
    use crate::data_grid_view::chips_width;
    assert_eq!(chips_width(&[]), 0.0);
    let one = chips_width(&["city = Lisbon".to_string()]);
    let two = chips_width(&["city = Lisbon".to_string(), "id > 3".to_string()]);
    assert!(one > 13.0 * 5.0, "the text alone is wider than {one}");
    assert!(two > one);
}

#[test]
fn byte_offset_to_position_maps_multiline_offsets_and_clamps() {
    use crate::data_grid_view::byte_offset_to_position;
    use crate::text::Position;
    let sql = "SELECT *\nFROM contacts\nWHERE id = :id";
    assert_eq!(
        byte_offset_to_position(sql, 0),
        Position {
            line_index: 0,
            byte_index: 0
        }
    );
    assert_eq!(
        byte_offset_to_position(sql, 9),
        Position {
            line_index: 1,
            byte_index: 0
        }
    );
    assert_eq!(
        byte_offset_to_position(sql, 14),
        Position {
            line_index: 1,
            byte_index: 5
        }
    );
    assert_eq!(
        byte_offset_to_position(sql, 999),
        Position {
            line_index: 2,
            byte_index: 14
        }
    );
}
