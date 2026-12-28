//! General guard for issue #128: **every bindable model property reaches the
//! markup** across every class in `Registry::builtin()` and every target
//! (`slint`, `egui`, `makepad`).
//!
//! # Why this guard exists
//!
//! Three issues in two days shared one root shape:
//! - #40: `enabled` was declared on the model yet dropped before reaching
//!   several interactive controls;
//! - #47: `readonly` was declared on the model yet never reached Slint text
//!   widgets or any target's `Grid`;
//! - #128: `Drawer.opened` was declared on the model and assigned by the
//!   generated close callback (`f.form.drawer1.opened = false;`), yet baked
//!   into Slint markup as a design-time literal (`visible: true && false`) and
//!   never pushed in `sync_ui`.
//!
//! # What makes a model property runtime-bindable (the rule)
//!
//! A model property `(class, prop)` is runtime-bindable under two complementary,
//! mechanical rules — neither of which depends on anyone remembering this issue
//! when adding the next component or property:
//!
//! 1. **Catalogue declaration (`PropDesc::runtime_state`):** live runtime UI
//!    state is declared once in `crawrad-registry` (`visible`, `enabled`,
//!    `readonly`, `opened`, `collapsed`, `checked`, `item_index`, `page_index`,
//!    `active_page`, `position`, `value`, `selected`, `date_time`, `text` on
//!    editable inputs, `checked_items`). Slint's central boolean state seam
//!    (`targets/slint/components/mod.rs`) derives its root-bound boolean
//!    properties directly from this catalogue flag rather than a hand-kept list.
//! 2. **Generated-code mutation proof (zero-memory rule):** any component state
//!    field that a target's own generated action/event code assigns to or
//!    mutates (`f.form.<field>.<prop> = ...` / `.push`/`.remove` in Slint;
//!    `self.form.<field>.<prop> = ...` in Makepad; `self.<field>.<prop> = ...`
//!    in egui) is live runtime state by construction and MUST reach the runtime
//!    UI/markup (and re-sync on retained targets).
//!
//! # Rules carried from prior fixes
//!
//! - **#74's rule:** `readonly` refuses edits WITHOUT changing appearance;
//!   `enabled` is what greys out and blocks selection. Neither `readonly` nor
//!   visibility/open state (`opened`, `collapsed`) may be implemented through
//!   `enabled` or dimming.
//! - **#40's trap:** measure the **generated designer output** (where central
//!   injection actually puts properties), never per-component source greps.

use crate::targets::slint::{GeradorSlint, components as slint_components};
use crate::{Gerador, GeradorMakepad, GeradorRxp};
use crawrad_ir::{Document, Node, Rect, Value};
use crawrad_registry::{ComponentDesc, PropKind, Registry};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Debug, Clone)]
struct PlacedControl {
    class: String,
    field: String,
    runtime_props: Vec<(String, PropKind)>,
}

/// Maps a catalogue property key to the candidate Rust state struct field names
/// used across targets (for example `item_index` is stored as `selected` on
/// `ComboBox`/`ListBox`/`TreeView` in Slint/Makepad/egui, and `date_time` is
/// rendered via `date_time` or `shown`).
fn candidate_struct_fields<'a>(class: &str, prop_key: &'a str) -> Vec<&'a str> {
    match (class, prop_key) {
        ("ComboBox" | "ListBox" | "RadioGroup" | "TreeView", "item_index") => {
            vec!["item_index", "selected"]
        }
        ("DateTimePicker", "date_time") => vec!["date_time", "shown"],
        _ => vec![prop_key],
    }
}

/// Alias pairs where two fields on one struct are written back-to-back in a
/// single callback and only the primary field drives the retained UI
/// (`PageControl.active_tab` mirrors `active_page`; `ComboBox.text` mirrors
/// `selected` because Slint's `ComboBox` is index-driven).
fn primary_alias_for<'a>(class: &str, field_prop: &'a str) -> Option<&'a str> {
    match (class, field_prop) {
        ("PageControl", "active_tab") => Some("active_page"),
        ("ComboBox", "text") => Some("selected"),
        _ => None,
    }
}

/// Pre-existing Makepad debt already tracked under exact-equality ratchet in
/// `src/test/state_is_read/test.rs::DIVIDA_MAKEPAD`.
const MAKEPAD_PREEXISTING_DEBT: &[(&str, &str)] =
    &[("TabSheet", "visible"), ("TabSheet", "enabled")];

fn wire_sample_state_and_events(desc: &ComponentDesc, node: &mut Node, field: &str) {
    for ev in [
        "on_click",
        "on_change",
        "on_return",
        "on_moved",
        "on_close",
        "on_collapsed",
        "on_expanded",
        "on_select",
        "on_dbl_click",
        "on_timer",
        "on_popup",
    ] {
        if desc.events.iter().any(|e| e.name == ev) {
            node.events.insert(ev.to_string(), format!("{field}_{ev}"));
        }
    }
    if desc.props.iter().any(|p| p.key == "items") {
        let items = if desc.class == "TreeView" || desc.class == "ListView" {
            crawrad_ir::Item::list_to(&[
                crawrad_ir::Item::with_children("Alpha", vec![crawrad_ir::Item::new("AlphaChild")]),
                crawrad_ir::Item::new("Beta"),
            ])
        } else {
            Value::List(vec![
                Value::Str("Alpha".to_string()),
                Value::Str("Beta".to_string()),
            ])
        };
        node.props.insert("items".to_string(), items);
    }
    if desc.props.iter().any(|p| p.key == "checked_items") {
        node.props.insert(
            "checked_items".to_string(),
            Value::List(vec![Value::Str("Alpha".to_string())]),
        );
    }
    if desc.props.iter().any(|p| p.key == "removable") {
        node.props
            .insert("removable".to_string(), Value::Bool(true));
    }
    // Leave `opened` false on the first Drawer (the #128 reproducer where
    // `true && false` baked permanently invisible) and place a second Drawer
    // with `opened = true` below so BOTH design-time states are checked.
    if desc.props.iter().any(|p| p.key == "opened") {
        node.props.insert("opened".to_string(), Value::Bool(false));
    }
    if desc.props.iter().any(|p| p.key == "collapsed") {
        node.props
            .insert("collapsed".to_string(), Value::Bool(true));
    }
}

