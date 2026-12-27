use makepad_widgets::*;

use crate::drop_list::{begin_over, end_over, hanging, is_phone, sheet};
use crate::screens::ScreenPlatform;

const WINDOW: DVec2 = DVec2 { x: 400.0, y: 800.0 };

fn field(y: f64) -> Rect {
    Rect {
        pos: dvec2(10.0, y),
        size: dvec2(300.0, 40.0),
    }
}

#[test]
fn a_list_hangs_below_its_field_when_it_fits() {
    let place = hanging(field(100.0), WINDOW, 8, 5);
    assert_eq!(place.rect.pos, dvec2(10.0, 142.0));
    assert_eq!(place.rect.size, dvec2(300.0, 208.0));
    assert_eq!(place.rows, 5);
}

#[test]
fn a_field_at_the_bottom_opens_its_list_upwards() {
    let place = hanging(field(700.0), WINDOW, 8, 5);
    assert_eq!(place.rect.pos.y + place.rect.size.y, 698.0);
    assert_eq!(place.rows, 5);
}

#[test]
fn a_list_that_fits_on_neither_side_takes_the_larger_and_scrolls() {
    let up = hanging(field(500.0), WINDOW, 0, 40);
    assert!(up.rect.pos.y >= 0.0);
    assert_eq!(up.rect.pos.y + up.rect.size.y, 498.0);
    assert_eq!(up.rows, 12);
    let down = hanging(field(200.0), WINDOW, 0, 40);
    assert_eq!(down.rect.pos.y, 242.0);
    assert!(down.rect.pos.y + down.rect.size.y <= WINDOW.y);
    assert_eq!(down.rows, 13);
}

#[test]
fn a_list_always_shows_a_row() {
    assert_eq!(hanging(field(0.0), dvec2(400.0, 45.0), 8, 5).rows, 1);
    assert_eq!(sheet(dvec2(400.0, 60.0), true, 5).rows, 1);
}

#[test]
fn a_sheet_ends_at_the_bottom_edge_and_never_covers_the_window() {
    for len in [1, 6, 200] {
        let place = sheet(WINDOW, true, len);
        assert_eq!(place.rect.pos.y + place.rect.size.y, WINDOW.y);
        assert!(place.rect.size.y <= WINDOW.y * 0.75);
        assert!(place.rows <= len);
    }
    assert_eq!(sheet(WINDOW, true, 6).rows, 6);
}

#[test]
fn a_point_finds_its_row_and_the_header_is_none() {
    let place = sheet(WINDOW, true, 6);
    assert_eq!(place.row_at(dvec2(50.0, place.rows_top - 1.0)), None);
    assert_eq!(place.row_at(dvec2(50.0, place.rows_top + 1.0)), Some(0));
    assert_eq!(place.row_at(dvec2(50.0, place.rows_top + 100.0)), Some(2));
    assert_eq!(place.row_at(dvec2(50.0, WINDOW.y - 1.0)), None);
}

#[test]
fn a_sheet_is_pulled_by_its_header_or_when_nothing_scrolls() {
    let long = sheet(WINDOW, true, 200);
    let header = dvec2(50.0, long.rect.pos.y + 10.0);
    let row = dvec2(50.0, long.rows_top + 10.0);
    assert!(long.is_pulled_from(header, 200));
    assert!(!long.is_pulled_from(row, 200));
    assert!(sheet(WINDOW, true, 3).is_pulled_from(row, 3));
    assert!(!hanging(field(100.0), WINDOW, 8, 3).is_pulled_from(row, 3));
}

#[test]
fn only_a_narrow_phone_or_page_gets_a_sheet() {
    assert!(is_phone(ScreenPlatform::Android, 412.0));
    assert!(is_phone(ScreenPlatform::Web, 412.0));
    assert!(!is_phone(ScreenPlatform::Android, 800.0));
    assert!(!is_phone(ScreenPlatform::Web, 1100.0));
    assert!(!is_phone(ScreenPlatform::Desktop, 412.0));
}

/// A long name went over the arrow, and out of the field and of the open list:
/// these widgets write only through what cuts a line to its room.
#[test]
fn a_field_with_a_list_never_writes_past_its_room() {
    for (name, source) in [
        ("combo_box.rs", include_str!("../../combo_box.rs")),
        ("multi_select.rs", include_str!("../../multi_select.rs")),
    ] {
        let source: String = source.split_whitespace().collect();
        for raw in ["draw_text.draw_abs(", "draw_text_selected.draw_abs("] {
            assert!(!source.contains(raw), "{name} writes with {raw}");
        }
        assert!(source.matches("write_within(").count() >= 2, "{name}");
    }
}

/// **A list is not cut by the panel its field is in**, and what is in the panel still is.
#[test]
fn the_panel_of_the_field_does_not_cut_the_list() {
    let mut cx = Cx::new(Box::new(|_, _| {}));
    View::register_main_module(&mut cx);
    makepad_widgets::live_design(&mut cx);
    let mut errors = Vec::new();
    let registry = cx.live_registry.clone();
    registry.borrow_mut().expand_all_documents(&mut errors);
    assert!(errors.is_empty(), "{errors:?}");
    cx.live_scan_dependencies();
    cx.native_load_dependencies();
    let pass = Pass::new(&mut cx);
    pass.set_size(&mut cx, WINDOW);
    let (mut window, mut list) = (DrawList2d::new(&mut cx), DrawList2d::new(&mut cx));
    let overlay = Overlay::new(&mut cx);
    let event = DrawEvent::default();
    let (mut own, mut hung, mut after) = (Area::Empty, Area::Empty, Area::Empty);
    let field = field(20.0);
    let long = Rect {
        pos: dvec2(10.0, 62.0),
        size: dvec2(300.0, 400.0),
    };
    {
        let mut draw = CxDraw::new(&mut cx, &event);
        let cx = &mut Cx2d::new(&mut draw);
        cx.begin_pass(&pass, Some(1.0));
        window.begin_always(cx);
        cx.begin_pass_sized_turtle(Layout::flow_overlay());
        overlay.begin(cx);
        cx.begin_turtle(
            Walk::fixed_size(dvec2(350.0, 100.0)),
            Layout::flow_overlay(),
        );
        cx.add_aligned_rect_area(&mut own, field);
        begin_over(cx, &mut list);
        cx.add_aligned_rect_area(&mut hung, long);
        end_over(cx, &mut list, own, field);
        cx.add_aligned_rect_area(&mut after, long);
        cx.end_turtle();
        cx.end_pass_sized_turtle();
        overlay.end(cx);
        window.end(cx);
        cx.end_pass(&pass);
    }
    assert_eq!(hung.clipped_rect(&cx), long);
    assert_eq!(after.clipped_rect(&cx).size.y, 38.0);
}
