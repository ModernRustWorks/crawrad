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

/// Whether the group of `tab` touches the left side of the dock.
///
/// Every splitter above it that has two sides has it on the left one.
#[note("dock-touches-left")]
pub fn touches_left(arrangement: &HashMap<LiveId, DockItem>, tab: LiveId) -> bool {
    let mut at = vec![live_id!(root)];
    while let Some(id) = at.pop() {
        match arrangement.get(&id) {
            Some(DockItem::Splitter { axis, a, b, .. }) => {
                at.push(*a);
                if matches!(axis, SplitterAxis::Vertical) {
                    at.push(*b);
                }
            }
            Some(DockItem::Tabs { tabs, .. }) if tabs.contains(&tab) => return true,
            _ => {}
        }
    }
    false
}

/// The frame of a side panel, for where it is docked.
///
/// It is open to what is on its left when `joined`, and a whole card `gap` away
/// from it when not.
///
/// The frame's shader reads `instance joined`. Written only when it changes, so
/// it may be called with every picture.
#[note("dock-fit-frame")]
pub fn fit_frame(cx: &mut Cx, panel: &ViewRef, joined: bool, gap: f64) {
    let left = if joined { 0.0 } else { gap };
    if panel.borrow().is_none_or(|v| v.walk.margin.left == left) {
        return;
    }
    let joined = f64::from(u8::from(joined));
    panel.apply_over(
        cx,
        live! { margin: { left: (left) }, draw_bg: { joined: (joined) } },
    );
    panel.redraw(cx);
}

/// Where a panel that is in no group goes back to.
#[note("dock-side")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Side {
    /// A column of that width at the left of everything.
    Left(f64),
    /// A column of that width at the right of the group of the centre.
    Right(LiveId, f64),
    /// A tab of this group, or of another when it is not there.
    Among(LiveId),
}

/// The arrangement with a panel put back in it, shown.
///
/// `panel` is the group it has when it is a column, its tab and what the tab
/// is. `None` when there is nothing to put it beside.
#[note("dock-put-back")]
pub fn put_back(
    mut all: HashMap<LiveId, DockItem>,
    panel: (LiveId, LiveId, DockItem),
    side: Side,
) -> Option<HashMap<LiveId, DockItem>> {
    let (group, tab, item) = panel;
    let root = live_id!(root);
    match side {
        Side::Right(center, width) => {
            let rest = live_id!(dock_rest);
            let mut beside = false;
            for item in all.values_mut() {
                if let DockItem::Splitter { a, b, .. } = item {
                    for one in [a, b].into_iter().filter(|one| **one == center) {
                        *one = rest;
                        beside = true;
                    }
                }
            }
            let pair = side_by_side(center, group, SplitterAlign::FromB(width));
            if beside {
                all.insert(rest, pair);
            } else if let Some(item) = all.remove(&root) {
                all.extend([(center, item), (root, pair)]);
            }
            all.insert(group, lone_group(tab));
        }
        Side::Left(width) => {
            let old = live_id!(antigo_root);
            let item = all.remove(&root)?;
            let pair = side_by_side(group, old, SplitterAlign::FromA(width));
            all.extend([(old, item), (root, pair), (group, lone_group(tab))]);
        }
        Side::Among(first) => {
            let mut groups: Vec<_> = all
                .iter_mut()
                .filter_map(|(id, item)| match item {
                    DockItem::Tabs { tabs, selected, .. } => Some((*id, tabs, selected)),
                    _ => None,
                })
                .collect();
            groups.sort_by_key(|(id, ..)| (*id != first, id.0));
            let (_, tabs, selected) = groups.into_iter().next()?;
            if !tabs.contains(&tab) {
                tabs.push(tab);
            }
            *selected = tabs.len().saturating_sub(1);
        }
    }
    all.insert(tab, item);
    Some(all)
}

/// The least a column is left with when a panel leaves it.
const LEAST: f64 = 200.0;
/// How far the mouse goes, button down, before a press is a pull.
const PULL: f64 = 8.0;
/// How much of the top of a panel it is pulled by: its header.
const HEADER: f64 = 34.0;

/// A panel pulled by its header to another place of the dock.
///
/// For a dock with no bar of tabs, which is where Makepad starts a drag.
#[note("dock-paneldrag")]
#[derive(Debug, Default)]
pub struct PanelDrag {
    pressed: Option<(LiveId, DVec2)>,
    /// The dock shows where the panel would go.
    shown: bool,
}

impl PanelDrag {
    /// Starts the drag when one of `panels` is pulled by its header.
    ///
    /// Called after the widgets saw the event: a press that a button of the
    /// header took pulls nothing. The body of the window, behind every panel,
    /// takes what nothing else did, and that one still pulls.
    #[note("dock-paneldrag-pull")]
    pub fn pull(&mut self, cx: &mut Cx, event: &Event, dock: &DockRef, shown: &[LiveId]) {
        match event {
            Event::MouseDown(e) if e.button.is_primary() => {
                let place = |tab: &LiveId| (*tab, dock.item(*tab).area().rect(cx));
                let panels: Vec<_> = shown.iter().map(place).collect();
                let took = e.handled.get();
                let free = took.is_empty() || behind(took.rect(cx), &panels, e.abs);
                self.pressed = header_at(&panels, e.abs)
                    .filter(|_| free)
                    .map(|tab| (tab, e.abs));
            }
            Event::MouseUp(_) => self.pressed = None,
            Event::MouseMove(e) => {
                if let Some((tab, _)) = self
                    .pressed
                    .take_if(|(_, at)| (e.abs - *at).length() > PULL)
                {
                    // A path, though it is none: Windows drags nothing else
                    cx.start_dragging(vec![DragItem::FilePath {
                        path: "panel".into(),
                        internal_id: Some(tab),
                    }]);
                }
            }
            _ => {}
        }
    }

