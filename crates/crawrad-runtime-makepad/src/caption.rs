//! A generated window's caption buttons, drawn like the IDE's (#404).
//!
//! Makepad's own `DesktopButton` only strokes its mark: Close never turns red
//! under the mouse, and the maximize square never becomes the restore glyph
//! when the window is maximized. The two buttons, `CrawradCaptionMax` and `CrawradCaptionClose`, live in
//! `borderless.rs` with the other small variants of Makepad's widgets: they keep
//! Makepad's widget and its clicks, and draw a hover background, a red Close
//! and both glyphs. [`show_maximized`] picks the glyph from the window's state.

use crawrad_note::note;
use makepad_widgets::*;

/// Shows the restore glyph on the maximize button while the window is
/// maximized, and the single square otherwise. Makepad reports a maximized
/// window as `is_fullscreen` in its geometry on Windows.
#[note("caption-show-maximized")]
pub fn show_maximized(cx: &mut Cx, ui: &WidgetRef, maximized: bool) {
    let button = ui.widget(id!(caption_bar.windows_buttons.max));
    if maximized {
        button.apply_over(cx, live! { draw_bg: { button_type: WindowsMaxToggled } });
    } else {
        button.apply_over(cx, live! { draw_bg: { button_type: WindowsMax } });
    }
    button.redraw(cx);
}
