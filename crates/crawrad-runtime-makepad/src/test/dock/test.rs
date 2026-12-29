use std::collections::HashMap;

use makepad_widgets::splitter::{SplitterAlign, SplitterAxis};
use makepad_widgets::*;

use crate::dock::*;

fn splitter(a: LiveId, b: LiveId) -> DockItem {
    DockItem::Splitter {
        axis: SplitterAxis::Horizontal,
        align: SplitterAlign::Weighted(0.5),
        a,
        b,
    }
}

fn tab_group(tab: LiveId) -> DockItem {
    DockItem::Tabs {
        tabs: vec![tab],
        selected: 0,
        closable: true,
    }
}

fn tab_item(name: &str) -> DockItem {
    DockItem::Tab {
        name: name.into(),
        template: live_id!(PermanentTab),
        kind: live_id!(PanelComponents),
    }
}

fn minimal_arrangement(tab: LiveId) -> HashMap<LiveId, DockItem> {
    HashMap::from([
        (
            live_id!(root),
            DockItem::Tabs {
                tabs: vec![tab],
                selected: 0,
                closable: true,
            },
        ),
        (tab, tab_item("x")),
    ])
}

#[test]
fn saved_arrangement_roundtrips() {
    let original = minimal_arrangement(live_id!(tab_components));
    let decoded = decode(&encode(&original), |_| true).expect("arrangement did not decode");
    assert_eq!(original.len(), decoded.len());
    assert!(decoded.contains_key(&live_id!(root)));
    assert!(decoded.contains_key(&live_id!(tab_components)));
}

#[test]
fn file_carries_format_version() {
    let text = encode(&minimal_arrangement(live_id!(tab_design)));
    assert!(text.starts_with(&format!("crawrad-dock-layout {FORMAT_VERSION}")));
}

#[test]
fn unknown_version_is_discarded() {
    let text = encode(&minimal_arrangement(live_id!(tab_design)));
    let other_version = text.replacen("crawrad-dock-layout 1", "crawrad-dock-layout 99", 1);
    assert!(decode(&other_version, |_| true).is_none());
    assert!(decode("invalid marker\n{}", |_| true).is_none());
    assert!(decode("", |_| true).is_none());
}

#[test]
fn unknown_tab_discards_arrangement() {
    let text = encode(&minimal_arrangement(live_id!(tab_extinct)));
    assert!(decode(&text, |id| id != live_id!(tab_extinct)).is_none());
}

#[test]
fn arrangement_without_root_is_discarded() {
    let mut no_root = minimal_arrangement(live_id!(tab_chat));
    no_root.remove(&live_id!(root));
    assert!(decode(&encode(&no_root), |_| true).is_none());
}

#[test]
fn tab_names_registration_succeeds() {
    register_tab_names(["tab_test_a", "tab_test_b"]);
}

#[test]
fn with_root_restored_gives_root_to_surviving_sibling() {
    let center_group = live_id!(dock_center);
    let right_group = live_id!(dock_right);
    let tab_design = live_id!(tab_design);
    let tab_chat = live_id!(tab_chat);

    let without_left = HashMap::from([
        (live_id!(dock_rest), splitter(center_group, right_group)),
        (center_group, tab_group(tab_design)),
        (right_group, tab_group(tab_chat)),
        (tab_design, tab_item("design")),
        (tab_chat, tab_item("chat")),
    ]);

    let repaired =
        with_root_restored(&without_left).expect("the arrangement lost root and must get it back");
    match repaired.get(&live_id!(root)) {
        Some(DockItem::Splitter { a, b, .. }) => {
            assert_eq!((*a, *b), (center_group, right_group));
        }
        other => panic!("expected root splitter, got {other:?}"),
    }
    assert!(!repaired.contains_key(&live_id!(dock_rest)));
    assert_eq!(repaired.len(), without_left.len());
}