fn placed_from_desc(desc: &ComponentDesc, field: String) -> PlacedControl {
    let runtime_props = desc
        .props
        .iter()
        .filter(|p| p.runtime_state)
        .map(|p| (p.key.to_string(), p.kind.clone()))
        .collect();
    PlacedControl {
        class: desc.class.to_string(),
        field,
        runtime_props,
    }
}

/// Builds a form carrying every built-in component supported by `target`,
/// including both closed and open `Drawer`s, collapsed and expanded
/// `CategoryPanel`s, a `PageControl` with two `TabSheet`s, and nested controls.
fn form_with_all_components(target: &str) -> (Document, Vec<PlacedControl>) {
    let reg = Registry::builtin();
    let mut doc = Document::new("form_main", "Form");
    {
        let root = doc.node_mut("form_main").expect("root form");
        root.set_rect(Rect::new(0.0, 0.0, 960.0, 720.0));
        root.set_name("form_main");
        root.set_text("Bindable Reaches Markup Guard");
    }

    let mut placed = Vec::new();
    let mut y = 8.0;
    let mut descs: Vec<&ComponentDesc> = reg.all().collect();
    descs.sort_by_key(|d| reg.all().any(|o| o.item_class() == Some(d.class)));

    for desc in descs {
        if (desc.visual && desc.palette.is_empty()) || !desc.supports(target) {
            continue;
        }
        let id = reg.suggest_id(desc.class, |i| doc.node(i).is_some());
        let (w, h) = desc.default_size;
        let mut node = reg
            .instantiate(desc.class, id, Rect::new(8.0, y, w, h))
            .expect("catalogue instantiates class");
        let field = crate::identificador(node.name()).expect("valid ident");
        wire_sample_state_and_events(desc, &mut node, &field);

        let owner = doc
            .nodes
            .values()
            .find(|o| {
                reg.get(&o.class)
                    .and_then(|od| od.item_class())
                    .is_some_and(|item| item == desc.class)
            })
            .map(|o| o.id.clone());

        let record = placed_from_desc(desc, field);
        match owner {
            Some(owner) => doc.add_child(&owner, node).expect("add collection item"),
            None => doc
                .add_child("form_main", node)
                .expect("add top-level node"),
        };
        placed.push(record);
        y += h + 4.0;
    }

    // Add a second Drawer starting open so BOTH `opened = false` and
    // `opened = true` design-time states are proven dynamic.
    if let Some(drawer_desc) = reg.get("Drawer").filter(|d| d.supports(target)) {
        let mut open_drawer = reg
            .instantiate("Drawer", "drawer_open", Rect::new(260.0, 8.0, 220.0, 240.0))
            .expect("Drawer instantiates");
        open_drawer.set_name("drawer_open");
        wire_sample_state_and_events(drawer_desc, &mut open_drawer, "drawer_open");
        open_drawer
            .props
            .insert("opened".to_string(), Value::Bool(true));
        doc.add_child("form_main", open_drawer)
            .expect("add open drawer");
        placed.push(placed_from_desc(drawer_desc, "drawer_open".to_string()));
    }

    // Populate two TabSheets inside PageControl so active_page switching is covered.
    if let Some(pgc_id) = doc
        .nodes
        .values()
        .find(|n| n.class == "PageControl")
        .map(|n| n.id.clone())
        && let Some(tab_desc) = reg.get("TabSheet")
    {
        for (idx, name) in ["tab_first", "tab_second"].iter().enumerate() {
            let mut tab = reg
                .instantiate("TabSheet", *name, Rect::new(0.0, 24.0, 200.0, 120.0))
                .expect("TabSheet instantiates");
            tab.set_name(*name);
            tab.set_text(format!("Page {}", idx + 1));
            doc.add_child(&pgc_id, tab).expect("add TabSheet");
            placed.push(placed_from_desc(tab_desc, (*name).to_string()));
        }
    }

    // Add a nested Drawer inside Panel to verify `emit_children` injection too.
    if let Some(panel_id) = doc
        .nodes
        .values()
        .find(|n| n.class == "Panel")
        .map(|n| n.id.clone())
        && let Some(drawer_desc) = reg.get("Drawer").filter(|d| d.supports(target))
    {
        let mut nested = reg
            .instantiate("Drawer", "nested_drawer", Rect::new(4.0, 4.0, 140.0, 100.0))
            .expect("nested Drawer instantiates");
        nested.set_name("nested_drawer");
        wire_sample_state_and_events(drawer_desc, &mut nested, "nested_drawer");
        doc.add_child(&panel_id, nested).expect("add nested Drawer");
        placed.push(placed_from_desc(drawer_desc, "nested_drawer".to_string()));
    }

    doc.validate().expect("valid guard document");
    (doc, placed)
}

fn generate_designer(generator: &dyn Gerador, doc: &Document) -> String {
    generator
        .gerar(doc, "guard_app", &Registry::builtin())
        .expect("generation succeeds")
        .into_iter()
        .find(|f| f.caminho.to_string_lossy().ends_with("designer.rs"))
        .expect("designer file")
        .conteudo
}

fn brace_delta(line: &str) -> i32 {
    let mut delta = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    for ch in line.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_string {
            match ch {
                '\\' => escaped = true,
                '"' => in_string = false,
                _ => {}
            }
        } else {
            match ch {
                '"' => in_string = true,
                '{' => delta += 1,
                '}' => delta -= 1,
                _ => {}
            }
        }
    }
    delta
}

/// Splits a Slint designer file into
/// `(slint_header, slint_element_tree, sync_ui_body, app_main_body)`.
fn split_slint_designer(designer: &str) -> (&str, &str, &str, &str) {
    let slint_start = designer
        .find("export component ")
        .expect("slint window component");
    let sync_start = designer.find("fn sync_ui(").expect("slint sync_ui");
    let app_start = designer.find("pub fn app_main()").expect("slint app_main");

    let mut slint_end = sync_start;
    let mut depth = 0i32;
    let mut started = false;
    let mut offset = slint_start;
    for line in designer[slint_start..sync_start].split_inclusive('\n') {
        depth += brace_delta(line);
        offset += line.len();
        if depth > 0 {
            started = true;
        }
        if started && depth == 0 {
            slint_end = offset;
            break;
        }
    }
    let slint_block = &designer[slint_start..slint_end];
    let elem_start = slint_block
        .find(":= ")
        .and_then(|pos| slint_block[..pos].rfind('\n'))
        .unwrap_or(slint_block.len());
    let slint_header = &slint_block[..elem_start];
    let slint_tree = &slint_block[elem_start..];
    let sync_body = &designer[sync_start..app_start];
    let app_body = &designer[app_start..];
    (slint_header, slint_tree, sync_body, app_body)
}

