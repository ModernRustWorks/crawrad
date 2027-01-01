//! **Driving a widget as the user would**: an MCP tool presses a
//! button, flips a check box or types into a field by emitting the very action
//! the widget sends on a real click or keystroke. The shell's handlers find it
//! in `actions` by the widget's uid, so they cannot tell the two apart.
//! Beside them, the reads and fills the shell's dialogs repeat by name.

use crate::check_list::CrawradCheckListBoxWidgetRefExt;
use crate::chips::CrawradChipsWidgetRefExt;
use crate::list::CrawradListBoxWidgetRefExt;
use crawrad_note::note;
use makepad_widgets::{
    Actions, ButtonAction, CheckBoxAction, CheckBoxWidgetRefExt, Cx, DropDownAction,
    DropDownWidgetRefExt, HeapLiveIdPath, KeyModifiers, LiveId, LiveValue, PortalListWidgetRefExt,
    Rect, TextInputAction, ViewWidgetRefExt, WidgetActionCxExt, WidgetRef, WidgetUid, id,
};
use std::cell::RefCell;
use std::collections::HashMap;

/// Why a drive did not happen: the code of the refusal the MCP answers.
pub type Refused = &'static str;

thread_local! {
    /// The items each drop-down was last filled with, by widget uid. Makepad
    /// 1.0 keeps `labels` private, and its `selected_label` indexes them with
    /// no check — an empty drop-down panics there — so the reads and the pick
    /// below go by this copy, written by [`fill_drop`].
    static DROP_ITEMS: RefCell<HashMap<WidgetUid, Vec<String>>> = RefCell::default();
}

#[note("drive-shown")]
pub fn shown(cx: &Cx, widget: &WidgetRef) -> Result<(), Refused> {
    let rect = widget.area().rect(cx);
    let drawn = widget.visible() && rect.size.x > 0.0 && rect.size.y > 0.0;
    drawn.then_some(()).ok_or("hidden-control")
}

#[note("drive-press")]
pub fn press(cx: &mut Cx, root: &WidgetRef, path: &[LiveId]) -> Result<(), Refused> {
    let button = root.widget(path);
    shown(cx, &button)?;
    if button.disabled(cx) {
        return Err("disabled-control");
    }
    let click = ButtonAction::Clicked(KeyModifiers::default());
    cx.widget_action(button.widget_uid(), &HeapLiveIdPath::default(), click);
    Ok(())
}

#[note("drive-set-checked")]
pub fn set_checked(
    cx: &mut Cx,
    root: &WidgetRef,
    path: &[LiveId],
    value: bool,
) -> Result<(), Refused> {
    shown(cx, &root.widget(path))?;
    let check = root.check_box(path);
    check.set_active(cx, value);
    let change = CheckBoxAction::Change(value);
    cx.widget_action(check.widget_uid(), &HeapLiveIdPath::default(), change);
    Ok(())
}

#[note("drive-toggle")]
pub fn toggle(cx: &mut Cx, root: &WidgetRef, path: &[LiveId]) -> Result<(), Refused> {
    let next = !root.check_box(path).active(cx);
    set_checked(cx, root, path, next)
}

#[note("drive-type-text")]
pub fn type_text(
    cx: &mut Cx,
    root: &WidgetRef,
    path: &[LiveId],
    value: &str,
) -> Result<(), Refused> {
    let field = root.widget(path);
    shown(cx, &field)?;
    field.set_text(cx, value);
    let changed = TextInputAction::Changed(value.to_string());
    cx.widget_action(field.widget_uid(), &HeapLiveIdPath::default(), changed);
    Ok(())
}

/// The path of a control named to an agent: `env_row_3.btn` is the `btn` of
/// `env_row_3`, so the rows of a list can share the names inside them.
pub fn path_of(name: &str) -> Vec<LiveId> {
    name.split('.').map(LiveId::from_str).collect()
}

/// A control named to an agent, found: the widget to look in, and the path from it.
pub struct Reached {
    pub root: WidgetRef,
    pub path: Vec<LiveId>,
    /// The list and the row it is in: a list only hears what comes from one of its rows.
    row: Option<(WidgetUid, WidgetUid)>,
}

/// Finds the control `name` under `root`: `rec_list.0.marca` is the `marca` of the first
/// row of `rec_list`. A row that is not on the screen reaches nothing.
pub fn reach(root: &WidgetRef, name: &str) -> Reached {
    let of_a_row = || {
        let (list, rest) = name.split_once('.')?;
        let (at, part) = rest.split_once('.')?;
        Some((list, at.parse().ok()?, part))
    };
    let Some((list, at, part)) = of_a_row() else {
        return Reached {
            root: root.clone(),
            path: path_of(name),
            row: None,
        };
    };
    let list = root.portal_list(&[LiveId::from_str(list)]);
    let row = list.get_item(at).map(|(_, row)| row).unwrap_or_default();
    Reached {
        path: path_of(part),
        row: Some((list.widget_uid(), row.widget_uid())),
        root: row,
    }
}

