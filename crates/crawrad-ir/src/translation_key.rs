//! Translatable property keys and key formatting rule.

use crate::{Item, NodeId, Value};

/// Translatable property keys declared across components.
pub const TRANSLATABLE: &[&str] = &["text", "hint", "title", "text_hint", "filter"];

/// Lists whose items the user reads, one translation for each.
pub const TRANSLATABLE_LISTS: &[&str] = &["items", "tabs"];

/// Lists that name items of another one by their text, so they follow it.
pub const LISTS_BY_TEXT: &[&str] = &["selected_items", "checked_items"];

/// The items of `list` that have a text, each with its position.
pub fn item_texts(list: &Value) -> Vec<(usize, String)> {
    let items = Item::list_from(list).into_iter().enumerate();
    items
        .map(|(index, item)| (index, item.text))
        .filter(|(_, text)| !text.is_empty())
        .collect()
}

/// The property part of the key of the item at `index` of the list `prop`.
pub fn item_prop(prop: &str, index: usize) -> String {
    format!("{prop}.{index}")
}

/// Computes the persistent translation key `"{form}.{node}.{prop}"`.
pub fn text_key(form: &str, node: &NodeId, prop: &str) -> String {
    format!("{form}.{node}.{prop}")
}

#[cfg(test)]
#[path = "test/translation_key/test.rs"]
mod tests;