/// Parses `pub <field>: <Class>,` entries from `pub struct FormMain { ... }`.
fn form_field_classes(designer: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let Some(start) = designer.find("pub struct FormMain {") else {
        return map;
    };
    let rest = &designer[start + "pub struct FormMain {".len()..];
    let Some(end) = rest.find('}') else {
        return map;
    };
    for line in rest[..end].lines() {
        let trimmed = line.trim();
        if let Some(after_pub) = trimmed.strip_prefix("pub ")
            && let Some((name, ty)) = after_pub.trim_end_matches(',').split_once(':')
        {
            let name = name.trim();
            let ty = ty.trim();
            if name != "base" && !name.is_empty() && !ty.is_empty() {
                map.insert(name.to_string(), ty.to_string());
            }
        }
    }
    map
}

/// Extracts every `window.set_<prop>(` call name that sits inside the same
/// top-level block of `sync_ui` as a read of `app_guard.form.<field>.<prop>`.
fn slint_setters_fed_by_field_prop(sync_body: &str, field: &str, struct_prop: &str) -> Vec<String> {
    let needle = format!("app_guard.form.{field}.{struct_prop}");
    let setter_prefix = format!("window.set_{field}_");
    let lines: Vec<&str> = sync_body.lines().collect();

    let mut setters = Vec::new();
    let mut idx = 0usize;
    while idx < lines.len() {
        let trimmed = lines[idx].trim();
        let is_block_start = trimmed.starts_with("if let Ok(") || trimmed == "{";
        if !is_block_start {
            idx += 1;
            continue;
        }
        let mut depth = brace_delta(lines[idx]);
        let mut block = String::from(lines[idx]);
        block.push('\n');
        let mut end = idx + 1;
        while end < lines.len() && depth > 0 {
            block.push_str(lines[end]);
            block.push('\n');
            depth += brace_delta(lines[end]);
            end += 1;
        }
        if contains_ident_access(&block, &needle) {
            let mut rest = block.as_str();
            while let Some(pos) = rest.find(&setter_prefix) {
                let after = &rest[pos + "window.set_".len()..];
                if let Some(paren) = after.find('(') {
                    let prop_name = after[..paren].trim();
                    if !prop_name.is_empty() && !setters.iter().any(|s| s == prop_name) {
                        setters.push(prop_name.to_string());
                    }
                }
                rest = &rest[pos + setter_prefix.len()..];
            }
        }
        idx = end;
    }
    setters
}

/// Checks whether `haystack` contains `needle` followed by a non-identifier
/// character (so `.form.a.text` does not match `.form.a.text_hint`).
fn contains_ident_access(haystack: &str, needle: &str) -> bool {
    let bytes = haystack.as_bytes();
    let mut offset = 0usize;
    while let Some(pos) = haystack[offset..].find(needle) {
        let end = offset + pos + needle.len();
        let next_is_ident = bytes
            .get(end)
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_');
        if !next_is_ident {
            return true;
        }
        offset += pos + needle.len();
    }
    false
}

/// Checks whether a root property `<prop_name>` is declared in the Slint window
/// header (`in property <...> <prop_name>` or `in-out property <...> <prop_name>`).
fn slint_header_declares_property(slint_header: &str, prop_name: &str) -> bool {
    for line in slint_header.lines() {
        let trimmed = line.trim();
        if !(trimmed.starts_with("in-out property ") || trimmed.starts_with("in property ")) {
            continue;
        }
        if let Some(after_gt) = trimmed.rfind('>') {
            let decl = trimmed[after_gt + 1..].trim();
            let name = decl.split([':', ';']).next().map(str::trim).unwrap_or("");
            if name == prop_name {
                return true;
            }
        }
    }
    false
}

/// Extracts every `(field, prop, callback_calls_sync_ui)` mutation performed by
/// Slint callbacks in `app_main()`.
fn slint_callback_mutations(app_body: &str) -> Vec<(String, String, bool)> {
    let lines: Vec<&str> = app_body.lines().collect();
    let mut out = Vec::new();
    let mut idx = 0usize;
    while idx < lines.len() {
        let trimmed = lines[idx].trim();
        if !trimmed.starts_with("window.on_") {
            idx += 1;
            continue;
        }
        let mut depth = brace_delta(lines[idx]);
        let mut body = String::from(lines[idx]);
        body.push('\n');
        let mut end = idx + 1;
        while end < lines.len() && depth > 0 {
            body.push_str(lines[end]);
            body.push('\n');
            depth += brace_delta(lines[end]);
            end += 1;
        }
        let calls_sync = body.contains("sync_ui(");
        for (field, prop) in extract_mutations_with_prefix(&body, "f.form.") {
            out.push((field, prop, calls_sync));
        }
        idx = end;
    }
    out
}

/// Extracts `(field, prop)` pairs mutated via `<prefix><field>.<prop> = ...`,
/// `+=`, `-=`, `.push(`, `.remove(`, or `.toggle_collapse(` (ignoring `==`,
/// `!=`, `<=`, `>=`).
fn extract_mutations_with_prefix(code: &str, prefix: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for line in code.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        let mut rest = trimmed;
        while let Some(pos) = rest.find(prefix) {
            let after = &rest[pos + prefix.len()..];
            let field_end = after
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(after.len());
            let field = &after[..field_end];
            if !field.is_empty() && after[field_end..].starts_with('.') {
                let after_dot = &after[field_end + 1..];
                let prop_end = after_dot
                    .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .unwrap_or(after_dot.len());
                let prop = &after_dot[..prop_end];
                let tail = after_dot[prop_end..].trim_start();
                let is_assign = (tail.starts_with('=') && !tail.starts_with("=="))
                    || tail.starts_with("+=")
                    || tail.starts_with("-=");
                let is_collection_mut = tail.starts_with(".push(")
                    || tail.starts_with(".remove(")
                    || tail.starts_with(".clear(");
                let is_toggle_collapse = prop == "toggle_collapse" && tail.starts_with('(');
                if !prop.is_empty() && (is_assign || is_collection_mut) {
                    let pair = (field.to_string(), prop.to_string());
                    if !found.contains(&pair) {
                        found.push(pair);
                    }
                } else if is_toggle_collapse {
                    let pair = (field.to_string(), "collapsed".to_string());
                    if !found.contains(&pair) {
                        found.push(pair);
                    }
                }
            }
            rest = &rest[pos + prefix.len()..];
        }
    }
    found
}

