//! The strip of the open documents: more tabs than fit in it stay within reach.
//!
//! The strip is a horizontal `PortalList`, that draws only the tabs in sight. What is
//! here answers which are out of sight, brings one into it, and lets the wheel run along
//! the strip.

use makepad_widgets::*;

/// What the strip remembers between two draws.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TabStrip {
    /// The tab whose close button the pointer is over.
    closing: Option<usize>,
    /// The tab in front, how many there were, and the width they had, when the strip was
    /// last moved to show it.
    shown: Option<(Option<usize>, usize, i64)>,
}

impl TabStrip {
    /// The tab whose close button the pointer is over: a drawing laid over a button cannot
    /// see that button's own hover (#194).
    pub fn closing(&self) -> Option<usize> {
        self.closing
    }

    /// Follows the pointer `at` over the close buttons, each the child `close` of its tab.
    /// Whether another one, or none, is under it now.
    pub fn hover(&mut self, cx: &Cx, list: &PortalListRef, close: &[LiveId], at: DVec2) -> bool {
        let first = list.first_id();
        let under = (first..=first + list.visible_items() + 1).find(|tab| {
            let button = list.get_item(*tab).map(|(_, item)| item.widget(close));
            button.is_some_and(|button| button.area().rect(cx).contains(at))
        });
        std::mem::replace(&mut self.closing, under) != under
    }

    /// Moves the strip when the tab in `front` is another one, or the room for the `count`
    /// tabs changed, and it is not whole in sight. The wheel moves it away again.
    pub fn follow(
        &mut self,
        cx: &mut Cx,
        list: &PortalListRef,
        front: Option<usize>,
        count: usize,
    ) {
        let width = list.area().rect(cx).size.x.round() as i64;
        let now = Some((front, count, width));
        if self.shown == now {
            return;
        }
        self.shown = now;
        let Some(front) = front.filter(|front| *front < count) else {
            return;
        };
        if !is_whole(cx, list, front) {
            list.set_first_id_and_scroll(front, 0.0);
            list.redraw(cx);
        }
    }
}

/// The tabs, of `count`, that are not whole in sight, in their order.
pub fn unseen(cx: &Cx, list: &PortalListRef, count: usize) -> Vec<usize> {
    if list.area().rect(cx).size.x <= 0.0 {
        return Vec::new();
    }
    (0..count).filter(|tab| !is_whole(cx, list, *tab)).collect()
}

/// Runs along the strip with the wheel, over it. Whether it was for the strip.
pub fn wheel(cx: &mut Cx, event: &Event, list: &PortalListRef) -> bool {
    let Event::Scroll(e) = event else {
        return false;
    };
    // The strip already obeys a wheel that goes sideways
    if !list.area().rect(cx).contains(e.abs) || e.scroll.x != 0.0 || e.scroll.y == 0.0 {
        return false;
    }
    list.set_first_id_and_scroll(list.first_id(), list.scroll_position() - e.scroll.y);
    list.redraw(cx);
    true
}

fn is_whole(cx: &Cx, list: &PortalListRef, tab: usize) -> bool {
    let strip = list.area().rect(cx);
    let item = list.get_item(tab).map(|(_, item)| item.area().rect(cx));
    item.is_some_and(|tab| fits(tab, strip))
}

/// Whether all the width of `tab` is inside `strip`, but for half a pixel.
fn fits(tab: Rect, strip: Rect) -> bool {
    let end = |rect: Rect| rect.pos.x + rect.size.x;
    tab.size.x > 0.0 && tab.pos.x >= strip.pos.x - 0.5 && end(tab) <= end(strip) + 0.5
}

#[cfg(test)]
#[path = "test/tab_strip/test.rs"]
mod tests;
