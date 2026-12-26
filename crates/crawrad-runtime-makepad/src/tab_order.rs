//! **Tab walks the form's controls in `TabOrder`**, as in classic RAD.
//!
//! makepad 1.0 has no Tab traversal at all: a `TextInput` reports the key as
//! unhandled and the focus stays put. The generated `handle_event` hands
//! every key to [`tab_key`] before the widgets see it, with the form's stops
//! already in Tab order (the generator sorts them: the `TabOrder` of each
//! container down to the control, then its own). Tab focuses the next stop
//! that is visible and enabled, Shift+Tab the previous one, wrapping round.
//! A `Memo` with `WantTabs` keeps its Tab and types it.

use crawrad_note::note;
use makepad_widgets::*;

#[note("tab-order-tabstop")]
pub type TabStop = (bool, bool, bool, WidgetRef);

#[note("tab-order-tab-key")]
pub fn tab_key(cx: &mut Cx, stops: &[TabStop], event: &Event) -> bool {
    let Event::KeyDown(key) = event else {
        return false;
    };
    let m = key.modifiers;
    if key.key_code != KeyCode::Tab || m.control || m.alt || m.logo {
        return false;
    }
    let at = stops.iter().position(|(.., w)| w.key_focus(cx));
    if at.is_some_and(|i| stops[i].1) {
        return false;
    }
    let active: Vec<bool> = stops.iter().map(|(on, ..)| *on).collect();
    let Some(next) = next(at, &active, !m.shift) else {
        return false;
    };
    give_keyboard(cx, &stops[next]);
    true
}

/// The control at `stop` takes the keyboard, with its text selected when it asks for it.
fn give_keyboard(cx: &mut Cx, (_, _, selects, widget): &TabStop) {
    widget.set_key_focus(cx);
    if *selects && let Some(mut text) = widget.as_text_input().borrow_mut() {
        text.select_all(cx);
    }
}

/// **A disabled control does not keep the keyboard.**
///
/// Tab already skips it -- [`tab_key`] walks only the stops whose `on` is
/// true -- but a click is a different door: makepad's own `TextInput` takes
/// the key focus on `FingerDown` without ever consulting `disabled`
/// (`makepad-widgets-1.0.0/src/text_input.rs`, where `set_disabled` only
/// toggles the animator), so a disabled edit still answered a click with a
/// blinking caret. The generated `handle_event` calls this right after the
/// widgets have had the event, and the focus goes back to nothing.
///
/// Answers whether it took the keyboard away, which is what the test reads.
#[note("tab-order-release-disabled")]
pub fn release_disabled(cx: &mut Cx, stops: &[TabStop]) -> bool {
    let mut released = false;
    for (on, .., widget) in stops {
        if !*on && widget.key_focus(cx) {
            cx.set_key_focus(Area::Empty);
            released = true;
        }
    }
    released
}

/// What comes of a form's `active_control` written by its code.
#[derive(Debug, PartialEq)]
enum Asked {
    /// The control at this stop takes the keyboard.
    Take(usize),
    /// It is not on the screen yet: asked again after the next event.
    Wait,
    /// Nobody keeps the keyboard.
    Release,
    /// No control of that name can have it now.
    Refuse,
}

/// `stops` says of each control whether it is on, and whether it was drawn.
fn asked(name: Option<&str>, names: &[&str], stops: &[(bool, bool)]) -> Asked {
    let Some(name) = name else {
        return Asked::Release;
    };
    match names.iter().position(|one| *one == name) {
        Some(at) if !stops[at].0 => Asked::Refuse,
        Some(at) if !stops[at].1 => Asked::Wait,
        Some(at) => Asked::Take(at),
        None => Asked::Refuse,
    }
}

#[note("tab-order-active-control")]
pub fn active_control(
    cx: &mut Cx,
    stops: &[TabStop],
    names: &[&str],
    seen: &mut Option<String>,
    active: &mut Option<String>,
) -> bool {
    // a widget never drawn has an empty area, which is also nobody's focus
    let drawn = |widget: &WidgetRef| !widget.area().is_empty();
    let holder = stops.iter().position(|(.., w)| drawn(w) && w.key_focus(cx));
    if active == seen {
        let now = holder.map(|at| names[at]);
        if active.as_deref() != now {
            *active = now.map(str::to_string);
            seen.clone_from(active);
        }
        return false;
    }
    let states: Vec<(bool, bool)> = stops.iter().map(|(on, .., w)| (*on, drawn(w))).collect();
    let asked = asked(active.as_deref(), names, &states);
    let released = matches!(asked, Asked::Release);
    match asked {
        Asked::Take(at) => give_keyboard(cx, &stops[at]),
        Asked::Release if holder.is_some() => cx.set_key_focus(Area::Empty),
        Asked::Release => {}
        Asked::Refuse => active.clone_from(seen),
        Asked::Wait => return false,
    }
    seen.clone_from(active);
    released
}

#[note("tab-order-next")]
pub fn next(at: Option<usize>, active: &[bool], forward: bool) -> Option<usize> {
    let count = active.len();
    let start = match (at, forward) {
        (Some(i), _) => i,
        (None, true) => count.checked_sub(1)?,
        (None, false) => 0,
    };
    (1..=count)
        .map(|step| {
            if forward {
                (start + step) % count
            } else {
                (start + count - step % count) % count
            }
        })
        .find(|i| active[*i])
}

#[cfg(test)]
#[path = "test/tab_order/test.rs"]
mod tests;