/// Checks whether `code` contains at least one non-LHS read of
/// `<prefix><field>.<prop>`.
fn has_non_lhs_read(code: &str, prefix: &str, field: &str, prop: &str) -> bool {
    let needle = format!("{prefix}{field}.{prop}");
    let bytes = code.as_bytes();
    for line in code.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        let mut offset = 0usize;
        while let Some(pos) = trimmed[offset..].find(&needle) {
            let start = offset + pos;
            let end = start + needle.len();
            let next_is_ident = trimmed
                .as_bytes()
                .get(end)
                .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_');
            if !next_is_ident {
                let tail = trimmed[end..].trim_start();
                let is_pure_write = (tail.starts_with('=') && !tail.starts_with("=="))
                    || tail.starts_with(".push(")
                    || tail.starts_with(".remove(");
                if !is_pure_write {
                    let _ = bytes;
                    return true;
                }
            }
            offset = end;
        }
    }
    false
}

/// Scans `.slint` markup for baked constant visibility compounds such as
/// `visible: root.<field>_visible && (true && false);` or `&& false;`
/// (the exact #128 shape) and for `readonly`, `enabled`, or `opacity` mixing
/// appearance/enabling with read-only or open/collapsed state (carrying #74's
/// rule).
fn slint_markup_binding_antipatterns(slint_tree: &str) -> Vec<String> {
    let mut violations = Vec::new();
    for (idx, line) in slint_tree.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("visible:")
            && (trimmed.contains("true && false")
                || trimmed.contains("true && true")
                || trimmed.contains("false && true")
                || trimmed.contains("false && false")
                || trimmed.contains("&& false")
                || trimmed.contains("&& (false)")
                || trimmed.contains("&& true")
                || trimmed.contains("&& (true)"))
        {
            violations.push(format!(
                "line {}: `visible:` bakes a design-time boolean literal instead of binding a root property: `{trimmed}`",
                idx + 1
            ));
        }
        if trimmed.starts_with("read-only:") && trimmed.contains("_enabled") {
            violations.push(format!(
                "line {}: `read-only:` depends on `_enabled` (violates #74): `{trimmed}`",
                idx + 1
            ));
        }
        if trimmed.starts_with("enabled:")
            && (trimmed.contains("_readonly")
                || trimmed.contains("_opened")
                || trimmed.contains("_collapsed"))
        {
            violations.push(format!(
                "line {}: `enabled:` depends on non-enabled state (violates #74 / #128): `{trimmed}`",
                idx + 1
            ));
        }
        if trimmed.starts_with("opacity:")
            && (trimmed.contains("_opened")
                || trimmed.contains("_collapsed")
                || trimmed.contains("_readonly"))
        {
            violations.push(format!(
                "line {}: `opacity:` greys on non-enabled state (violates #74 / #128): `{trimmed}`",
                idx + 1
            ));
        }
    }
    violations
}

/// General Slint check #1: every `PropDesc::runtime_state` property declared on
/// every visual Slint class must declare a root property, push it in `sync_ui`,
/// and reach `.slint` markup (or a Rust callback guard for `readonly` on
/// widgets without a native Slint `read-only` property). Every non-`readonly`
/// setter pushed in `sync_ui` for that property must itself be read in markup
/// so a dead setter cannot hide behind a live sibling in the same lock block.
fn check_slint_runtime_state_reaches_markup(
    designer: &str,
    placed: &[PlacedControl],
) -> Vec<String> {
    let (slint_header, slint_tree, sync_body, app_body) = split_slint_designer(designer);
    let mut violations = slint_markup_binding_antipatterns(slint_tree);

    for ctrl in placed {
        if !slint_components::emits_slint_element(&ctrl.class) {
            continue;
        }
        for (prop_key, kind) in &ctrl.runtime_props {
            let candidates = candidate_struct_fields(&ctrl.class, prop_key);
            let mut matched_setters = Vec::new();
            for cand in &candidates {
                for setter in slint_setters_fed_by_field_prop(sync_body, &ctrl.field, cand) {
                    if !matched_setters.contains(&setter) {
                        matched_setters.push(setter);
                    }
                }
            }

            if matched_setters.is_empty() {
                violations.push(format!(
                    "[slint] {} ({}): runtime-state property `{prop_key}` is never pushed from `app_guard.form.{}` in `sync_ui`",
                    ctrl.class, ctrl.field, ctrl.field
                ));
                continue;
            }

            let mut any_in_markup = false;
            let mut dead_non_readonly_setters = Vec::new();
            for setter_prop in &matched_setters {
                if !slint_header_declares_property(slint_header, setter_prop) {
                    violations.push(format!(
                        "[slint] {} ({}): `sync_ui` calls `window.set_{setter_prop}` for `{prop_key}`, but no root property `{setter_prop}` is declared",
                        ctrl.class, ctrl.field
                    ));
                }
                if contains_ident_access(slint_tree, &format!("root.{setter_prop}")) {
                    any_in_markup = true;
                } else if !setter_prop.ends_with("_readonly") {
                    dead_non_readonly_setters.push(setter_prop.clone());
                }
            }

            let guarded_in_callback = prop_key == "readonly"
                && contains_ident_access(app_body, &format!("f.form.{}.readonly", ctrl.field));

            if !any_in_markup && !guarded_in_callback {
                violations.push(format!(
                    "[slint] {} ({}): runtime-state property `{prop_key}` (`{kind:?}`) never reaches `.slint` markup via `root.{}_*` (setters: {:?})",
                    ctrl.class, ctrl.field, ctrl.field, matched_setters
                ));
            } else if !dead_non_readonly_setters.is_empty() {
                violations.push(format!(
                    "[slint] {} ({}): `sync_ui` pushes {:?} for `{prop_key}`, yet `.slint` markup never reads them",
                    ctrl.class, ctrl.field, dead_non_readonly_setters
                ));
            }
        }
    }

    violations
}