#[test]
fn with_root_restored_single_tabs_becomes_root() {
    let center_group = live_id!(dock_center);
    let tab_design = live_id!(tab_design);
    let center_only = HashMap::from([
        (center_group, tab_group(tab_design)),
        (tab_design, tab_item("design")),
    ]);
    let repaired = with_root_restored(&center_only).expect("root is restored");
    assert!(matches!(
        repaired.get(&live_id!(root)),
        Some(DockItem::Tabs { .. })
    ));
}

#[test]
fn with_root_restored_intact_arrangement_untouched() {
    let intact = minimal_arrangement(live_id!(tab_design));
    assert!(with_root_restored(&intact).is_none());
    assert!(with_root_restored(&HashMap::new()).is_none());
}

#[test]
fn with_root_restored_ambiguous_two_orphans_returns_none() {
    let center_group = live_id!(dock_center);
    let right_group = live_id!(dock_right);
    let ambiguous = HashMap::from([
        (live_id!(dock_rest), splitter(center_group, right_group)),
        (live_id!(dock_left), tab_group(live_id!(tab_components))),
    ]);
    assert!(with_root_restored(&ambiguous).is_none());
}

/// **Three columns: the outer ones keep the width that was said**, and each group holds the
/// tab it came with.
#[test]
fn three_columns_hold_their_tabs() {
    let ids = [
        [live_id!(dock_left), live_id!(tab_a)],
        [live_id!(dock_center), live_id!(tab_b)],
        [live_id!(dock_right), live_id!(tab_c)],
    ];
    let all = three_columns(ids.map(|[g, t]| (g, t, tab_item("one"))), (300.0, 410.0));
    assert_eq!(all.len(), 8);
    let split = |id: LiveId| match &all[&id] {
        DockItem::Splitter { align, a, b, .. } => (*align, *a, *b),
        _ => panic!("not a splitter"),
    };
    let (align, a, rest) = split(live_id!(root));
    assert!(matches!(align, SplitterAlign::FromA(wide) if wide == 300.0) && a == ids[0][0]);
    let (align, a, b) = split(rest);
    assert!(matches!(align, SplitterAlign::FromB(wide) if wide == 410.0));
    assert_eq!([a, b], [ids[1][0], ids[2][0]]);
    for [_, tab] in ids {
        assert_eq!(group_of(&all, tab), Some((vec![tab], 0)));
    }
}

/// A column just made at a side takes the width asked for, measured from that
/// side; a tab among others, or alone in the window, keeps its place.
#[test]
fn a_new_column_is_as_wide_as_said() {
    let (left, right) = (live_id!(tab_design), live_id!(tab_inspector));
    let arrangement = HashMap::from([
        (
            live_id!(root),
            splitter(live_id!(group_a), live_id!(group_b)),
        ),
        (live_id!(group_a), tab_group(left)),
        (live_id!(group_b), tab_group(right)),
    ]);
    let align = |tab| match as_wide(arrangement.clone(), tab, 300.0)
        .expect("a column of its own")
        .get(&live_id!(root))
    {
        Some(DockItem::Splitter { align, .. }) => *align,
        _ => panic!("the root is a splitter"),
    };
    assert!(matches!(align(left), SplitterAlign::FromA(w) if w == 300.0));
    assert!(matches!(align(right), SplitterAlign::FromB(w) if w == 300.0));
    assert!(as_wide(minimal_arrangement(left), left, 300.0).is_none());
}

