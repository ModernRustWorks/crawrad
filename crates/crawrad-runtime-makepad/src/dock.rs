//! Dock layout persistence and recovery helpers for Makepad.
//!
//! Provides serialization, deserialization, and hierarchy repair for
//! Makepad's `Dock` arrangements.

use std::collections::HashMap;

use crawrad_note::note;
use makepad_widgets::makepad_micro_serde::{DeRon, SerRon};
use makepad_widgets::splitter::{SplitterAlign, SplitterAxis};
use makepad_widgets::*;

#[note("dock-file-name")]
pub const FILE_NAME: &str = "makepad-dock-layout.ron";

#[note("dock-format-version")]
pub const FORMAT_VERSION: u32 = 1;

#[note("dock-marker")]
pub fn marker() -> String {
    format!("crawrad-dock-layout {FORMAT_VERSION}")
}

#[note("dock-encode")]
pub fn encode(items: &HashMap<LiveId, DockItem>) -> String {
    format!("{}\n{}\n", marker(), items.serialize_ron())
}

#[note("dock-with-root-restored")]
pub fn with_root_restored(items: &HashMap<LiveId, DockItem>) -> Option<HashMap<LiveId, DockItem>> {
    let root = live_id!(root);
    if items.is_empty() || items.contains_key(&root) {
        return None;
    }
    let children: Vec<LiveId> = items
        .values()
        .flat_map(|item| match item {
            DockItem::Splitter { a, b, .. } => vec![*a, *b],
            _ => vec![],
        })
        .collect();
    let mut orphans = items
        .iter()
        .filter(|(id, item)| !matches!(item, DockItem::Tab { .. }) && !children.contains(id));
    let (orphan, _) = orphans.next()?;
    if orphans.next().is_some() {
        return None;
    }
    let mut repaired = items.clone();
    let item = repaired.remove(&orphan.clone())?;
    repaired.insert(root, item);
    Some(repaired)
}

#[note("dock-decode")]
pub fn decode(
    text: &str,
    is_valid_tab: impl Fn(LiveId) -> bool,
) -> Option<HashMap<LiveId, DockItem>> {
    let (head, body) = text.split_once('\n')?;
    if head.trim() != marker() {
        return None;
    }
    let items: HashMap<LiveId, DockItem> = DeRon::deserialize_ron(body).ok()?;
    if !items.contains_key(&live_id!(root)) {
        return None;
    }
    for (id, item) in &items {
        if matches!(item, DockItem::Tab { .. }) && !is_valid_tab(*id) {
            return None;
        }
    }
    Some(items)
}

#[note("dock-register-tab-names")]
pub fn register_tab_names<I, S>(names: I)
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    for name in names {
        let name_str = name.as_ref();
        assert!(
            LiveId::from_str_with_lut(name_str).is_ok(),
            "the tab id `{name_str}` collided with another already registered name"
        );
    }
}

#[cfg(test)]
#[path = "test/dock/test.rs"]
mod tests;

#[note("dock-side-by-side")]
pub fn side_by_side(a: LiveId, b: LiveId, align: SplitterAlign) -> DockItem {
    DockItem::Splitter {
        axis: SplitterAxis::Horizontal,
        align,
        a,
        b,
    }
}

/// The group of one tab.
pub fn lone_group(tab: LiveId) -> DockItem {
    DockItem::Tabs {
        tabs: vec![tab],
        selected: 0,
        closable: true,
    }
}

/// Three columns, each its group, the tab in it and what the tab is; the outer ones as
/// wide as said.
pub fn three_columns(
    columns: [(LiveId, LiveId, DockItem); 3],
    (first, last): (f64, f64),
) -> HashMap<LiveId, DockItem> {
    let ([left, center, right], rest) = (columns.each_ref().map(|one| one.0), live_id!(dock_rest));
    let mut all = HashMap::from([
        (
            live_id!(root),
            side_by_side(left, rest, SplitterAlign::FromA(first)),
        ),
        (
            rest,
            side_by_side(center, right, SplitterAlign::FromB(last)),
        ),
    ]);
    for (group, tab, item) in columns {
        all.extend([(group, lone_group(tab)), (tab, item)]);
    }
    all
}

/// The tabs of the group that holds `tab`, and which of them is selected.
#[note("dock-group-of")]
pub fn group_of(
    arrangement: &HashMap<LiveId, DockItem>,
    tab: LiveId,
) -> Option<(Vec<LiveId>, usize)> {
    arrangement.values().find_map(|item| match item {
        DockItem::Tabs { tabs, selected, .. } if tabs.contains(&tab) => {
            Some((tabs.clone(), (*selected).min(tabs.len().saturating_sub(1))))
        }
        _ => None,
    })
}

