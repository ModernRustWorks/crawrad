//! **WHERE A SINGLE LINE OF TEXT GOES** in a box of fixed height.
//!
//! Makepad places text by its line box, which keeps room for descenders (g, p,
//! y), so centring that box puts the letters about 1 px low. The rule here
//! centres the **capitals** instead. Measured at 11 pt (14.7 px): the capitals
//! are 0.68 of the pixel size tall and start 0.227 below the box top, so their
//! middle is 0.567 of the size below it.
//!
//! It lives in the box for the same reason as [`crate::fraction`]: four
//! runtime controls (Chips, Breadcrumb, Pagination, MultiSelect) carried their
//! own copy of the sum, and the generator needs it too, for the padding it
//! gives a theme widget (Edit). One answer, so they cannot drift.

/// Points to pixels: Makepad's `font_size` is in points (`pts * 96 / 72`).
///
/// # Examples
///
/// ```rust
/// use crawrad_component::text_line::font_px;
///
/// assert_eq!(font_px(72.0), 96.0);
/// ```
pub fn font_px(points: f32) -> f32 {
    points * 96.0 / 72.0
}

/// Computes the top offset to center text capitals within a box.
///
/// Where the line box starts in a box `box_h` tall so that the capitals of a
/// `font_px` text sit in the middle.
///
/// # Examples
///
/// ```rust
/// use crawrad_component::text_line::cap_centred_top;
///
/// let top = cap_centred_top(40.0, 10.0);
/// assert_eq!(top, 20.0 - 5.67);
/// ```
pub fn cap_centred_top(box_h: f32, font_px: f32) -> f32 {
    box_h / 2.0 - 0.567 * font_px
}

/// Default arrow tip width for chevron segments in design units.
///
/// # Examples
///
/// ```rust
/// use crawrad_component::text_line::CHEVRON_TIP;
///
/// assert_eq!(CHEVRON_TIP, 12.0);
/// ```
pub const CHEVRON_TIP: f32 = 12.0;

/// Default horizontal overlap into the next chevron segment in design units.
///
/// # Examples
///
/// ```rust
/// use crawrad_component::text_line::CHEVRON_OVERLAP;
///
/// assert_eq!(CHEVRON_OVERLAP, 8.0);
/// ```
pub const CHEVRON_OVERLAP: f32 = 8.0;

/// Default padding tuple for chevron segments in design units.
///
/// Default padding tuple `(first_left, other_left, right)` for chevron segments in design units.
///
/// Segment 0 has ~14 px left padding; other segments have ~24 px left padding to clear the notch;
/// right padding is ~20 px to clear the arrow tip.
///
/// # Examples
///
/// ```rust
/// use crawrad_component::text_line::CHEVRON_PADS;
///
/// assert_eq!(CHEVRON_PADS, (14.0, 24.0, 20.0));
/// ```
pub const CHEVRON_PADS: (f32, f32, f32) = (14.0, 24.0, 20.0);

/// Paddings for chevron segments.
///
/// # Examples
///
/// ```rust
/// use crawrad_component::text_line::ChevronPads;
///
/// let pads = ChevronPads::from((14.0, 24.0, 20.0));
/// assert_eq!(pads.first_left, 14.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChevronPads {
    pub first_left: f32,
    pub other_left: f32,
    pub right: f32,
}

impl From<(f32, f32, f32)> for ChevronPads {
    fn from((first_left, other_left, right): (f32, f32, f32)) -> Self {
        Self {
            first_left,
            other_left,
            right,
        }
    }
}

