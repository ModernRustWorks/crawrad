//! **The menus of a form** — the MainMenu's bar and every
//! drop-down list, generated from the `MenuItem` tree.
//!
//! The bar is a row of flat buttons along the top of the form — the strip the
//! designer draws —, and each list is a hidden view of flat buttons over
//! every control: a bar entry with items opens its list under it, an item
//! with items opens its own beside it, and a control's secondary click opens
//! the `PopupMenu` it names at the pointer
//! (`crawrad_runtime_makepad::menu`). A press outside the bar and the open lists
//! closes them, and so does a click on an item that has no items.
//!
//! Each item is a `ButtonFlat` named after the item, so its click is the
//! `Bind` table's `button` / `clicked`, the same as a `Button` — and a linked
//! `Action` runs through the same link.

use super::action_link::linked_action;
use super::components::codegen::AppState;
use crate::{Erro, identificador, literal};
use crawrad_ir::{Document, Node};
use crawrad_note::note;

#[note("targets-makepad-menus-bar-height")]
pub const BAR_HEIGHT: f32 = 22.0;

#[note("targets-makepad-menus-list")]
pub struct List<'a> {
    /// The widget of the list: `<owner>_list`.
    pub id: String,
    pub owner: &'a Node,
    pub items: Vec<&'a Node>,
    /// The lists this one opened from, outermost first.
    pub ancestors: Vec<String>,
    /// Its width and its height with every item in it: wide enough for both columns, the
    /// longest caption and the longest shortcut.
    pub size: (f32, f32),
}

#[note("targets-makepad-menus-items-of")]
pub fn items_of<'a>(doc: &'a Document, owner: &Node) -> Vec<&'a Node> {
    owner
        .children
        .iter()
        .filter_map(|c| doc.node(c))
        .filter(|c| c.class == "MenuItem")
        .collect()
}

#[note("targets-makepad-menus-list-id")]
pub fn list_id(owner: &Node) -> Result<String, Erro> {
    Ok(format!("{}_list", identificador(owner.name())?))
}

impl List<'_> {
    /// The line that opens it at the point the code `at` gives.
    fn open_at(&self, at: &str) -> String {
        let (width, height) = self.size;
        format!(
            "crawrad_runtime_makepad::menu::open(cx, &self.ui.widget(id!({})), &crawrad_runtime_makepad::menu::body_of(&self.ui), {at}, ({width:.1}, {height:.1}));",
            self.id
        )
    }
}

fn collect<'a>(
    doc: &'a Document,
    owner: &'a Node,
    ancestors: Vec<String>,
    out: &mut Vec<List<'a>>,
) -> Result<(), Erro> {
    let items = items_of(doc, owner);
    if items.is_empty() {
        return Ok(());
    }
    let id = list_id(owner)?;
    let mut inner = ancestors.clone();
    inner.push(id.clone());
    for item in &items {
        collect(doc, item, inner.clone(), out)?;
    }
    let longest = |text: fn(&Document, &Node) -> String| {
        let sizes = items.iter().map(|i| text(doc, i).chars().count());
        sizes.max().unwrap_or(0) as f32
    };
    let width = (longest(shown_caption) + longest(shortcut_text)) * 7.5 + 72.0;
    let row = |i: &&Node| if is_separator(i) { 7.0 } else { 24.0 };
    let height = items.iter().map(row).sum::<f32>() + 6.0;
    out.push(List {
        size: (width.max(140.0), height),
        id,
        owner,
        items,
        ancestors,
    });
    Ok(())
}

