//! **Drawing a view whose list is a `PortalList`**: the loop every panel
//! with a list of rows writes -- take the list from the draw step, tell it
//! how many rows there are, and draw the ones on screen.

use makepad_widgets::*;

/// Draws `view`, and for its `PortalList` the `count` rows: `row` is given
/// each visible row's index and draws that row's item.
pub fn draw_portal_rows(
    view: &mut View,
    cx: &mut Cx2d,
    scope: &mut Scope,
    walk: Walk,
    count: usize,
    mut row: impl FnMut(&mut Cx2d, &mut Scope, &mut PortalList, usize),
) -> DrawStep {
    while let Some(step) = view.draw_walk(cx, scope, walk).step() {
        let list = step.as_portal_list();
        let Some(mut list) = list.borrow_mut() else {
            continue;
        };
        list.set_item_range(cx, 0, count);
        while let Some(i) = list.next_visible_item(cx) {
            row(cx, scope, &mut list, i);
        }
    }
    DrawStep::done()
}