/// Only what has nothing on its left touches it: the first column, each panel
/// stacked in it and each tab of it, and neither the centre nor the right.
#[test]
fn the_left_of_the_dock_is_touched_by_the_first_column_alone() {
    let (explorer, notes, design) = (live_id!(explorer), live_id!(notes), live_id!(design));
    let (chat, inspector) = (live_id!(chat), live_id!(inspector));
    let stacked = |a, b| DockItem::Splitter {
        axis: SplitterAxis::Vertical,
        align: SplitterAlign::Weighted(0.5),
        a,
        b,
    };
    let all = HashMap::from([
        (live_id!(root), splitter(live_id!(first), live_id!(rest))),
        (live_id!(first), stacked(live_id!(over), live_id!(under))),
        (live_id!(over), tab_group(explorer)),
        (live_id!(under), tab_group(notes)),
        (live_id!(rest), splitter(live_id!(center), live_id!(last))),
        (live_id!(center), tab_group(design)),
        (live_id!(last), stacked(live_id!(up), live_id!(down))),
        (live_id!(up), tab_group(chat)),
        (live_id!(down), tab_group(inspector)),
    ]);
    for (tab, touches) in [
        (explorer, true),
        (notes, true),
        (design, false),
        (chat, false),
        (inspector, false),
        (live_id!(nowhere), false),
    ] {
        assert_eq!(touches_left(&all, tab), touches, "{tab:?}");
    }
}

/// A panel is pulled by its header and by nothing under it; a drag of something
/// else, such as a component of the palette, is not of a panel.
#[test]
fn a_panel_is_pulled_by_its_header_alone() {
    let (left, right) = (live_id!(left), live_id!(right));
    let at = |x: f64| Rect {
        pos: dvec2(x, 40.0),
        size: dvec2(300.0, 600.0),
    };
    let panels = [(left, at(0.0)), (right, at(700.0))];
    assert_eq!(header_at(&panels, dvec2(20.0, 50.0)), Some(left));
    assert_eq!(header_at(&panels, dvec2(720.0, 73.0)), Some(right));
    for outside in [(20.0, 90.0), (20.0, 30.0), (500.0, 50.0)] {
        assert_eq!(header_at(&panels, dvec2(outside.0, outside.1)), None);
    }

    let carried = |tab| {
        let (path, internal_id) = (String::from("panel"), tab);
        dragged(&[DragItem::FilePath { path, internal_id }], &[left, right])
    };
    assert_eq!(carried(Some(right)), Some(right));
    assert_eq!(carried(Some(live_id!(crawrad_paleta))), None);
    assert_eq!(carried(None), None);
}

/// A panel that is in no group comes back as a column at its side, with what was
/// there on the other, or as the shown tab of the first group.
#[test]
fn a_panel_out_of_every_group_is_put_back_at_its_side() {
    let (design, chat) = (live_id!(design), live_id!(chat));
    let (center, group) = (live_id!(center), live_id!(group));
    let back = |all: &HashMap<LiveId, DockItem>, side| {
        let tab = DockItem::Tab {
            name: "Chat".into(),
            template: live_id!(PermanentTab),
            kind: live_id!(PanelChat),
        };
        put_back(all.clone(), (group, chat, tab), side)
    };
    let alone = HashMap::from([(live_id!(root), tab_group(design))]);
    let split = HashMap::from([
        (live_id!(root), splitter(live_id!(tools), center)),
        (live_id!(tools), tab_group(live_id!(explorer))),
        (center, tab_group(design)),
    ]);
    for all in [&alone, &split] {
        let right = back(all, Side::Right(center, 300.0)).unwrap();
        assert!(!touches_left(&right, chat));
        assert_eq!(group_of(&right, chat), Some((vec![chat], 0)));
        let left = back(all, Side::Left(300.0)).unwrap();
        assert!(touches_left(&left, chat) && !touches_left(&left, design));
    }
    let two = back(&split, Side::Among(center)).unwrap();
    assert_eq!(group_of(&two, chat), Some((vec![design, chat], 1)));
    let among = back(&alone, Side::Among(center)).unwrap();
    assert_eq!(group_of(&among, chat), Some((vec![design, chat], 1)));
    assert!(back(&HashMap::new(), Side::Left(300.0)).is_none());
}