#[note("targets-makepad-menus-lists")]
pub fn lists<'a>(doc: &'a Document, emitted: &[&'a Node]) -> Result<Vec<List<'a>>, Erro> {
    let mut out = Vec::new();
    for n in emitted {
        match n.class.as_str() {
            "MainMenu" => {
                for top in items_of(doc, n) {
                    collect(doc, top, Vec::new(), &mut out)?;
                }
            }
            "PopupMenu" => collect(doc, n, Vec::new(), &mut out)?,
            _ => {}
        }
    }
    Ok(out)
}

#[note("targets-makepad-menus-close-lists")]
pub fn close_lists(lists: &[List], keep: &[String], pad: usize) -> String {
    let p = " ".repeat(pad);
    lists
        .iter()
        .filter(|l| !keep.contains(&l.id))
        .map(|l| {
            format!(
                "{p}crawrad_runtime_makepad::menu::close(cx, &self.ui.widget(id!({})));\n",
                l.id
            )
        })
        .collect()
}

#[note("targets-makepad-menus-caption")]
fn caption(item: &Node) -> String {
    super::layout::text(item)
}

/// The caption an item shows: its action's, or its own.
fn shown_caption(doc: &Document, item: &Node) -> String {
    linked_action(doc, item)
        .map(caption)
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| caption(item))
}

#[note("targets-makepad-menus-is-separator")]
pub fn is_separator(item: &Node) -> bool {
    caption(item) == "-"
}

