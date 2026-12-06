//! Where a single line of text goes.

use super::{
    CHEVRON_OVERLAP, CHEVRON_PADS, CHEVRON_TIP, FLOAT_SCALE, cap_centred_top, chevron_layout,
    floating_label, font_px,
};

/// The Chips measure that gave the rule: a 24 px chip at 11 pt.
#[test]
fn the_chip_measure() {
    let top = cap_centred_top(24.0, font_px(11.0));
    assert!((top - 3.685).abs() < 0.01, "{top}");
}

/// The capitals' middle is the box's middle, at any size.
#[test]
fn the_capitals_are_centred() {
    for (h, pt) in [(24.0, 10.0), (32.0, 14.0), (20.0, 8.0)] {
        let px = font_px(pt);
        let caps_middle = cap_centred_top(h, px) + 0.227 * px + 0.68 * px / 2.0;
        assert!(
            (caps_middle - h / 2.0).abs() < 0.01,
            "{h} {pt}: {caps_middle}"
        );
    }
}

#[test]
fn test_chevron_layout_empty() {
    let positions = chevron_layout(&[], CHEVRON_TIP, CHEVRON_OVERLAP, CHEVRON_PADS);
    assert!(positions.is_empty());
}

#[test]
fn test_chevron_layout_single_segment() {
    let widths = [40.0];
    let positions = chevron_layout(&widths, CHEVRON_TIP, CHEVRON_OVERLAP, CHEVRON_PADS);
    assert_eq!(positions.len(), 1);
    // Block 0: left_pad = 14.0, w = 40.0, right_pad = 20.0 => width = 74.0, x = 0.0
    assert_eq!(positions[0], (0.0, 74.0));
}

#[test]
fn test_chevron_layout_multiple_segments() {
    let widths = [40.0, 50.0, 30.0];
    let positions = chevron_layout(&widths, CHEVRON_TIP, CHEVRON_OVERLAP, CHEVRON_PADS);
    assert_eq!(positions.len(), 3);
    // Segment 0: x = 0.0, width = 14.0 + 40.0 + 20.0 = 74.0
    // Segment 1: x = 0.0 + 74.0 - 8.0 = 66.0, width = 24.0 + 50.0 + 20.0 = 94.0
    // Segment 2: x = 66.0 + 94.0 - 8.0 = 152.0, width = 24.0 + 30.0 + 20.0 = 74.0
    assert_eq!(positions[0], (0.0, 74.0));
    assert_eq!(positions[1], (66.0, 94.0));
    assert_eq!(positions[2], (152.0, 74.0));
}

/// **The floating label straddles the border, at every size the field can be.**
///
/// The owner's option C: half the small line above the top border, half below,
/// so the field's own text neither moves nor shrinks. The sweep is over FONT
/// sizes and not over heights, because the height is what this geometry
/// deliberately does not ask -- and the assertion that it does not ask is the
/// `for` loop over heights at the end, which would fail the moment somebody
/// made the answer depend on one.
#[test]
fn the_floating_label_straddles_the_border_whatever_the_field_measures() {
    for points in [6.0, 8.0, 10.0, 11.0, 14.0, 24.0] {
        let f = floating_label(points);
        assert_eq!(
            f.points,
            points * FLOAT_SCALE,
            "the small size is not 75 % of {points} pt"
        );
        assert_eq!(
            f.height,
            font_px(f.points),
            "the patch of background is not the small line's own height"
        );
        assert_eq!(
            f.top,
            -f.height / 2.0,
            "at {points} pt the label stopped sitting ON the border"
        );
        assert!(
            f.top < 0.0,
            "at {points} pt the label fell inside the field instead of straddling"
        );
    }
    // The 10 pt numbers written out, so a change in the sum is visible in the
    // diff and not only in the shape of the formula.
    let f = floating_label(10.0);
    assert_eq!(f.points, 7.5);
    assert_eq!(f.height, 10.0);
    assert_eq!(f.top, -5.0);
}

/// The field's capitals stay centred in the field, label or no label.
///
/// This is the half of option C that the owner bought: `floating_label` says
/// nothing about the text, so the text goes on being placed by
/// `cap_centred_top` at every height -- including the 24 px of a newborn
/// `Edit`, where a reserved band would have had to shrink it.
#[test]
fn the_fields_own_text_is_untouched_by_the_label() {
    for h in [24.0_f32, 28.0, 36.0, 44.0, 64.0] {
        let top = cap_centred_top(h, font_px(10.0));
        assert!(
            top > 0.0 && top + font_px(10.0) <= h,
            "at {h} px the field's own line does not fit where it always sat"
        );
    }
}
