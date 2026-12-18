use super::*;

#[test]
fn pagination_action_cast() {
    let a = CrawradPaginationAction::Changed(3);
    if let CrawradPaginationAction::Changed(idx) = a {
        assert_eq!(idx, 3);
    } else {
        panic!("expected Changed(3)");
    }
}

#[test]
fn test_pagination_slots_example_1() {
    let slots = pagination_slots(20, 0, 7, false);
    assert_eq!(
        slots,
        vec![
            PageSlot::Page(0),
            PageSlot::Page(1),
            PageSlot::Page(2),
            PageSlot::Page(3),
            PageSlot::Page(4),
            PageSlot::Gap,
            PageSlot::Page(19),
        ]
    );
}

#[test]
fn test_pagination_slots_example_2() {
    let slots = pagination_slots(20, 9, 7, false);
    assert_eq!(
        slots,
        vec![
            PageSlot::Page(0),
            PageSlot::Gap,
            PageSlot::Page(8),
            PageSlot::Page(9),
            PageSlot::Page(10),
            PageSlot::Gap,
            PageSlot::Page(19),
        ]
    );
}

#[test]
fn test_pagination_slots_example_3() {
    let slots = pagination_slots(20, 19, 7, false);
    assert_eq!(
        slots,
        vec![
            PageSlot::Page(0),
            PageSlot::Gap,
            PageSlot::Page(15),
            PageSlot::Page(16),
            PageSlot::Page(17),
            PageSlot::Page(18),
            PageSlot::Page(19),
        ]
    );
}

#[test]
fn test_pagination_slots_count_le_max() {
    let slots = pagination_slots(5, 2, 7, false);
    assert_eq!(
        slots,
        vec![
            PageSlot::Page(0),
            PageSlot::Page(1),
            PageSlot::Page(2),
            PageSlot::Page(3),
            PageSlot::Page(4),
        ]
    );
}

#[test]
fn test_pagination_slots_count_1() {
    let slots = pagination_slots(1, 0, 7, true);
    assert_eq!(
        slots,
        vec![PageSlot::Prev, PageSlot::Page(0), PageSlot::Next,]
    );
}

#[test]
fn test_pagination_slots_clamped() {
    let slots = pagination_slots(10, 50, 7, false);
    assert_eq!(
        slots,
        vec![
            PageSlot::Page(0),
            PageSlot::Gap,
            PageSlot::Page(5),
            PageSlot::Page(6),
            PageSlot::Page(7),
            PageSlot::Page(8),
            PageSlot::Page(9),
        ]
    );
}

#[test]
fn test_pagination_slot_layout_fits_tall_narrow_control() {
    let slots = pagination_slots(10, 0, 7, true);
    assert_eq!(slots.len(), 9);
    let widths = vec![10.0; slots.len()];
    let layout = pagination_slot_layout(230.0, 44.0, &widths);
    assert_eq!(layout.len(), 9);
    let (last_x, last_w) = *layout.last().unwrap();
    assert!((last_x + last_w - 230.0).abs() < 1e-2);
    assert!(layout.iter().all(|&(_, w)| w > 18.0 && w < PAGINATION_CELL));
}

#[test]
fn test_pagination_slot_layout_keeps_natural_width_when_wide() {
    let widths = vec![10.0; 9];
    let layout = pagination_slot_layout(400.0, 44.0, &widths);
    assert_eq!(layout.len(), 9);
    assert!(
        layout
            .iter()
            .all(|&(_, w)| (w - PAGINATION_CELL).abs() < 1e-3),
        "tall control with plenty of width must use PAGINATION_CELL, not height"
    );
}

#[test]
fn should_signal_end_gates_on_last_item_load_more_and_pending() {
    assert!(!should_signal_end(0, 0, true, false));
    assert!(!should_signal_end(8, 10, true, false));
    assert!(should_signal_end(9, 10, true, false));
    assert!(should_signal_end(10, 10, true, false));
    assert!(!should_signal_end(9, 10, false, false));
    assert!(!should_signal_end(9, 10, true, true));
}

#[test]
fn set_load_more_state_clears_pending_for_next_page() {
    let mut load_more = false;
    let mut pending = false;
    assert!(!set_load_more_state(&mut load_more, &mut pending, false));

    assert!(set_load_more_state(&mut load_more, &mut pending, true));
    assert!(load_more);
    assert!(!pending);

    pending = true;
    assert!(set_load_more_state(&mut load_more, &mut pending, true));
    assert!(load_more);
    assert!(!pending);

    assert!(set_load_more_state(&mut load_more, &mut pending, false));
    assert!(!load_more);
    assert!(!pending);
}

#[test]
fn phone_compact_helpers_format_label_and_touch_arrows() {
    assert_eq!(phone_page_label(2, 10), "3 / 10");
    assert_eq!(phone_page_label(99, 10), "10 / 10");
    assert_eq!(phone_compact_arrows(390.0), (0.0, 44.0, 346.0));
    assert_eq!(phone_compact_arrows(60.0), (0.0, 30.0, 30.0));
}
