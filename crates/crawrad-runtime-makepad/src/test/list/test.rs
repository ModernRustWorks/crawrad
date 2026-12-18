//! The palette ListBox reports where its rows are.

use super::{DETAIL_FONT_SIZE, detail_pos, rows_fit, to_list_space};
use makepad_widgets::{Rect, dvec2};

fn r(x: f64, y: f64) -> Rect {
    Rect {
        pos: dvec2(x, y),
        size: dvec2(140.0, 26.0),
    }
}

/// Measured in the New Project: the rows came out in the dialog's draw pass
/// (675, 226) while the list was at (1123, 418) on screen.
#[test]
fn rows_land_where_the_list_is() {
    let rows = vec![
        (0, ("Makepad".to_string(), r(675.0, 226.0))),
        (1, ("egui".to_string(), r(675.0, 252.0))),
    ];
    let out = to_list_space(&rows, dvec2(1123.0, 418.0));
    assert_eq!(out[0].1.pos, dvec2(1123.0, 418.0));
    assert_eq!(out[1].1.pos, dvec2(1123.0, 444.0));
    assert_eq!(out[1].0, "egui");
}

/// When the first drawn row is not row 0, its index places the list's top.
#[test]
fn a_later_first_row_still_lands_right() {
    let rows = vec![(2, ("c".to_string(), r(10.0, 52.0)))];
    let out = to_list_space(&rows, dvec2(100.0, 200.0));
    assert_eq!(out[0].1.pos, dvec2(100.0, 252.0));
    assert!(to_list_space(&[], dvec2(0.0, 0.0)).is_empty());
}

/// A row's detail (a count) sits at the row's right end, centred in height,
/// and a longer one starts further left.
#[test]
fn the_detail_is_right_aligned_in_its_row() {
    let row = r(100.0, 200.0);
    let one = detail_pos(row, "2", DETAIL_FONT_SIZE);
    let two = detail_pos(row, "12", DETAIL_FONT_SIZE);
    assert!(one.x < 240.0 && one.x > 220.0, "{one:?}");
    assert!(two.x < one.x);
    assert!(one.y > 200.0 && one.y < 213.0, "{one:?}");
}

/// The scroll bar shows only when the rows overflow: the New
/// Project's 9 categories of 32 px fit in its 475 px column.
#[test]
fn the_scroll_bar_is_for_rows_that_overflow() {
    assert!(rows_fit(9, 32.0, 475.0));
    assert!(rows_fit(2, 26.0, 52.0));
    assert!(!rows_fit(3, 26.0, 52.0));
    assert!(rows_fit(0, 26.0, 10.0));
}

#[test]
fn phone_rows_take_their_own_templates_and_font() {
    use makepad_widgets::{LiveId, live_id};
    assert_eq!(super::row_template(false, false), live_id!(row));
    assert_eq!(super::row_template(true, false), live_id!(row_selected));
    assert_eq!(super::row_template(false, true), live_id!(row_phone));
    assert_eq!(
        super::row_template(true, true),
        live_id!(row_selected_phone)
    );
    assert!(super::is_plain_row(live_id!(row_phone)));
    assert!(!super::is_plain_row(live_id!(row_selected_phone)));
    assert_eq!(super::effective_font_size(0.0, false), 0.0);
    assert_eq!(super::effective_font_size(0.0, true), 13.0);
    assert_eq!(super::effective_font_size(11.0, true), 13.0);
    assert_eq!(super::effective_font_size(15.0, true), 15.0);
}

#[test]
fn fold_zone_covers_touch_target_from_indent() {
    assert!(!super::in_fold_zone(5.9, 6.0));
    assert!(super::in_fold_zone(6.0, 6.0));
    assert!(super::in_fold_zone(49.9, 6.0));
    assert!(!super::in_fold_zone(50.0, 6.0));
    assert!(!super::in_fold_zone(21.9, 22.0));
    assert!(super::in_fold_zone(22.0, 22.0));
    assert!(super::in_fold_zone(65.9, 22.0));
    assert!(!super::in_fold_zone(66.0, 22.0));
}