/// General Slint check #2 (zero-memory rule): every model field assigned or
/// mutated by generated Slint callbacks in `app_main()` MUST:
/// 1. be pushed by `sync_ui` via `window.set_<field>_*`,
/// 2. have every pushed root property declared on the Window AND read in the
///    `.slint` element tree, and
/// 3. trigger `sync_ui(&window, &form)` at the end of the mutating callback.
fn check_slint_assigned_properties_reach_markup(designer: &str) -> (usize, Vec<String>) {
    let (slint_header, slint_tree, sync_body, app_body) = split_slint_designer(designer);
    let classes = form_field_classes(designer);
    let mutations = slint_callback_mutations(app_body);
    let mut checked = 0usize;
    let mut violations = slint_markup_binding_antipatterns(slint_tree);

    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    for (field, prop, calls_sync) in mutations {
        let class = classes
            .get(&field)
            .map(String::as_str)
            .unwrap_or("<unknown>");
        if !classes.is_empty() && !slint_components::emits_slint_element(class) {
            continue;
        }
        if !calls_sync {
            violations.push(format!(
                "[slint] {class} ({field}): callback assigns `f.form.{field}.{prop}` without calling `sync_ui(&window, &form)`"
            ));
        }

        let target_prop = primary_alias_for(class, &prop).unwrap_or(&prop);
        if !seen.insert((field.clone(), target_prop.to_string())) {
            continue;
        }
        checked += 1;

        let setters = slint_setters_fed_by_field_prop(sync_body, &field, target_prop);
        if setters.is_empty() {
            violations.push(format!(
                "[slint] {class} ({field}): callback assigns `f.form.{field}.{prop}` yet `sync_ui` never pushes `app_guard.form.{field}.{target_prop}` to `window.set_{field}_*`"
            ));
            continue;
        }

        let mut reaches_markup = false;
        let mut dead_setters = Vec::new();
        for setter_prop in &setters {
            if !slint_header_declares_property(slint_header, setter_prop) {
                violations.push(format!(
                    "[slint] {class} ({field}): `sync_ui` writes `window.set_{setter_prop}` for assigned `{prop}`, but the window declares no `{setter_prop}` property"
                ));
            }
            if contains_ident_access(slint_tree, &format!("root.{setter_prop}")) {
                reaches_markup = true;
            } else if !setter_prop.ends_with("_readonly") {
                dead_setters.push(setter_prop.clone());
            }
        }
        if !reaches_markup {
            violations.push(format!(
                "[slint] {class} ({field}): callback assigns `f.form.{field}.{prop}`, `sync_ui` sets {:?}, yet `.slint` markup never reads any `root.{field}_*` property for it",
                setters
            ));
        } else if !dead_setters.is_empty() {
            violations.push(format!(
                "[slint] {class} ({field}): callback assigns `f.form.{field}.{prop}` and `sync_ui` writes {:?}, yet `.slint` markup never reads them",
                dead_setters
            ));
        }
    }

    (checked, violations)
}

/// General Makepad check: every `PropDesc::runtime_state` property and every
/// registry-backed field assigned in `handle_actions` must be read by `sync_ui`
/// (or `handle_actions` for `readonly`), never write-only.
fn check_makepad_runtime_and_assigned(
    designer: &str,
    placed: &[PlacedControl],
    reg: &Registry,
) -> (usize, Vec<String>) {
    let sync_start = designer
        .find("pub fn sync_ui(&mut self")
        .expect("makepad sync_ui");
    let sync_end = sync_start
        + designer[sync_start..]
            .find("pub struct FormMain")
            .expect("makepad FormMain");
    let actions_start = designer
        .find("fn handle_actions(&mut self")
        .expect("makepad handle_actions");
    let sync_body = &designer[sync_start..sync_end];
    let actions_body = &designer[actions_start..];
    let classes = form_field_classes(designer);

    let mut violations = Vec::new();
    for ctrl in placed {
        let Some(desc) = reg.get(&ctrl.class) else {
            continue;
        };
        if !desc.visual {
            continue;
        }
        for (prop_key, _) in &ctrl.runtime_props {
            let candidates = candidate_struct_fields(&ctrl.class, prop_key);
            let read_in_sync = candidates.iter().any(|cand| {
                contains_ident_access(sync_body, &format!("self.form.{}.{cand}", ctrl.field))
            });
            let read_in_actions = prop_key == "readonly"
                && contains_ident_access(
                    actions_body,
                    &format!("self.form.{}.readonly", ctrl.field),
                );
            let is_known_debt =
                MAKEPAD_PREEXISTING_DEBT.contains(&(ctrl.class.as_str(), prop_key.as_str()));
            if is_known_debt {
                if read_in_sync || read_in_actions {
                    violations.push(format!(
                        "[makepad] {} ({}): `{prop_key}` is now read — delete it from `MAKEPAD_PREEXISTING_DEBT`",
                        ctrl.class, ctrl.field
                    ));
                }
                continue;
            }
            if !read_in_sync && !read_in_actions {
                violations.push(format!(
                    "[makepad] {} ({}): runtime-state property `{prop_key}` is never read in `sync_ui`",
                    ctrl.class, ctrl.field
                ));
            }
        }
    }

    let mut checked_mutations = 0usize;
    for (field, prop) in extract_mutations_with_prefix(actions_body, "self.form.") {
        let Some(class) = classes.get(&field) else {
            continue;
        };
        let target_prop = primary_alias_for(class, &prop).unwrap_or(&prop);
        let is_registry_prop = reg.get(class).is_some_and(|d| {
            d.props.iter().any(|p| {
                p.key == target_prop || candidate_struct_fields(class, p.key).contains(&target_prop)
            })
        });
        if !is_registry_prop {
            continue;
        }
        // The colour a `ColorDialog` was answered with has nothing on the form
        // to reach: `execute` reads it, to open the window on it.
        if (class.as_str(), target_prop) == ("ColorDialog", "color") {
            assert!(designer.contains("self.answer.open(&self.title, self.color.into());"));
            continue;
        }
        checked_mutations += 1;
        if !contains_ident_access(sync_body, &format!("self.form.{field}.{target_prop}")) {
            violations.push(format!(
                "[makepad] {class} ({field}): `handle_actions` assigns `self.form.{field}.{prop}` yet `sync_ui` never reads `self.form.{field}.{target_prop}`"
            ));
        }
    }

    (checked_mutations, violations)
}

