use super::*;

#[test]
fn columns_that_fit_have_zero_max_offset() {
    assert_eq!(max_offset(&[100.0, 120.0, 80.0], 300.0), 0.0);
    assert_eq!(max_offset(&[100.0, 120.0, 80.0], 400.0), 0.0);
    assert_eq!(max_offset(&[], 300.0), 0.0);
    assert_eq!(max_offset(&[400.0], 300.0), 0.0);
}

#[test]
fn overflowing_columns_report_exact_max_offset_and_clamp() {
    let widths = [100.0, 150.0, 150.0];
    assert_eq!(max_offset(&widths, 280.0), 120.0);
    assert_eq!(clamp_offset(-10.0, &widths, 280.0), 0.0);
    assert_eq!(clamp_offset(50.0, &widths, 280.0), 50.0);
    assert_eq!(clamp_offset(500.0, &widths, 280.0), 120.0);
    assert_eq!(clamp_offset(f64::NAN, &widths, 280.0), 0.0);
}

#[test]
fn axis_is_undecided_below_threshold_then_picks_larger_travel() {
    assert_eq!(decide_axis(3.0, 4.0, 10.0), None);
    assert_eq!(decide_axis(12.0, 5.0, 10.0), Some(DragAxis::Horizontal));
    assert_eq!(decide_axis(-15.0, 10.0, 10.0), Some(DragAxis::Horizontal));
    assert_eq!(decide_axis(5.0, 12.0, 10.0), Some(DragAxis::Vertical));
    assert_eq!(decide_axis(10.0, 10.0, 10.0), Some(DragAxis::Vertical));
}

#[test]
fn column_zero_stays_frozen_while_others_scroll() {
    let widths = [100.0, 120.0, 120.0];
    assert_eq!(
        column_span(0, &widths, 22.0, 80.0),
        Some(ColumnSpan {
            left: 22.0,
            width: 100.0
        })
    );
    assert_eq!(
        column_span(1, &widths, 22.0, 80.0),
        Some(ColumnSpan {
            left: 42.0,
            width: 120.0
        })
    );
    assert_eq!(
        column_span(2, &widths, 22.0, 80.0),
        Some(ColumnSpan {
            left: 162.0,
            width: 120.0
        })
    );
    assert_eq!(column_span(3, &widths, 22.0, 80.0), None);
}

#[test]
fn visible_columns_and_hit_tests_respect_frozen_column_and_viewport() {
    let widths = [100.0, 100.0, 100.0, 100.0];
    // gutter = 0, viewport = 250, offset = 120:
    // col 0: [0, 100)
    // col 1: [-20, 80) -> hidden behind col 0
    // col 2: [80, 180) -> clipped to [100, 180)
    // col 3: [180, 280) -> clipped to [180, 250)
    assert_eq!(visible_columns(&widths, 0.0, 250.0, 120.0), vec![0, 2, 3]);
    assert_eq!(
        visible_column_span(2, &widths, 0.0, 250.0, 120.0),
        Some(ColumnSpan {
            left: 100.0,
            width: 80.0
        })
    );
    assert_eq!(
        visible_column_span(3, &widths, 0.0, 250.0, 120.0),
        Some(ColumnSpan {
            left: 180.0,
            width: 70.0
        })
    );
    assert_eq!(column_at_x(50.0, &widths, 0.0, 250.0, 120.0), Some(0));
    assert_eq!(column_at_x(95.0, &widths, 0.0, 250.0, 120.0), Some(0));
    assert_eq!(column_at_x(105.0, &widths, 0.0, 250.0, 120.0), Some(2));
    assert_eq!(column_at_x(240.0, &widths, 0.0, 250.0, 120.0), Some(3));
    assert_eq!(column_at_x(260.0, &widths, 0.0, 250.0, 120.0), None);
}

#[test]
fn resize_handle_prefers_frozen_column_and_ignores_hidden_edges() {
    let widths = [100.0, 100.0, 100.0];
    // At offset 90, col 1's right edge is at 110 (visible), col 0's is at 100.
    assert_eq!(
        resize_handle_at_x(97.0, &widths, 0.0, 250.0, 90.0, 6.0),
        Some(0)
    );
    assert_eq!(
        resize_handle_at_x(107.0, &widths, 0.0, 250.0, 90.0, 6.0),
        Some(1)
    );
    // At offset 120, col 1's right edge is at 80 (hidden behind col 0).
    assert_eq!(
        resize_handle_at_x(78.0, &widths, 0.0, 250.0, 120.0, 6.0),
        None
    );
}
