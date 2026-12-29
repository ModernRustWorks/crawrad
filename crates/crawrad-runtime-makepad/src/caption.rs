//! A generated window's caption buttons, drawn like the IDE's (#404).
//!
//! Makepad's own `DesktopButton` only strokes its mark: Close never turns red
//! under the mouse, and the maximize square never becomes the restore glyph
//! when the window is maximized. The two buttons, `CrawradCaptionMax` and `CrawradCaptionClose`, live in
//! `borderless.rs` with the other small variants of Makepad's widgets: they keep
//! Makepad's widget and its clicks, and draw a hover background, a red Close
//! and both glyphs. [`show_maximized`] picks the glyph from the window's state.
//!
//! The bar is drawn inside the window, so [`make_room`] opens the window that
//! much taller than the form (#420).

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

/// Opens the window with the whole form visible under its title bar (#420).
///
/// Where Makepad draws the bar itself (Windows), it takes its height from the
/// window's own content. Called at `Event::Startup`, before the window exists.
#[note("caption-make-room")]
pub fn make_room(cx: &mut Cx, ui: &WidgetRef, form: DVec2) {
    let size = opening_size(form, ui.view(id!(caption_bar)).visible());
    ui.apply_over(cx, live! { window: { inner_size: (size) } });
}

/// Opens the window with no title bar, for a form whose `border_style` is `bsNone`.
///
/// Called at `Event::Startup`, before the window exists. It is the bar Makepad draws
/// (Windows) that goes; macOS and Linux keep the one of the system.
pub fn hide(cx: &mut Cx, ui: &WidgetRef, form: DVec2) {
    let size = opening_size(form, false);
    ui.apply_over(cx, live! { window: { inner_size: (size) } });
    // Last: the window shows its bar again every time something is applied to it
    ui.view(id!(caption_bar)).set_visible(cx, false);
}

/// The person cannot make the window smaller than a form of `smallest`, with
/// the title bar where Makepad draws it.
///
/// Called once the window exists. A browser's page and a phone's screen have
/// the size they have: there it does nothing.
pub fn limit(cx: &mut Cx, ui: &WidgetRef, window: WindowId, smallest: DVec2) {
    if cfg!(any(windows, target_os = "macos", target_os = "linux")) {
        let size = opening_size(smallest, ui.view(id!(caption_bar)).visible());
        cx.limit_window_size(window, size);
    }
}

/// What a project on the published `makepad-platform` gets from [`limit`]:
/// nothing, but it compiles. On CrawRAD's own copy `Cx` has a method of this
/// name, and a type's own method always comes before a trait's.
pub trait WithoutWindowLimit {
    fn limit_window_size(&mut self, _window: WindowId, _size: DVec2) {}
}

impl WithoutWindowLimit for Cx {}

/// A title bar drawn by the program, on a Mac: the system's three buttons are over the
/// left of the window, so `bar` begins after them and `own`, with its buttons, is hidden.
/// On the other systems it does nothing.
pub fn leave_to_the_system(cx: &mut Cx, bar: &ViewRef, own: &[LiveId]) {
    if cfg!(target_os = "macos") {
        bar.apply_over(cx, live! { padding: { left: 78.0 } });
        bar.view(own).set_visible(cx, false);
    }
}

fn opening_size(form: DVec2, caption: bool) -> DVec2 {
    let bar = if caption {
        crate::anchors::CAPTION_BAR
    } else {
        0.0
    };
    dvec2(form.x, form.y + bar)
}

#[cfg(test)]
#[path = "test/caption/test.rs"]
mod tests;