/// Pure function computing horizontal `(x, width)` for each chevron segment.
///
/// Segment 0 has a straight left edge with padding `pads.first_left`.
/// Subsequent segments have a notched left edge with padding `pads.other_left`.
/// Each segment's right edge has an arrow tip with padding `pads.right`.
/// Adjacent segments overlap by `overlap` pixels: segment `i + 1` starts at `x_i + width_i - overlap`.
///
/// # Examples
///
/// ```rust
/// use crawrad_component::text_line::{CHEVRON_OVERLAP, CHEVRON_PADS, CHEVRON_TIP, chevron_layout};
///
/// let layout = chevron_layout(&[50.0], CHEVRON_TIP, CHEVRON_OVERLAP, CHEVRON_PADS);
/// assert_eq!(layout.len(), 1);
/// assert_eq!(layout[0].0, 0.0);
/// ```
pub fn chevron_layout(
    widths: &[f32],
    tip: f32,
    overlap: f32,
    pads: impl Into<ChevronPads>,
) -> Vec<(f32, f32)> {
    let pads = pads.into();
    let mut positions = Vec::with_capacity(widths.len());
    let mut x = 0.0;
    for (i, &w) in widths.iter().enumerate() {
        let left_pad = if i == 0 {
            pads.first_left
        } else {
            pads.other_left
        };
        let block_w = (left_pad + w + pads.right).max(tip);
        positions.push((x, block_w));
        x += block_w - overlap;
    }
    positions
}

/// How much of the field's font size the floating label keeps (issue #33).
///
/// Flutter's own number: a label that has floated is drawn at 75 % of the
/// field's text. It is a constant and not a knob because the two sides that
/// draw this label -- the designer canvas and the generated app -- have to
/// agree to the pixel.
///
/// # Examples
///
/// ```rust
/// use crawrad_component::text_line::FLOAT_SCALE;
///
/// assert_eq!(FLOAT_SCALE, 0.75);
/// ```
pub const FLOAT_SCALE: f32 = 0.75;

/// Where the floating label's TEXT starts, from the field's left edge, in px.
///
/// The same 6 px the field gives its own text, so the label stands over the
/// first letter of what the user types.
///
/// # Examples
///
/// ```rust
/// use crawrad_component::text_line::LABEL_INSET_X;
///
/// assert_eq!(LABEL_INSET_X, 6.0);
/// ```
pub const LABEL_INSET_X: f32 = 6.0;

/// How far the label's patch of background reaches past its text, each side,
/// in px.
///
/// This patch is what CUTS the field's top border, and the cut is the whole
/// point of the owner's choice (option C of the mock-up of 06/12/2026): the
/// label sits ON the border, half in and half out, with the line interrupted
/// behind it. Without the padding the border would touch the letters.
///
/// # Examples
///
/// ```rust
/// use crawrad_component::text_line::LABEL_PAD_X;
///
/// assert_eq!(LABEL_PAD_X, 3.0);
/// ```
pub const LABEL_PAD_X: f32 = 3.0;

/// Where a field's floating label sits, and how big it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloatingLabel {
    /// Font size of the small label, in POINTS.
    pub points: f32,
    /// Top of the label's line box, measured from the TOP OF THE FIELD and so
    /// negative: the line straddles the border instead of standing inside it.
    pub top: f32,
    /// Height of that line box, in px -- the patch of background is this tall.
    pub height: f32,
}

/// Where a field's floating label sits (issue #33, the owner's option C).
///
/// # It does not ask the field's height, and that is the point
///
/// The label lands ON the top border, half above it and half below, so the
/// field's own text never moves and never shrinks: an `Edit` at its birth size
/// of 200x24 carries a floating label exactly as a 44 px one does. That is
/// what the owner chose on 06/12/2026, over a reserved band inside the frame
/// (which needed a taller field) and over a label standing clear above the
/// frame (which stole 15 px from whatever sat on top).
///
/// The price of the choice is that the cut in the border has to be painted in
/// the colour of whatever is BEHIND the field, which each drawer resolves in
/// its own world: the generator walks the document's containers, the designer
/// canvas walks the scene's.
///
/// # Examples
///
/// ```rust
/// use crawrad_component::text_line::floating_label;
///
/// let f = floating_label(10.0);
/// assert_eq!(f.points, 7.5);
/// // half of the small line box is above the border, half below
/// assert_eq!(f.top, -f.height / 2.0);
/// // and the field's height never enters the sum
/// assert_eq!(floating_label(10.0), floating_label(10.0));
/// ```
pub fn floating_label(points: f32) -> FloatingLabel {
    let small = points * FLOAT_SCALE;
    let height = font_px(small);
    FloatingLabel {
        points: small,
        top: -height / 2.0,
        height,
    }
}

#[cfg(test)]
#[path = "test/text_line/test.rs"]
mod tests;