/// `mine` as a tab of the group that already holds one of `siblings`.
#[note("dock-joined-group")]
pub fn joined_group(
    mut arrangement: HashMap<LiveId, DockItem>,
    mine: LiveId,
    siblings: &[LiveId],
) -> Option<HashMap<LiveId, DockItem>> {
    let group = arrangement.iter().find_map(|(id, item)| match item {
        DockItem::Tabs { tabs, .. } if tabs.iter().any(|t| *t != mine && siblings.contains(t)) => {
            Some(*id)
        }
        _ => None,
    })?;
    take_out(&mut arrangement, mine);
    // In `siblings`' order, not the order they were opened: the owner wants
    // the terminal LAST even when Problems opens after it, as VS Code has it.
    let rank = |t: &LiveId| siblings.iter().position(|s| s == t);
    if let Some(DockItem::Tabs { tabs, selected, .. }) = arrangement.get_mut(&group) {
        let after = tabs
            .iter()
            .position(|t| rank(t).zip(rank(&mine)).is_some_and(|(a, m)| a > m));
        let at = after.unwrap_or(tabs.len());
        tabs.insert(at, mine);
        *selected = at;
    }
    Some(arrangement)
}

/// Maximizes the area that holds `tab`, or restores it from `was`.
#[note("dock-toggled-max")]
pub fn toggled_max(
    mut arrangement: HashMap<LiveId, DockItem>,
    tab: LiveId,
    was: Option<SplitterAlign>,
) -> Option<(HashMap<LiveId, DockItem>, Option<SplitterAlign>)> {
    let group = group_id(&arrangement, tab)?;
    let split = arrangement.values_mut().find_map(|item| match item {
        DockItem::Splitter { align, b, .. } if *b == group => Some(align),
        _ => None,
    })?;
    let before = *split;
    *split = was.unwrap_or(SplitterAlign::FromA(0.0));
    Some((arrangement, was.is_none().then_some(before)))
}

fn group_id(arrangement: &HashMap<LiveId, DockItem>, tab: LiveId) -> Option<LiveId> {
    arrangement.iter().find_map(|(id, item)| match item {
        DockItem::Tabs { tabs, .. } if tabs.contains(&tab) => Some(*id),
        _ => None,
    })
}

/// `mine` in a new strip under the group that holds `anchor`.
#[note("dock-born-under")]
pub fn born_under(
    mut arrangement: HashMap<LiveId, DockItem>,
    mine: LiveId,
    anchor: LiveId,
    height: f64,
) -> Option<HashMap<LiveId, DockItem>> {
    let group = arrangement.iter().find_map(|(id, item)| match item {
        DockItem::Tabs { tabs, .. } if tabs.contains(&anchor) => Some(*id),
        _ => None,
    })?;
    let parent = arrangement.iter().find_map(|(id, item)| match item {
        DockItem::Splitter { a, b, .. } if *a == group || *b == group => Some(*id),
        _ => None,
    })?;
    take_out(&mut arrangement, mine);
    let (split, bottom) = (LiveId::unique(), LiveId::unique());
    if let Some(DockItem::Splitter { a, b, .. }) = arrangement.get_mut(&parent) {
        if *a == group { *a = split } else { *b = split }
    }
    arrangement.insert(
        split,
        DockItem::Splitter {
            axis: SplitterAxis::Vertical,
            align: SplitterAlign::FromB(height),
            a: group,
            b: bottom,
        },
    );
    arrangement.insert(
        bottom,
        DockItem::Tabs {
            tabs: vec![mine],
            selected: 0,
            closable: true,
        },
    );
    Some(arrangement)
}

/// The column of `tab` as wide as said. The dock gives a column just made half
/// of the window. `None` when the tab is not alone in a column at a side.
pub fn as_wide(
    mut arrangement: HashMap<LiveId, DockItem>,
    tab: LiveId,
    width: f64,
) -> Option<HashMap<LiveId, DockItem>> {
    let group = group_id(&arrangement, tab)?;
    if group_of(&arrangement, tab)?.0.len() > 1 {
        return None;
    }
    let align = arrangement.values_mut().find_map(|item| match item {
        DockItem::Splitter {
            axis: SplitterAxis::Horizontal,
            align,
            a,
            b,
        } => match (*a == group, *b == group) {
            (true, _) => Some((align, SplitterAlign::FromA(width))),
            (_, true) => Some((align, SplitterAlign::FromB(width))),
            _ => None,
        },
        _ => None,
    })?;
    *align.0 = align.1;
    Some(arrangement)
}

/// Takes a tab out of whichever group holds it, keeping that group's
/// selection inside its bounds.
fn take_out(arrangement: &mut HashMap<LiveId, DockItem>, mine: LiveId) {
    for item in arrangement.values_mut() {
        if let DockItem::Tabs { tabs, selected, .. } = item
            && let Some(at) = tabs.iter().position(|t| *t == mine)
        {
            tabs.remove(at);
            *selected = (*selected).min(tabs.len().saturating_sub(1));
        }
    }
}