    /// Shows where the panel would go, and answers where it was dropped.
    ///
    /// The first answer is `true` when the event was of a panel being dragged;
    /// the second is its tab and the point.
    ///
    /// Called before the widgets see the event, or the one under the mouse
    /// would take the panel for something of its own.
    #[note("dock-paneldrag-follow")]
    pub fn follow(
        &mut self,
        cx: &mut Cx,
        event: &Event,
        dock: &DockRef,
        panels: &[LiveId],
    ) -> (bool, Option<(LiveId, DVec2)>) {
        match event {
            Event::Drag(e) if dragged(&e.items, panels).is_some() => {
                self.shown = true;
                let hit = DragHitEvent {
                    modifiers: e.modifiers,
                    abs: e.abs,
                    rect: dock.area().rect(cx),
                    state: DragState::Over,
                    items: e.items.clone(),
                    response: e.response.clone(),
                };
                end_drag(cx, dock);
                dock.accept_drag(cx, hit, DragResponse::Move);
                (true, None)
            }
            Event::Drop(e) => match dragged(&e.items, panels) {
                Some(tab) => {
                    self.forget(cx, dock);
                    (true, Some((tab, e.abs)))
                }
                None => (false, None),
            },
            // Given up: Windows says no more than that the button is up
            Event::DragEnd | Event::MouseUp(_) => {
                self.forget(cx, dock);
                (false, None)
            }
            _ => (false, None),
        }
    }

    /// Takes the place shown out of the picture.
    fn forget(&mut self, cx: &mut Cx, dock: &DockRef) {
        if std::mem::take(&mut self.shown) {
            end_drag(cx, dock);
        }
    }
}

/// Tells the dock that a drag is over, which Windows never does. The place it
/// shows is in a layer of its own, drawn again only when the dock hears this.
fn end_drag(cx: &mut Cx, dock: &DockRef) {
    dock.handle_event(cx, &Event::DragEnd, &mut Scope::empty());
}

/// The panel whose header is at `at`.
fn header_at(panels: &[(LiveId, Rect)], at: DVec2) -> Option<LiveId> {
    panels.iter().find_map(|(tab, r)| {
        let size = dvec2(r.size.x, r.size.y.min(HEADER));
        Rect { pos: r.pos, size }.contains(at).then_some(*tab)
    })
}

/// Whether what is at `taker` is behind the panel at `at`, and no part of it.
fn behind(taker: Rect, panels: &[(LiveId, Rect)], at: DVec2) -> bool {
    let end = |r: Rect| r.pos + r.size;
    let inside = |r: Rect| {
        taker.pos.x <= r.pos.x
            && taker.pos.y <= r.pos.y
            && end(taker).x >= end(r).x
            && end(taker).y >= end(r).y
    };
    let under = panels.iter().find(|(_, r)| r.contains(at));
    under.is_some_and(|(_, r)| inside(*r))
}

/// The panel that a drag carries, if it is one of `panels`.
fn dragged(items: &[DragItem], panels: &[LiveId]) -> Option<LiveId> {
    items.iter().find_map(|item| match item {
        DragItem::FilePath {
            internal_id: Some(tab),
            ..
        } if panels.contains(tab) => Some(*tab),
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

/// The arrangement after a panel was moved or taken away, with its room right.
///
/// The dock splits a column in two when a panel is docked in it, and squeezes
/// what was there. Here the outer column grows by the `width` of the panel, and
/// gives it back when the panel leaves. `before` is how it was before the move.
/// `None` when every column is already as it should be.
#[note("dock-settled")]
pub fn settled(
    before: &HashMap<LiveId, DockItem>,
    mut after: HashMap<LiveId, DockItem>,
    tab: LiveId,
    width: f64,
) -> Option<HashMap<LiveId, DockItem>> {
    let mut changed = false;
    if let Some((outer, Some(own))) = outer_column(before, tab) {
        widen(&mut after, outer, -own);
        changed = true;
    }
    if let Some(wide) = as_wide(after.clone(), tab, width) {
        after = wide;
        changed = true;
        if let Some((outer, _)) = outer_column(&after, tab) {
            widen(&mut after, outer, width);
        }
    }
    changed.then_some(after)
}

/// The splitter whose column of a fixed width holds the one of `tab`, a panel
/// beside another in it, and how wide the panel is, when that is fixed.
fn outer_column(all: &HashMap<LiveId, DockItem>, tab: LiveId) -> Option<(LiveId, Option<f64>)> {
    let beside = |one: LiveId| {
        all.iter().find_map(|(id, item)| match item {
            DockItem::Splitter {
                axis: SplitterAxis::Horizontal,
                align,
                a,
                b,
            } if *a == one || *b == one => Some((
                *id,
                match align {
                    SplitterAlign::FromA(w) if *a == one => Some(*w),
                    SplitterAlign::FromB(w) if *b == one => Some(*w),
                    _ => None,
                },
            )),
            _ => None,
        })
    };
    if group_of(all, tab)?.0.len() > 1 {
        return None;
    }
    let (split, own) = beside(group_id(all, tab)?)?;
    let (outer, fixed) = beside(split)?;
    fixed.map(|_| (outer, own))
}

/// The column of a fixed width of a splitter wider by `more`, and never closed.
fn widen(all: &mut HashMap<LiveId, DockItem>, splitter: LiveId, more: f64) {
    if let Some(DockItem::Splitter { align, .. }) = all.get_mut(&splitter) {
        match align {
            SplitterAlign::FromA(w) | SplitterAlign::FromB(w) => *w = (*w + more).max(LEAST),
            SplitterAlign::Weighted(_) => {}
        }
    }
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
