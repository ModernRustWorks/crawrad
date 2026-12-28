//! **Tab walks the form's controls in `TabOrder`** in the Makepad target
//! the call that hands every key to
//! `crawrad_runtime_makepad::tab_order::tab_key` before the widgets see it,
//! with the stops sorted here, once, at generation.
//!
//! A stop is a control with a place in the Tab sequence
//! (`targets::tab_places`) whose own widget can hold the keyboard. A
//! container is left out: its place only orders the controls inside it, and
//! focusing its view would leave the keyboard on no control.

use super::components;
use crate::targets::tab_places;
use crate::{Erro, identificador};
use crawrad_ir::{Document, Node};
use crawrad_note::note;
use crawrad_registry::Children;

/// The form's Tab stops, in Tab order: the controls whose own widget can
/// hold the keyboard. One truth, read by the Tab call and by the call that
/// takes the keyboard back off a disabled control.
#[note("targets-makepad-tab-order-stops")]
fn stops<'a>(
    reg: &crawrad_registry::Registry,
    doc: &Document,
    emitted: &[&'a Node],
) -> Vec<(Vec<i64>, usize, &'a Node)> {
    let mut stops: Vec<(Vec<i64>, usize, &Node)> = Vec::new();
    for (i, n) in emitted.iter().enumerate() {
        let Some(desc) = reg.get(&n.class) else {
            continue;
        };
        if !desc.visual {
            continue;
        }
        // a container is no stop unless it says which of its widgets
        // takes the keyboard (a page control's open tab)
        let holds_focus = || {
            identificador(n.name())
                .ok()
                .and_then(|f| components::for_class(&n.class)?.focus_path(doc, n, &f))
                .is_some()
        };
        if desc.children == Children::Area && !holds_focus() {
            continue;
        }
        if let Some(place) = tab_places::place(reg, doc, n) {
            stops.push((place, i, n));
        }
    }
    // ties keep the document order, as classic RAD does
    stops.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    stops
}

/// **A disabled control does not keep the keyboard.** Emitted right after
/// `self.ui.handle_event`, reading the `crawrad_tab` array the Tab call
/// already declared above it: makepad's own `TextInput` takes the focus on a
/// click without consulting `disabled`, so the form takes it back.
#[note("targets-makepad-tab-order-release-disabled-call")]
pub fn release_disabled_call(
    reg: &crawrad_registry::Registry,
    doc: &Document,
    emitted: &[&Node],
) -> String {
    if stops(reg, doc, emitted).is_empty() {
        // no `crawrad_tab` was declared, so there is nothing to read
        return String::new();
    }
    "        // A disabled control refuses the keyboard: makepad's widgets
\n             // still take the focus on a click, so the form takes it back.
\n             crawrad_runtime_makepad::tab_order::release_disabled(cx, &crawrad_tab);
"
    .to_string()
}

/// **The form's `active_control` is who has the keyboard**: written, it moves
/// the keyboard; read, it says where it is. The call that follows
/// [`release_disabled_call`], and the field of the App it needs.
pub fn active_control_call(
    reg: &crawrad_registry::Registry,
    doc: &Document,
    emitted: &[&Node],
) -> Result<(String, &'static str), Erro> {
    let stops = stops(reg, doc, emitted);
    if stops.is_empty() {
        return Ok((String::new(), ""));
    }
    let mut names = Vec::new();
    for (_, _, n) in &stops {
        names.push(crate::literal(&identificador(n.name())?));
    }
    let call = format!(
        "        crawrad_runtime_makepad::tab_order::active_control(\n\
         \x20           cx,\n\
         \x20           &crawrad_tab,\n\
         \x20           &[{}],\n\
         \x20           &mut self.crawrad_active,\n\
         \x20           &mut self.form.base_mut().active_control,\n\
         \x20       );\n",
        names.join(", ")
    );
    let field = "    /// Who had the keyboard when the form was last told of it.\n\
                 \x20   #[rust]\n\
                 \x20   pub crawrad_active: Option<String>,\n";
    Ok((call, field))
}

/// `call`, of [`active_control_call`], in a form that hears who has the focus:
/// when the form leaves the keyboard with nobody, the one that had it is told.
pub fn and_leave(call: &str) -> String {
    let Some(call) = call.trim().strip_suffix(';') else {
        return String::new();
    };
    format!("        if {call} {{\n            self.crawrad_focus.leave();\n        }}\n")
}

#[note("targets-makepad-tab-order-tab-key-call")]
pub fn tab_key_call(
    reg: &crawrad_registry::Registry,
    doc: &Document,
    emitted: &[&Node],
    hosts_pages: bool,
) -> Result<String, Erro> {
    let stops = stops(reg, doc, emitted);
    if stops.is_empty() {
        return Ok(String::new());
    }
    let mut list = String::new();
    for (place, _, n) in &stops {
        let f = identificador(n.name())?;
        let has = |key: &str| {
            reg.get(&n.class)
                .is_some_and(|d| d.props.iter().any(|p| p.key == key))
        };
        let mut on = Vec::new();
        for key in ["visible", "enabled"] {
            if has(key) {
                on.push(format!("self.form.{f}.{key}"));
            }
        }
        let on = if on.is_empty() {
            "true".to_string()
        } else {
            on.join(" && ")
        };
        // a Memo with WantTabs types the Tab instead of leaving
        let keeps = if n.class == "Memo" {
            format!("self.form.{f}.want_tabs")
        } else {
            "false".to_string()
        };
        let component = components::for_class(reg.effective_class(&n.class));
        let selects = component.is_some_and(|c| c.selects_its_text());
        let widget_expr = component
            .and_then(|c| c.focus_path(doc, n, &f))
            .unwrap_or_else(|| {
                format!(
                    "self.ui.widget(id!({}))",
                    components::text_path_com(reg, n, &f)
                )
            });
        list.push_str(&format!(
            "            // TabOrder {}\n\
             \x20           ({on}, {keeps}, {selects}, {widget_expr}),\n",
            tab_places::literal(place)
        ));
    }
    // a form shown in a Panel walks its own controls while one of them is in use
    let on_page = if hosts_pages {
        "!crawrad_runtime_makepad::pages::has_keyboard(cx) && "
    } else {
        ""
    };
    Ok(format!(
        "        // Tab walks the controls in TabOrder; the control that\n\
         \x20       // takes the focus does not take the key as well.\n\
         \x20       let crawrad_tab = [\n{list}\x20       ];\n\
         \x20       if {on_page}crawrad_runtime_makepad::tab_order::tab_key(cx, &crawrad_tab, event) {{\n\
         \x20           return;\n\
         \x20       }}\n"
    ))
}

#[cfg(test)]
#[path = "../../test/makepad_tab_order/test.rs"]
mod tests;