/// General egui check: every `PropDesc::runtime_state` property and every field
/// assigned in `show()` must have at least one non-LHS read in `show()`.
fn check_egui_runtime_and_assigned(
    designer: &str,
    placed: &[PlacedControl],
    reg: &Registry,
) -> (usize, Vec<String>) {
    let show_start = designer
        .find("pub fn show(&mut self")
        .expect("egui designer has show()");
    let show_body = &designer[show_start..];
    let classes = form_field_classes(designer);

    let mut violations = Vec::new();
    for ctrl in placed {
        let Some(desc) = reg.get(&ctrl.class) else {
            continue;
        };
        if !desc.visual {
            continue;
        }
        for (prop_key, _) in &ctrl.runtime_props {
            let candidates = candidate_struct_fields(&ctrl.class, prop_key);
            let read = candidates
                .iter()
                .any(|cand| has_non_lhs_read(show_body, "self.", &ctrl.field, cand));
            if !read {
                violations.push(format!(
                    "[egui] {} ({}): runtime-state property `{prop_key}` has no non-LHS read in `show()`",
                    ctrl.class, ctrl.field
                ));
            }
        }
    }

    let mut checked_mutations = 0usize;
    for (field, prop) in extract_mutations_with_prefix(show_body, "self.") {
        let Some(class) = classes.get(&field) else {
            continue;
        };
        // Non-visual dialogs (`MessageDialog`) populate output-only return
        // fields (`modal_result`) that are NOT catalogue properties so the
        // user's `on_close` handler can inspect them. Every visual component
        // field and every catalogue property on any component stays checked.
        if let Some(desc) = reg.get(class) {
            let is_registry_prop = desc.props.iter().any(|p| {
                p.key == prop || candidate_struct_fields(class, p.key).contains(&prop.as_str())
            });
            if !desc.visual && !is_registry_prop {
                continue;
            }
        }
        checked_mutations += 1;
        if !has_non_lhs_read(show_body, "self.", &field, &prop) {
            violations.push(format!(
                "[egui] {class} ({field}): `show()` assigns `self.{field}.{prop}` yet never reads it"
            ));
        }
    }

    (checked_mutations, violations)
}

#[test]
fn every_runtime_state_property_reaches_markup_across_all_targets() {
    let reg = Registry::builtin();

    // 1. Slint
    let (slint_doc, slint_placed) = form_with_all_components("slint");
    let slint_designer = generate_designer(&GeradorSlint, &slint_doc);
    let slint_runtime_count: usize = slint_placed
        .iter()
        .filter(|c| slint_components::emits_slint_element(&c.class))
        .map(|c| c.runtime_props.len())
        .sum();
    assert!(
        slint_runtime_count >= 120,
        "expected >= 120 visual Slint runtime-state properties across catalogue, got {slint_runtime_count}"
    );
    let slint_violations = check_slint_runtime_state_reaches_markup(&slint_designer, &slint_placed);
    assert!(
        slint_violations.is_empty(),
        "Slint runtime-state property dropped or baked as literal:\n  {}",
        slint_violations.join("\n  ")
    );

    // 2. egui
    let (egui_doc, egui_placed) = form_with_all_components("egui");
    let egui_designer = generate_designer(&GeradorRxp, &egui_doc);
    let (egui_muts, egui_violations) =
        check_egui_runtime_and_assigned(&egui_designer, &egui_placed, &reg);
    assert!(
        egui_muts >= 25,
        "expected >= 25 egui assigned properties inspected, got {egui_muts}"
    );
    assert!(
        egui_violations.is_empty(),
        "egui runtime-state or assigned property dropped:\n  {}",
        egui_violations.join("\n  ")
    );

    // 3. Makepad
    let (mp_doc, mp_placed) = form_with_all_components("makepad");
    let mp_designer = generate_designer(&GeradorMakepad, &mp_doc);
    let (mp_muts, mp_violations) =
        check_makepad_runtime_and_assigned(&mp_designer, &mp_placed, &reg);
    assert!(
        mp_muts >= 25,
        "expected >= 25 Makepad assigned properties inspected, got {mp_muts}"
    );
    assert!(
        mp_violations.is_empty(),
        "Makepad runtime-state or assigned property dropped:\n  {}",
        mp_violations.join("\n  ")
    );
}

#[test]
fn every_assigned_model_property_reaches_slint_markup_and_resyncs() {
    let (doc, _placed) = form_with_all_components("slint");
    let designer = generate_designer(&GeradorSlint, &doc);

    let (checked, violations) = check_slint_assigned_properties_reach_markup(&designer);
    assert!(
        checked >= 20,
        "expected >= 20 assigned Slint model properties inspected, got {checked}"
    );
    assert!(
        violations.is_empty(),
        "Slint callback mutates model state that never reaches `.slint` markup or never resyncs:\n  {}",
        violations.join("\n  ")
    );
}

#[test]
fn committed_examples_include_drawer_and_bind_every_assigned_property() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root");

    let slint_path = workspace.join(
        "examples/components/state-properties-slint/state_properties/src/form_main.designer.rs",
    );
    let slint_src = std::fs::read_to_string(&slint_path)
        .expect("committed slint state_properties designer must exist");
    assert!(
        slint_src.contains("pub struct Drawer") && slint_src.contains("pub drawer1: Drawer,"),
        "committed slint example must include a Drawer so the guard covers it"
    );
    assert!(
        slint_src.contains("in-out property <bool> drawer1_opened: false;")
            && slint_src.contains("visible: root.drawer1_visible && root.drawer1_opened;")
            && slint_src.contains("window.set_drawer1_opened(app_guard.form.drawer1.opened);"),
        "committed slint example must bind and sync `drawer1.opened` dynamically (never baked literal)"
    );
    let (slint_checked, slint_hits) = check_slint_assigned_properties_reach_markup(&slint_src);
    assert!(
        slint_checked >= 20,
        "committed slint example must exercise >= 20 assigned properties, got {slint_checked}"
    );
    assert!(
        slint_hits.is_empty(),
        "committed slint example drops assigned model state:\n  {}",
        slint_hits.join("\n  ")
    );

    let egui_path = workspace.join(
        "examples/components/state-properties-egui/state_properties/src/form_main.designer.rs",
    );
    let egui_src = std::fs::read_to_string(&egui_path)
        .expect("committed egui state_properties designer must exist");
    assert!(
        egui_src.contains("pub struct Drawer") && egui_src.contains("pub drawer1: Drawer,"),
        "committed egui example must include a Drawer so the guard covers it"
    );
    let reg = Registry::builtin();
    let (_, egui_hits) = check_egui_runtime_and_assigned(&egui_src, &[], &reg);
    assert!(
        egui_hits.is_empty(),
        "committed egui example has write-only assigned model state:\n  {}",
        egui_hits.join("\n  ")
    );
}