fn escaped(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

#[note("targets-makepad-menus-dsl")]
pub fn dsl(doc: &Document, emitted: &[&Node]) -> Result<String, Erro> {
    let mut out = String::new();
    for m in emitted.iter().filter(|n| n.class == "MainMenu") {
        let tops = items_of(doc, m);
        if tops.is_empty() {
            continue;
        }
        out.push_str(&format!(
            "                {}_bar = <View> {{\n\
             \x20                   margin: {{ left: 0.0, top: 0.0 }}\n\
             \x20                   width: Fill, height: {BAR_HEIGHT:.1},\n\
             \x20                   flow: Right,\n\
             \x20                   show_bg: true,\n\
             \x20                   draw_bg: {{ color: (CRAWRAD_COLOR_MENU_BAR_BG) }}\n",
            identificador(m.name())?
        ));
        for t in tops {
            out.push_str(&format!(
                "                    {} = <ButtonFlatter> {{\n\
                 \x20                       width: Fit, height: Fill,\n\
                 \x20                       padding: {{ left: 8.0, right: 8.0 }},\n\
                 \x20                       draw_text: {{ text_style: {{ font_size: 9.0 }} }}\n\
                 \x20                       draw_bg: {{ color_hover: (CRAWRAD_COLOR_MENU_HOVER), color_down: (CRAWRAD_COLOR_MENU_DOWN), color_focus: #0000, color_disabled: #0000 }}\n\
                 \x20                       text: \"{}\"\n\
                 \x20                   }}\n",
                identificador(t.name())?,
                escaped(&shown_caption(doc, t))
            ));
        }
        out.push_str("                }\n");
    }
    for l in lists(doc, emitted)? {
        let (width, _) = l.size;
        out.push_str(&format!(
            "                {} = <RoundedView> {{\n\
             \x20                   visible: false,\n\
             \x20                   width: {width:.1}, height: Fit,\n\
             \x20                   flow: Down,\n\
             \x20                   padding: 3.0,\n\
             \x20                   show_bg: true,\n\
             \x20                   draw_bg: {{ color: (CRAWRAD_COLOR_MENU_BG), border_size: 1.0, border_color: (CRAWRAD_COLOR_MENU_BORDER), border_radius: 3.0 }}\n",
            l.id
        ));
        for i in &l.items {
            let f = identificador(i.name())?;
            if is_separator(i) {
                out.push_str(&format!(
                    "                    {f} = <View> {{\n\
                     \x20                       width: Fill, height: 1.0,\n\
                     \x20                       margin: {{ top: 3.0, bottom: 3.0 }}\n\
                     \x20                       show_bg: true,\n\
                     \x20                       draw_bg: {{ color: (CRAWRAD_COLOR_MENU_SEP) }}\n\
                     \x20                   }}\n"
                ));
            } else {
                out.push_str(&format!(
                    "                    {f}_row = <View> {{\n\
                     \x20                       width: Fill, height: 24.0,\n\
                     \x20                       flow: Overlay,\n\
                     \x20                       {f} = <ButtonFlatter> {{\n\
                     \x20                           width: Fill, height: Fill,\n\
                     \x20                           align: {{ x: 0.0, y: 0.5 }},\n\
                     \x20                           padding: {{ left: 6.0, right: 10.0 }},\n\
                     \x20                           draw_text: {{ text_style: {{ font_size: 9.0 }} }}\n\
                     \x20                           draw_bg: {{ color_hover: (CRAWRAD_COLOR_MENU_HOVER), color_down: (CRAWRAD_COLOR_MENU_DOWN), color_focus: #0000, color_disabled: #0000 }}\n\
                     \x20                           text: \"{}\"\n\
                     \x20                       }}\n\
                     \x20                       <View> {{\n\
                     \x20                           width: Fill, height: Fill,\n\
                     \x20                           align: {{ x: 1.0, y: 0.5 }},\n\
                     \x20                           padding: {{ right: 12.0 }},\n\
                     \x20                           {f}_key = <Label> {{\n\
                     \x20                               draw_text: {{ color: #9aa0ab, text_style: {{ font_size: 9.0 }} }}\n\
                     \x20                               text: \"{}\"\n\
                     \x20                           }}\n\
                     \x20                       }}\n\
                     \x20                   }}\n",
                    escaped(&shown_caption(doc, i)),
                    escaped(&shortcut_text(doc, i))
                ));
            }
        }
        out.push_str("                }\n");
    }
    Ok(out)
}

#[note("targets-makepad-menus-shortcut-text")]
fn shortcut_text(doc: &Document, item: &Node) -> String {
    let own = |n: &Node| match n.props.get("shortcut") {
        Some(crawrad_ir::Value::Shortcut(s)) => s.to_string(),
        _ => String::new(),
    };
    let action = linked_action(doc, item).map(own);
    Some(own(item))
        .filter(|keys| !keys.is_empty())
        .or(action)
        .unwrap_or_default()
}

#[note("targets-makepad-menus-none-open")]
pub fn none_open(doc: &Document, emitted: &[&Node]) -> Result<Option<String>, Erro> {
    let lists = lists(doc, emitted)?;
    if lists.is_empty() {
        return Ok(None);
    }
    let ids: Vec<String> = lists.iter().map(|l| format!("id!({})", l.id)).collect();
    Ok(Some(format!(
        "![{}].into_iter().any(|w| self.ui.widget(w).visible())",
        ids.join(", ")
    )))
}

#[note("targets-makepad-menus-app-state")]
pub fn app_state(doc: &Document, emitted: &[&Node]) -> Result<Option<AppState>, Erro> {
    let lists = lists(doc, emitted)?;
    if lists.is_empty() {
        return Ok(None);
    }
    let mut zones: Vec<String> = lists.iter().map(|l| format!("id!({})", l.id)).collect();
    for m in emitted.iter().filter(|n| n.class == "MainMenu") {
        if !items_of(doc, m).is_empty() {
            zones.push(format!("id!({}_bar)", identificador(m.name())?));
        }
    }
    Ok(Some(AppState {
        uses: String::new(),
        field: String::new(),
        handle: format!(
            "        // ---- THE MENUS: a press outside them closes them --\n\
             \x20       if let Event::MouseDown(e) = event {{\n\
             \x20           let inside = [{}]\n\
             \x20               .into_iter()\n\
             \x20               .any(|w| crawrad_runtime_makepad::menu::covers(cx, &self.ui.widget(w), e.abs));\n\
             \x20           if !inside {{\n\
             {}\
             \x20           }}\n\
             \x20       }}\n",
            zones.join(", "),
            close_lists(&lists, &[], 16)
        ),
    }))
}

#[note("targets-makepad-menus-item-click")]
pub fn item_click(doc: &Document, emitted: &[&Node], item: &Node) -> Result<Option<String>, Erro> {
    let lists = lists(doc, emitted)?;
    if lists.is_empty() {
        return Ok(None);
    }
    let f = identificador(item.name())?;
    let on_bar = doc
        .parent_of(&item.id)
        .and_then(|p| doc.node(p))
        .is_some_and(|p| p.class == "MainMenu");
    let Some(own) = lists.iter().find(|l| l.owner.id == item.id) else {
        return Ok(Some(close_lists(&lists, &[], 12)));
    };
    let body = if on_bar {
        format!(
            "            let open = self.ui.widget(id!({id})).visible();\n\
             {close}\
             \x20           if !open {{\n\
             \x20               let at = crawrad_runtime_makepad::menu::below(cx, &self.ui.widget(id!({f})));\n\
             \x20               {open}\n\
             \x20           }}\n",
            id = own.id,
            open = own.open_at("at"),
            close = close_lists(&lists, &[], 12)
        )
    } else {
        format!(
            "{close}\
             \x20           let at = crawrad_runtime_makepad::menu::beside(cx, &self.ui.widget(id!({f})));\n\
             \x20           {open}\n",
            open = own.open_at("at"),
            close = close_lists(&lists, &own.ancestors, 12)
        )
    };
    Ok(Some(body))
}

#[note("targets-makepad-menus-popup-open")]
pub fn popup_open(doc: &Document, emitted: &[&Node], field: &str) -> Result<Option<String>, Erro> {
    let lists = lists(doc, emitted)?;
    let mut arms = Vec::new();
    for l in lists.iter().filter(|l| l.owner.class == "PopupMenu") {
        let on_popup = match super::layout::handler(l.owner, "on_popup") {
            Some(h) => format!(
                "                            self.form.{}();\n",
                identificador(&h)?
            ),
            None => String::new(),
        };
        // The form file says the id; the user's code, the name
        let mut names = vec![literal(&l.owner.id)];
        names.push(literal(&identificador(l.owner.name())?));
        names.dedup();
        arms.push((
            names.join(" | "),
            format!(
                "{on_popup}\
                 \x20                           {}\n",
                l.open_at("hit.at")
            ),
        ));
    }
    if arms.is_empty() {
        return Ok(None);
    }
    let open = if let [(name, body)] = arms.as_slice() {
        format!(
            "                        if matches!(self.form.{field}.popup_menu.as_str(), {name}) {{\n\
             {body}\
             \x20                       }}\n"
        )
    } else {
        let mut m =
            format!("                        match self.form.{field}.popup_menu.as_str() {{\n");
        for (name, body) in &arms {
            m.push_str(&format!(
                "                        {name} => {{\n\
                 {body}\
                 \x20                       }}\n"
            ));
        }
        m.push_str("                        _ => {}\n                        }\n");
        m
    };
    Ok(Some(format!(
        // the button is Makepad's: the form may name a `MouseButton` of its own
        "if hit.button.is_some_and(|b| b.is_secondary()) {{\n\
         {}\
         {open}\
         \x20                   }}",
        close_lists(&lists, &[], 24)
    )))
}

/// The lines that open the menu `popup` where its `popup(x, y)` asked, after its
/// `OnPopup`.
pub fn popup_asked(doc: &Document, popup: &Node) -> Result<String, Erro> {
    let emitted: Vec<&Node> = doc.nodes.values().collect();
    let lists = lists(doc, &emitted)?;
    let name = identificador(popup.name())?;
    // a form that never asks is not warned about it
    let used = "        let _ = PopupMenu::popup;\n";
    let Some(own) = lists.iter().find(|l| l.owner.id == popup.id) else {
        return Ok(format!("        let _ = &self.form.{name}.asked;\n{used}"));
    };
    let on_popup = match super::layout::handler(popup, "on_popup") {
        Some(h) => format!("            self.form.{}();\n", identificador(&h)?),
        None => String::new(),
    };
    Ok(format!(
        "{used}\
         \x20       if let Some((x, y)) = self.form.{name}.asked.take() {{\n\
         {on_popup}\
         {}\
         \x20           let at = crawrad_runtime_makepad::menu::body_of(&self.ui).area().rect(cx).pos + dvec2(x as f64, y as f64);\n\
         \x20           {}\n\
         \x20       }}\n",
        close_lists(&lists, &[], 12),
        own.open_at("at")
    ))
}

#[cfg(test)]
#[path = "../../test/makepad_menu_keys/test.rs"]
mod tests;
