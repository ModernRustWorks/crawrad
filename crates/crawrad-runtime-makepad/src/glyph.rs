//! **The Glyph of a button**: a picture left of the caption, the
//! first of `NumGlyphs` side by side in it, the two centred together.
//!
//! A makepad `Button` draws no bitmap of its own, so the generated button
//! has a sibling view `<field>_glyph` as large as itself — the button keeps
//! every click. In its middle stand `pic`, clipped to one glyph with the
//! picture's `img` inside, and `room`, the caption again with no colour: it
//! only takes the width the button's own caption takes, in the same font.
//! This shows the picture there (decoded once per picture by
//! [`crate::picture::show`]) and makes room for it in the caption.

use crawrad_note::note;
use makepad_widgets::*;

#[note("glyph-side")]
pub const SIDE: f64 = 16.0;

/// How much shows of the picture of a button that is off, as faint as its caption.
pub const OFF_ALPHA: f32 = 0.4;

/// The room between the picture and the caption (the classic `Spacing`).
pub const GAP: f64 = 4.0;

#[note("glyph-shown")]
#[derive(Debug, Clone, Default)]
pub struct Shown {
    picture: crate::picture::Shown,
    slot: Option<(bool, i64, bool, String)>,
}

#[note("glyph-show")]
pub fn show(
    cx: &mut Cx,
    ui: &WidgetRef,
    path: &[LiveId],
    button: &WidgetRef,
    bytes: &[u8],
    num_glyphs: i64,
    visible: bool,
    shown: &mut Shown,
) {
    crate::picture::show(cx, ui, path, bytes, &mut shown.picture);
    let has = visible && crate::picture::kind_of(bytes).is_some();
    let n = num_glyphs.max(1);
    let caption = button.text();
    let off = button.disabled(cx);
    let slot = (has, n, off, caption.clone());
    if shown.slot.as_ref() == Some(&slot) {
        return;
    }
    shown.slot = Some(slot);
    let glyph = ui.widget(path);
    glyph.set_visible(cx, has);
    let strip = SIDE * n as f64;
    let gap = if caption.is_empty() { 0.0 } else { GAP };
    let picture = glyph.widget(id!(pic));
    picture.apply_over(cx, live! { margin: { right: (gap) } });
    let shows = if off { f64::from(OFF_ALPHA) } else { 1.0 };
    picture.image(id!(img)).apply_over(
        cx,
        live! { width: (strip), height: (SIDE), draw_bg: { opacity: (shows) } },
    );
    glyph.label(id!(room)).set_text(cx, &caption);
    // The caption is centred in what the picture and the gap leave, which puts the
    // two together in the middle of the button.
    let left = if has { SIDE + gap } else { 0.0 };
    // the whole padding: a partial one leaves the other sides at zero and
    // the caption slides up out of the box
    button.apply_over(
        cx,
        live! { padding: { left: (left), right: 0.0, top: 0.0, bottom: 0.0 } },
    );
}