/// **The guard bites**: feed broken synthetic designers covering every failure
/// shape into the exact guard helpers and assert every regression is caught.
#[test]
fn the_guard_bites_on_every_dropped_baked_or_unsynced_model_property() {
    // 1. Exact #128 shape: Drawer.opened baked as `(true && false)` literal,
    //    missing from `sync_ui`, and close callback omits `sync_ui`.
    let baked_drawer = "\
        export component FormMainWindow inherits Window {\n\
            in-out property <bool> drawer1_visible: true;\n\
            in-out property <bool> drawer1_enabled: true;\n\
            drawer1 := Rectangle {\n\
                visible: root.drawer1_visible && (true && false);\n\
                opacity: root.drawer1_enabled ? 1.0 : 0.45;\n\
            }\n\
        }\n\
        pub struct FormMain {\n\
            pub drawer1: Drawer,\n\
        }\n\
        fn sync_ui(window: &FormMainWindow, app: &Arc<Mutex<FormMainApp>>) {\n\
            if let Ok(app_guard) = app.lock() {\n\
                window.set_drawer1_visible(app_guard.form.drawer1.visible);\n\
            }\n\
            if let Ok(app_guard) = app.lock() {\n\
                window.set_drawer1_enabled(app_guard.form.drawer1.enabled);\n\
            }\n\
        }\n\
        pub fn app_main() {\n\
            window.on_drawer1_close_clicked(move || {\n\
                if let Ok(mut f) = form.lock() && f.form.drawer1.enabled {\n\
                    f.form.drawer1.opened = false;\n\
                }\n\
            });\n\
        }\n";
    let (checked, hits) = check_slint_assigned_properties_reach_markup(baked_drawer);
    assert_eq!(checked, 1);
    assert!(
        hits.len() >= 3,
        "guard must catch baked literal visible, missing sync_ui push, and missing callback resync: {hits:?}"
    );

    // 2. Zero-memory future component (`Accordion.expanded`) NOT in any
    //    hand-maintained list: callback mutates `expanded` and even calls
    //    `sync_ui`, yet `sync_ui` never pushes it.
    let future_component = "\
        export component FormMainWindow inherits Window {\n\
            in-out property <bool> acc1_visible: true;\n\
            acc1 := Rectangle {\n\
                visible: root.acc1_visible;\n\
            }\n\
        }\n\
        fn sync_ui(window: &FormMainWindow, app: &Arc<Mutex<FormMainApp>>) {\n\
            if let Ok(app_guard) = app.lock() {\n\
                window.set_acc1_visible(app_guard.form.acc1.visible);\n\
            }\n\
        }\n\
        pub fn app_main() {\n\
            window.on_acc1_toggle(move || {\n\
                if let Ok(mut f) = form.lock() {\n\
                    f.form.acc1.expanded = !f.form.acc1.expanded;\n\
                }\n\
                if let Some(window) = weak.upgrade() {\n\
                    sync_ui(&window, &form);\n\
                }\n\
            });\n\
        }\n";
    let (checked, hits) = check_slint_assigned_properties_reach_markup(future_component);
    assert_eq!(checked, 1);
    assert_eq!(
        hits.len(),
        1,
        "zero-memory guard must catch un-synced future property `Accordion.expanded`: {hits:?}"
    );

    // 3. Dead Window property: `sync_ui` pushes `window.set_drawer1_opened`,
    //    callback resyncs, property is declared, YET `.slint` markup never
    //    reads `root.drawer1_opened`.
    let dead_root_prop = "\
        export component FormMainWindow inherits Window {\n\
            in-out property <bool> drawer1_opened: false;\n\
            drawer1 := Rectangle {\n\
                visible: true;\n\
            }\n\
        }\n\
        pub struct FormMain {\n\
            pub drawer1: Drawer,\n\
        }\n\
        fn sync_ui(window: &FormMainWindow, app: &Arc<Mutex<FormMainApp>>) {\n\
            if let Ok(app_guard) = app.lock() {\n\
                window.set_drawer1_opened(app_guard.form.drawer1.opened);\n\
            }\n\
        }\n\
        pub fn app_main() {\n\
            window.on_drawer1_close_clicked(move || {\n\
                if let Ok(mut f) = form.lock() {\n\
                    f.form.drawer1.opened = false;\n\
                }\n\
                sync_ui(&window, &form);\n\
            });\n\
        }\n";
    let (_, hits) = check_slint_assigned_properties_reach_markup(dead_root_prop);
    assert_eq!(
        hits.len(),
        1,
        "guard must catch a root property pushed in sync_ui that never reaches markup: {hits:?}"
    );

    // 4. Carrying #74's rule: implementing `opened` via `opacity` dimming or
    //    `read-only` via `enabled` (or `enabled` via `readonly`) is rejected.
    let bad_antipatterns = "\
        drawer1 := Rectangle {\n\
            opacity: root.drawer1_opened ? 1.0 : 0.45;\n\
        }\n\
        edt1 := LineEdit {\n\
            read-only: !root.edt1_enabled;\n\
            enabled: !root.edt1_readonly;\n\
        }\n";
    let hits = slint_markup_binding_antipatterns(bad_antipatterns);
    assert_eq!(
        hits.len(),
        3,
        "guard must reject greying on `opened`, `read-only` from `enabled`, and `enabled` from `readonly`: {hits:?}"
    );

    // 4b. Dead sibling setter inside a multi-setter `sync_ui` block: `chips1_item_index`
    //     reaches markup, but `chips1_items` pushed in the same lock block does not.
    let dead_sibling = "\
        export component FormMainWindow inherits Window {\n\
            in-out property <int> chips1_item_index: 0;\n\
            in-out property <[string]> chips1_items: [\"A\"];\n\
            chips1 := HorizontalLayout {\n\
                for item[index] in [\"A\"]: Rectangle {\n\
                    background: index == root.chips1_item_index ? red : blue;\n\
                }\n\
            }\n\
        }\n\
        pub struct FormMain {\n\
            pub chips1: Chips,\n\
        }\n\
        fn sync_ui(window: &FormMainWindow, app: &Arc<Mutex<FormMainApp>>) {\n\
            if let Ok(app_guard) = app.lock() {\n\
                window.set_chips1_item_index(app_guard.form.chips1.item_index as i32);\n\
                window.set_chips1_items(app_guard.form.chips1.items.clone().into());\n\
            }\n\
        }\n\
        pub fn app_main() {\n\
            window.on_chips1_removed(move |idx| {\n\
                if let Ok(mut f) = form.lock() {\n\
                    f.form.chips1.items.remove(idx as usize);\n\
                }\n\
                sync_ui(&window, &form);\n\
            });\n\
        }\n";
    let (_, sibling_hits) = check_slint_assigned_properties_reach_markup(dead_sibling);
    assert_eq!(
        sibling_hits.len(),
        1,
        "guard must catch a dead setter sharing a `sync_ui` block with a live setter: {sibling_hits:?}"
    );

    // 5. Makepad write-only field in `handle_actions` never read in `sync_ui`.
    let bad_makepad = "\
        pub fn sync_ui(&mut self, cx: &mut Cx) {\n\
            self.ui.view(id!(drawer1)).set_visible(cx, self.form.drawer1.visible);\n\
        }\n\
        pub struct FormMain {\n\
            pub drawer1: Drawer,\n\
        }\n\
        fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {\n\
            self.form.drawer1.opened = false;\n\
        }\n";
    let reg = Registry::builtin();
    let (_, mp_hits) = check_makepad_runtime_and_assigned(bad_makepad, &[], &reg);
    assert_eq!(
        mp_hits.len(),
        1,
        "Makepad guard must catch write-only `drawer1.opened` in handle_actions: {mp_hits:?}"
    );

    // 6. egui write-only field in `show()` with zero non-LHS reads.
    let bad_egui = "\
        pub struct FormMain {\n\
            pub drawer1: Drawer,\n\
        }\n\
        pub fn show(&mut self, ui: &mut egui::Ui) {\n\
            self.drawer1.opened = false;\n\
        }\n";
    let (_, egui_hits) = check_egui_runtime_and_assigned(bad_egui, &[], &reg);
    assert_eq!(
        egui_hits.len(),
        1,
        "egui guard must catch write-only `drawer1.opened` in show(): {egui_hits:?}"
    );
}