impl Reached {
    /// Does `act` to it, and what it answers comes from its row when it is in one.
    pub fn act<R>(&self, cx: &mut Cx, act: impl FnOnce(&mut Cx, &WidgetRef, &[LiveId]) -> R) -> R {
        match self.row {
            Some((list, row)) => {
                cx.group_widget_actions(list, row, |cx| act(cx, &self.root, &self.path))
            }
            None => act(cx, &self.root, &self.path),
        }
    }
}

/// The rows of the list `name` that are on the screen: the place of each, and its rect.
pub fn rows_on_screen(cx: &Cx, root: &WidgetRef, name: &str) -> Vec<(usize, Rect)> {
    let list = root.portal_list(&[LiveId::from_str(name)]);
    let first = list.first_id();
    let on_screen = |at| {
        let rect = list.get_item(at)?.1.area().rect(cx);
        (rect.size.y > 0.0).then_some((at, rect))
    };
    (first..=first + list.visible_items())
        .filter_map(on_screen)
        .collect()
}

#[note("drive-click-card")]
pub fn click_card(cx: &mut Cx, root: &WidgetRef, path: &[LiveId]) -> Result<(), Refused> {
    let card = root.widget(path);
    shown(cx, &card)?;
    let click = crate::card::CrawradFormCardAction::Clicked;
    cx.widget_action(card.widget_uid(), &HeapLiveIdPath::default(), click);
    Ok(())
}

#[note("drive-pick")]
pub fn pick(cx: &mut Cx, root: &WidgetRef, path: &[LiveId], label: &str) -> Result<(), Refused> {
    let widget = root.widget(path);
    shown(cx, &widget)?;
    let items = drop_items(&widget);
    let index = items
        .iter()
        .position(|l| l == label)
        .ok_or("unknown-item")?;
    let drop = root.drop_down(path);
    drop.set_selected_item(cx, index);
    let select = DropDownAction::Select(index, LiveValue::None);
    cx.widget_action(drop.widget_uid(), &HeapLiveIdPath::default(), select);
    Ok(())
}

#[note("drive-drop-items")]
pub fn drop_items(widget: &WidgetRef) -> Vec<String> {
    let uid = widget.widget_uid();
    DROP_ITEMS.with(|items| items.borrow().get(&uid).cloned().unwrap_or_default())
}

#[note("drive-drop-text")]
pub fn drop_text(widget: &WidgetRef) -> Option<String> {
    let at = widget.as_drop_down().selected_item();
    drop_items(widget).get(at).cloned()
}

#[note("drive-list-rows")]
pub fn list_rows(cx: &Cx, root: &WidgetRef, name: &str) -> Vec<(String, Rect)> {
    let list = root.widget(&[LiveId::from_str(name)]);
    list.as_crawrad_list_box().drawn_rows(cx)
}

/// The rows that the palette's own lists draw in the IDE's `dialog`, each by its text: the
/// categories and the frameworks of New Project, and in Build the targets and the chips,
/// with the `×` of a chip as `× <name>`.
pub fn palette_rows(cx: &Cx, root: &WidgetRef, dialog: &str) -> Vec<(String, Rect)> {
    match dialog {
        "new_project" => {
            let mut rows = list_rows(cx, root, "np_cat_list");
            if root.view(id!(np_fw_section)).visible() {
                rows.extend(list_rows(cx, root, "np_fw_list"));
            }
            rows
        }
        "build" => {
            let targets = root.widget(id!(bld_targets)).as_crawrad_check_list_box();
            let mut rows = targets.drawn_rows(cx);
            let chips = root.widget(id!(bld_chips)).as_crawrad_chips();
            for (name, chip, close) in chips.drawn_chips(cx) {
                rows.push((name.clone(), chip));
                rows.extend(close.map(|close| (format!("× {name}"), close)));
            }
            rows
        }
        _ => Vec::new(),
    }
}

#[note("drive-checked-in")]
pub fn checked_in(dlg: &WidgetRef, actions: &Actions, names: &[&str]) -> Option<bool> {
    names
        .iter()
        .find_map(|n| dlg.check_box(&[LiveId::from_str(n)]).changed(actions))
}

#[note("drive-picked-in")]
pub fn picked_in(dlg: &WidgetRef, actions: &Actions, names: &[&str]) -> Option<usize> {
    names
        .iter()
        .find_map(|n| dlg.drop_down(&[LiveId::from_str(n)]).selected(actions))
}

#[note("drive-fill-drop")]
pub fn fill_drop(
    cx: &mut Cx,
    dlg: &WidgetRef,
    drop: &[LiveId],
    labels: Vec<String>,
    at: Option<usize>,
) {
    let drop = dlg.drop_down(drop);
    let uid = drop.widget_uid();
    DROP_ITEMS.with(|items| items.borrow_mut().insert(uid, labels.clone()));
    drop.set_labels(cx, labels);
    if let Some(at) = at {
        drop.set_selected_item(cx, at);
    }
}
