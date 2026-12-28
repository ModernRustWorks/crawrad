//! Where a hint goes: beside the mouse, and always inside the window.

use crawrad_note::note;
use makepad_widgets::*;

/// The widest a letter of a hint is taken to be, and what is around the text.
const LETTER: f64 = 7.0;
const AROUND: f64 = 24.0;
const HEIGHT: f64 = 34.0;

/// Where the hint `text` starts for a mouse at `mouse`, in a window of size `window`.
#[note("hint-place-hint-at")]
pub fn hint_at(mouse: DVec2, window: DVec2, text: &str) -> DVec2 {
    let wide = text.chars().count() as f64 * LETTER + AROUND;
    let x = (mouse.x + 12.0).min(window.x - wide).max(0.0);
    let below = mouse.y + 20.0;
    let y = if below + HEIGHT > window.y {
        mouse.y - HEIGHT
    } else {
        below
    };
    DVec2 { x, y }
}

/// What the first of `names` under `at` is called: each is a widget of `place`
/// and the words of its hint. One that is hidden is not there.
#[note("hint-place-named-at")]
pub fn named_at(
    cx: &Cx,
    place: &WidgetRef,
    names: &[(&'static str, &'static str)],
    at: DVec2,
) -> Option<&'static str> {
    let there = |name: &str| {
        let widget = place.widget(&[LiveId::from_str(name)]);
        widget.visible() && widget.area().rect(cx).contains(at)
    };
    names.iter().find(|(name, _)| there(name)).map(|n| n.1)
}

/// The row of `list` that is drawn under `at`.
#[note("hint-place-row-at")]
pub fn row_at(cx: &Cx, list: &PortalListRef, at: DVec2) -> Option<(usize, WidgetRef)> {
    let first = list.first_id();
    let shown = first..first + list.visible_items() + 1;
    let rows = shown.filter_map(|i| Some((i, list.get_item(i)?.1)));
    let mut under = rows.filter(|(_, row)| row.area().rect(cx).contains(at));
    under.next()
}

#[cfg(test)]
#[path = "test/hint_place/test.rs"]
mod tests;
