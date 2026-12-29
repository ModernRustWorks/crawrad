//! The parts of a component, kept from a search by name that comes from outside.
//!
//! Makepad looks a widget up by name through the whole tree, and the first one
//! wins. A form with a grid and a label called `lbl_error` found the label the grid
//! has inside, so its own was never hidden, coloured or shown. A field marked
//! `#[find]` is the only place a search goes on in, and this one has nothing: the
//! component still reaches its parts through its `view`.

use makepad_widgets::*;

/// The empty place where a search from outside ends.
#[derive(Default)]
pub struct Closed;

impl Closed {
    pub fn find_widgets(&self, _path: &[LiveId], _cached: WidgetCache, _results: &mut WidgetSet) {}

    pub fn uid_to_widget(&self, _uid: WidgetUid) -> WidgetRef {
        WidgetRef::empty()
    }
}

#[cfg(test)]
#[path = "test/parts/test.rs"]
mod tests;