/// A panel docked beside the one of a column makes the column wider, instead of
/// squeezing what was there, and gives the room back when it leaves.
#[test]
fn a_column_grows_for_a_panel_and_shrinks_when_it_leaves() {
    let [explorer, design, chat, inspector] = [
        live_id!(explorer),
        live_id!(design),
        live_id!(chat),
        live_id!(inspector),
    ];
    let columns = [
        (live_id!(left), explorer, tab_group(explorer)),
        (live_id!(center), design, tab_group(design)),
        (live_id!(right), chat, tab_group(chat)),
    ];
    let before = three_columns(columns, (300.0, 460.0));
    let chat_side = |all: &HashMap<LiveId, DockItem>| match all.get(&live_id!(dock_rest)) {
        Some(DockItem::Splitter {
            align: SplitterAlign::FromB(w),
            ..
        }) => *w,
        _ => panic!("the chat's column has a width of its own"),
    };

    // As the dock does it: the chat's column is split in two halves
    let mut docked = before.clone();
    docked.insert(
        live_id!(rest_of_it),
        splitter(live_id!(right), live_id!(new_group)),
    );
    docked.insert(live_id!(new_group), tab_group(inspector));
    if let Some(DockItem::Splitter { b, .. }) = docked.get_mut(&live_id!(dock_rest)) {
        *b = live_id!(rest_of_it);
    }
    let docked = settled(&before, docked, inspector, 380.0).unwrap();
    assert_eq!(chat_side(&docked), 840.0);
    match docked.get(&live_id!(rest_of_it)) {
        Some(DockItem::Splitter { align, .. }) => {
            assert!(matches!(align, SplitterAlign::FromB(w) if *w == 380.0));
        }
        _ => panic!("the two of them are side by side"),
    }

    let gone = settled(
        &docked,
        docked_without(&docked, live_id!(right)),
        inspector,
        380.0,
    )
    .unwrap();
    assert_eq!(chat_side(&gone), 460.0);
    // A panel that leaves a column of its own changes no other
    assert!(settled(&before, before.clone(), live_id!(nowhere), 380.0).is_none());

    // Beside the editor, which has what is left, no other column changes
    let mut middle = before.clone();
    middle.insert(
        live_id!(rest_of_it),
        splitter(live_id!(center), live_id!(new_group)),
    );
    middle.insert(live_id!(new_group), tab_group(inspector));
    if let Some(DockItem::Splitter { a, .. }) = middle.get_mut(&live_id!(dock_rest)) {
        *a = live_id!(rest_of_it);
    }
    assert_eq!(
        chat_side(&settled(&before, middle, inspector, 380.0).unwrap()),
        460.0
    );
}

/// The arrangement with only `left_over` in the column it shared.
fn docked_without(all: &HashMap<LiveId, DockItem>, left_over: LiveId) -> HashMap<LiveId, DockItem> {
    let mut all = all.clone();
    all.remove(&live_id!(rest_of_it));
    all.remove(&live_id!(new_group));
    if let Some(DockItem::Splitter { b, .. }) = all.get_mut(&live_id!(dock_rest)) {
        *b = left_over;
    }
    all
}

/// The body of the window takes a press on a header that no button took, and it
/// is behind the panel; a button of the header is not.
#[test]
fn only_what_is_behind_a_panel_leaves_it_to_be_pulled() {
    let rect = |x, y, w, h| Rect {
        pos: dvec2(x, y),
        size: dvec2(w, h),
    };
    let panels = [(live_id!(tab_inspector), rect(51.0, 37.0, 297.0, 727.0))];
    let at = dvec2(150.0, 50.0);
    assert!(behind(rect(0.0, 0.0, 1476.0, 793.0), &panels, at));
    assert!(!behind(rect(140.0, 40.0, 24.0, 24.0), &panels, at));
    assert!(!behind(
        rect(0.0, 0.0, 1476.0, 793.0),
        &panels,
        dvec2(900.0, 50.0)
    ));
}
