//! **Classic RAD `Enabled` on any control**.
//!
//! A generated form stores `enabled` in every control's struct, and before
//! this the Makepad target never handed it to a widget: a disabled control
//! stayed fully interactive. Makepad 1.0.0 does not make it one call:
//!
//! - every widget dims itself with the `disabled` animator
//!   (`WidgetRef::set_disabled`, `makepad-widgets-1.0.0/src/widget.rs:669`);
//! - only `Button` also stops taking clicks, on its own `enabled` field
//!   (`src/button.rs:604`, the gate on `FingerDown` / `FingerUp`; setter
//!   `ButtonRef::set_enabled`, `:860`);
//! - `CheckBox`, `RadioButton` and `TextInput` keep taking input while dimmed,
//!   so the generated `handle_actions` drops a disabled control's events, and a
//!   disabled `Edit` / `Memo` is read-only.
//!
//! [`apply`] is the one call the generated sync makes per control, so the
//! behaviour lives here and not in a hand-written line per class (ADR 0036).

use crawrad_note::note;
use makepad_widgets::*;

use crate::combo_box::CrawradComboBoxWidgetRefExt;

/// The `disabled` pair, declared once and plugged into a widget's own
/// `impl Widget` block with a single line.
///
/// Makepad stops half way: `Widget::set_disabled` and `Widget::disabled`
/// exist, but their defaults are an empty body and a bare `false`
/// (`makepad-widgets-1.0.0/src/widget.rs:138` and `:141`), so a widget that
/// does not override them ACCEPTS every call and discards it, with no error.
/// Upstream's own widgets override the pair over an animator; ours have no
/// animator (measured: zero `#[animator]` fields in this crate), so the state
/// lives in a plain `disabled` field and the appearance follows from it.
///
/// There is no `#[disabled]` field attribute to lean on either: the derive
/// generates `impl WidgetNode`, while this pair belongs to `Widget`.
///
/// Usage, inside `impl Widget for X` and over a `disabled: bool` field:
///
/// ```ignore
/// impl Widget for CrawradFormCard {
///     crawrad_disabled!();
///     fn draw_walk(...) { ... }
/// }
/// ```
#[macro_export]
macro_rules! crawrad_disabled {
    () => {
        $crate::crawrad_disabled!(@over disabled, |v: bool| v);
    };
    // Over a widget's own `enabled` field, inverted. The palette widgets
    // (`chips`, `breadcrumb`, `multi_select`, `pagination`, `check_list`)
    // already carry one and already refuse input and dim over it; giving them
    // a second `disabled` field would mean two truths about one state, and
    // the pair below would answer from the wrong one.
    (enabled) => {
        fn set_disabled(&mut self, cx: &mut Cx, disabled: bool) {
            if self.enabled == disabled {
                self.enabled = !disabled;
                self.redraw(cx);
            }
        }

        fn disabled(&self, _cx: &Cx) -> bool {
            !self.enabled
        }
    };
    (@over $field:ident, $_f:expr) => {
        fn set_disabled(&mut self, cx: &mut Cx, disabled: bool) {
            if self.$field != disabled {
                self.$field = disabled;
                self.redraw(cx);
            }
        }

        fn disabled(&self, _cx: &Cx) -> bool {
            self.$field
        }
    };
}

#[note("enabled-mark-disabled")]
fn mark_disabled() -> Vec4 {
    vec4(1.0, 1.0, 1.0, 0.15)
}

#[note("enabled-disabled-mark")]
pub fn disabled_mark(cx: &mut Cx, ui: &WidgetRef, path: &[LiveId], checked: bool) {
    let mark = if checked {
        mark_disabled()
    } else {
        vec4(0.0, 0.0, 0.0, 0.0)
    };
    ui.widget(path)
        .apply_over(cx, live! { draw_bg: { mark_color_disabled: (mark) } });
}

/// Shows `widget` as `enabled` or not, when it is not shown so already.
///
/// The widgets of Makepad begin their animation again each time they are told, even
/// what they are: a form with a `Timer` was drawn at every refresh of the screen.
pub fn dim(cx: &mut Cx, widget: &WidgetRef, enabled: bool) {
    if widget.disabled(cx) == enabled {
        widget.set_disabled(cx, !enabled);
    }
}

#[note("enabled-apply")]
pub fn apply(cx: &mut Cx, ui: &WidgetRef, path: &[LiveId], enabled: bool) {
    let widget = ui.widget(path);
    // No early return for the whole of it: a widget that does not say whether it is
    // disabled would then never reach `set_enabled` below, and a combo box switched
    // off stayed off for the rest of the session.
    dim(cx, &widget, enabled);
    let button = ui.button(path);
    if button.borrow().is_some() {
        button.set_enabled(cx, enabled);
    }
    let combo_box = ui.crawrad_combo_box(path);
    if combo_box.borrow().is_some() {
        combo_box.set_enabled(cx, enabled);
    }
}

#[cfg(test)]
#[path = "test/enabled/test.rs"]
mod tests;