/// Proves that Slint's central binding seam (`synced_shared_states`,
/// `bindable_states`, `dims_outer_when_disabled`, `inject_shared_bindings`)
/// derives directly from `crawrad-registry`'s `PropDesc::runtime_state` rather
/// than hand-kept component class lists, excludes non-visual components like
/// `Timer`/`StatusPanel`, and preserves #74's appearance rule.
#[test]
fn bindable_states_derives_from_catalogue_runtime_state() {
    let reg = Registry::builtin();

    // Non-visual components (Timer, StatusPanel, MenuItem, MessageDialog, ...)
    // receive NO Slint root properties or outer-element bindings.
    for non_visual in [
        "Timer",
        "StatusPanel",
        "MenuItem",
        "MainMenu",
        "PopupMenu",
        "MessageDialog",
        "OpenDialog",
        "SaveDialog",
        "FolderDialog",
        "ColorDialog",
        "ActionList",
        "Action",
        "ImageList",
        "ListColumn",
    ] {
        assert!(
            !slint_components::emits_slint_element(non_visual),
            "{non_visual} must not emit a Slint element"
        );
        assert!(
            slint_components::synced_shared_states(non_visual).is_empty(),
            "{non_visual} must not declare Slint shared states"
        );
        assert!(
            slint_components::bindable_states(non_visual, "Rectangle").is_empty(),
            "{non_visual} must have empty bindable_states"
        );
        assert!(
            !slint_components::dims_outer_when_disabled(non_visual, "Rectangle"),
            "{non_visual} must not dim outer element"
        );
    }

    // Drawer: `visible` and `opened` derive from `runtime_state` and compose
    // onto `visible:` centrally; `enabled` dims outer `Rectangle` via opacity.
    assert_eq!(
        slint_components::bindable_states("Drawer", "Rectangle"),
        vec![("visible", "visible"), ("opened", "visible")]
    );
    assert!(slint_components::dims_outer_when_disabled(
        "Drawer",
        "Rectangle"
    ));
    let injected_drawer = slint_components::inject_shared_bindings(
        "Drawer",
        "drawer1",
        "        drawer1 := Rectangle {\n            width: 200.0px;\n        }\n",
    );
    assert!(
        injected_drawer.contains("visible: root.drawer1_visible && root.drawer1_opened;"),
        "Drawer central injection must compose visible and opened: {injected_drawer}"
    );
    assert!(
        injected_drawer.contains("opacity: root.drawer1_enabled ? 1.0 : 0.45;"),
        "Drawer central injection must dim only on enabled: {injected_drawer}"
    );

    // Edit (`LineEdit`): natively accepts `visible`, `enabled`, `read-only`
    // without dimming via opacity.
    assert_eq!(
        slint_components::bindable_states("Edit", "LineEdit"),
        vec![
            ("visible", "visible"),
            ("enabled", "enabled"),
            ("readonly", "read-only"),
        ]
    );
    assert!(!slint_components::dims_outer_when_disabled(
        "Edit", "LineEdit"
    ));

    // CheckBox (`CheckBox`): natively accepts `visible` and `enabled`, does NOT
    // accept `read-only` (refused by Slint's CheckBox), while `synced_shared_states`
    // still derives `checked` and `readonly` directly from `runtime_state`.
    assert_eq!(
        slint_components::bindable_states("CheckBox", "CheckBox"),
        vec![("visible", "visible"), ("enabled", "enabled")]
    );
    let chk_synced = slint_components::synced_shared_states("CheckBox");
    for expected in ["visible", "enabled", "readonly", "checked"] {
        assert!(
            chk_synced.contains(&expected),
            "CheckBox synced_shared_states missing catalogue runtime_state `{expected}`: {chk_synced:?}"
        );
    }

    // Every visual Slint class in the catalogue has its synced boolean states
    // match `PropDesc::runtime_state && PropKind::Bool` (for fields on its struct).
    for desc in reg.all().filter(|d| d.supports("slint")) {
        if !slint_components::emits_slint_element(desc.class) {
            continue;
        }
        let synced = slint_components::synced_shared_states(desc.class);
        assert!(
            synced.contains(&"visible"),
            "visual Slint class `{}` missing `visible` in synced_shared_states",
            desc.class
        );
        for prop in desc
            .props
            .iter()
            .filter(|p| p.runtime_state && p.kind == PropKind::Bool)
        {
            let has_struct_field = slint_components::for_class(desc.class).is_some_and(|c| {
                c.struct_definition()
                    .contains(&format!("pub {}:", prop.key))
            });
            if has_struct_field {
                assert!(
                    synced.contains(&prop.key),
                    "visual Slint class `{}` declares runtime_state bool `{}` on struct yet synced_shared_states omitted it",
                    desc.class,
                    prop.key
                );
            }
        }
    }
}
