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

#[note("enabled-apply")]
pub fn apply(cx: &mut Cx, ui: &WidgetRef, path: &[LiveId], enabled: bool) {
    let widget = ui.widget(path);
    // No early return on the widget's current state. It read `disabled()`,
    // whose Makepad default answers a flat `false` for any widget that does
    // not override it, so re-enabling matched the guard and returned BEFORE
    // reaching `set_enabled` below: a combo box switched off stayed off for
    // the rest of the session. Every widget answers truthfully now, but the
    // guard bought nothing -- `set_disabled` already compares before storing,
    // and `set_enabled` is a field write -- while it keeps a way for the two
    // halves of this call to drift apart. Idempotence belongs in the setters.
    widget.set_disabled(cx, !enabled);
    let button = ui.button(path);
    if button.borrow().is_some() {
        button.set_enabled(cx, enabled);
    }
    let combo_box = ui.crawrad_combo_box(path);
    if combo_box.borrow().is_some() {
        combo_box.set_enabled(cx, enabled);
    }
}
