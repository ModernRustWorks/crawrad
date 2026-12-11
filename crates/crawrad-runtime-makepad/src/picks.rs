//! **What a gesture picked**: the row a list's button was pressed on, the
//! class a palette drag carries. Pure reads of Makepad's own answers,
//! moved out of the IDE shell so the shell keeps only its wiring.

use crawrad_note::note;
use makepad_widgets::*;

/// The row of `list` whose `alvo` button `actions` clicked, if any.
#[note("picks-clicked-row")]
pub fn clicked_row(list: &PortalListRef, actions: &Actions) -> Option<usize> {
    let mut rows = list.items_with_actions(actions).into_iter();
    rows.find_map(|(i, item)| item.button(id!(alvo)).clicked(actions).then_some(i))
}

/// The class a drag from the component palette carries, if it is one.
#[note("picks-palette-class")]
pub fn palette_class(items: &[DragItem]) -> Option<String> {
    items.iter().find_map(|i| match i {
        DragItem::FilePath { path, internal_id }
            if *internal_id == Some(live_id!(crawrad_paleta)) =>
        {
            Some(path.clone())
        }
        _ => None,
    })
}
