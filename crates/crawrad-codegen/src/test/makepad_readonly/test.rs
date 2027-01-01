//! Guard and coverage for issue #125: Makepad must **tell the widget** it is
//! read-only wherever the widget has a native read-only / inline-editor gate
//! (`TextInput::set_is_read_only`, `CrawradComboBox::set_read_only`,
//! `CrawradStringGrid::set_grid(..., !readonly)`, `CrawradDataGrid::set_read_only`),
//! refuse every mutation and change handler at the action / `handle_event` seam,
//! and NEVER conflate `readonly` with `enabled`, dimming, or opacity (#74's rule).
//!
//! # Derived from the catalogue and generated output — never a hand-written list
//!
//! 1. The set of `readonly` classes is derived from `Registry` via
//!    `PropDesc::runtime_state` on `readonly` (built-in classes plus inheriting
//!    `PriceEdit`), never hard-coded by component name.
//! 2. Which controls require widget-level `readonly` wiring is derived from the
//!    **generated `live_design!` DSL** (`<TextInput>`, `<CrawradComboBox>`,
//!    `<CrawradStringGrid>`, `<CrawradDataGrid>`), not from per-emitter greps
//!    or a hand-maintained class table.
//! 3. Every mutation and mutating event handler (`on_change`, `on_select`,
//!    widget-owned `on_click`) in `handle_actions` and `handle_event` is checked
//!    against brace-scoped `!self.form.<field>.readonly` guards, including
//!    `RadioButton` sibling exclusion.
//! 4. **The guard bites**: synthetic regressions covering every defect shape
//!    (conflating `readonly` with `enabled`, unguarded `step_date_time_input`,
//!    inline editors never told `readonly`, unguarded action/sibling mutations,
//!    and dimming/disabling on `readonly`) are fed into the exact same helpers.

use std::collections::BTreeSet;

use crate::targets::makepad::components as makepad_components;
use crate::{Gerador, GeradorMakepad};
use crawrad_ir::binding::{BindingDef, BindingMode};
use crawrad_ir::{Document, Node, Rect, Value};
use crawrad_package::manifest::Manifest;
use crawrad_registry::Registry;

#[derive(Debug, Clone)]
struct PlacedReadonly {
    class: String,
    effective_class: String,
    field: String,
    guards_own_actions: bool,
    wired_change: Option<String>,
    wired_select: Option<String>,
    wired_click: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WidgetReadonlyKind {
    TextInput,
    ComboBox,
    StringGrid,
    DataGrid,
}

fn catalog_with_extensions() -> Registry {
    let text = include_str!("../../../../../components/portadb-crawrad/manifest.json");
    let manifest: Manifest = serde_json::from_str(text).expect("valid portadb manifest");
    let mut reg = Registry::builtin();
    for comp in manifest.to_components().expect("portadb manifest converts") {
        reg.register_external(comp)
            .expect("registry accepts portadb component");
    }
    reg.register_external(crawrad_registry::sample_price_edit())
        .expect("PriceEdit registers");
    reg
}

fn wire_events(
    desc: &crawrad_registry::ComponentDesc,
    node: &mut Node,
    field: &str,
) -> (Option<String>, Option<String>, Option<String>) {
    let mut wired_change = None;
    let mut wired_select = None;
    let mut wired_click = None;
    for (ev, slot) in [
        ("on_change", &mut wired_change),
        ("on_select", &mut wired_select),
        ("on_click", &mut wired_click),
    ] {
        if desc.events.iter().any(|e| e.name == ev) {
            let handler = format!("{field}_{ev}");
            node.events.insert(ev.to_string(), handler.clone());
            *slot = Some(handler);
        }
    }
    if desc.events.iter().any(|e| e.name == "on_return") {
        node.events
            .insert("on_return".to_string(), format!("{field}_on_return"));
    }
    (wired_change, wired_select, wired_click)
}

/// Builds a form carrying EVERY Makepad-supported visual class in `reg` whose
/// `readonly` property is marked `runtime_state`, plus:
/// - a second `RadioButton` sibling in the same parent (sibling lock coverage),
/// - an editable (`style = "DropDown"`) `ComboBox` alongside the default one,
/// - a `Dataset`-bound `Grid` alongside the unbound `Grid` (with `editing = true`),
/// - design-time `readonly = true` option so DSL initial flags are checked too.
fn form_with_all_makepad_readonly_classes(
    reg: &Registry,
    design_time_readonly: bool,
) -> (Document, Vec<PlacedReadonly>) {
    let mut doc = Document::new("form_main", "Form");
    {
        let root = doc.node_mut("form_main").expect("root form");
        root.set_rect(Rect::new(0.0, 0.0, 960.0, 960.0));
        root.set_name("form_main");
        root.set_text("Makepad ReadOnly Guard");
    }

    // Connection + Dataset so a dataset-bound Grid can be placed alongside unbound ones.
    let mut conn = reg
        .instantiate("Connection", "conn1", Rect::new(8.0, 8.0, 28.0, 28.0))
        .expect("Connection instantiates");
    conn.set_name("conn1");
    conn.props
        .insert("url".to_string(), Value::Str("sqlite://guard.db".into()));
    doc.add_child("form_main", conn).expect("add conn1");

    let mut dst = reg
        .instantiate("Dataset", "dst1", Rect::new(40.0, 8.0, 28.0, 28.0))
        .expect("Dataset instantiates");
    dst.set_name("dst1");
    dst.props
        .insert("connection".to_string(), Value::Ref("conn1".into()));
    dst.props
        .insert("table".to_string(), Value::Str("clients".into()));
    doc.add_child("form_main", dst).expect("add dst1");

    let mut placed = Vec::new();
    let mut y = 44.0;

    // Derive EVERY Makepad readonly class directly from the registry.
    for desc in reg.all() {
        if desc.class == "Form"
            || !desc.visual
            || !desc.supports("makepad")
            || !desc
                .props
                .iter()
                .any(|p| p.key == "readonly" && p.runtime_state)
        {
            continue;
        }
        let id = reg.suggest_id(desc.class, |i| doc.node(i).is_some());
        let (w, h) = desc.default_size;
        let mut node = reg
            .instantiate(desc.class, id, Rect::new(12.0, y, w, h))
            .expect("readonly class instantiates");
        let field = crate::identificador(node.name()).expect("valid ident");
        if design_time_readonly {
            node.props.insert("readonly".to_string(), Value::Bool(true));
        }
        if desc.props.iter().any(|p| p.key == "editing") {
            node.props.insert("editing".to_string(), Value::Bool(true));
        }
        let (wired_change, wired_select, wired_click) = wire_events(desc, &mut node, &field);
        let effective = reg.effective_class(desc.class).to_string();
        let guards_own_actions = makepad_components::guards_own_readonly_actions(&effective);
        doc.add_child("form_main", node).expect("add child");
        placed.push(PlacedReadonly {
            class: desc.class.to_string(),
            effective_class: effective,
            field,
            guards_own_actions,
            wired_change,
            wired_select,
            wired_click,
        });
        y += h + 6.0;
    }

    // Second RadioButton sibling in the same parent to exercise sibling lock.
    let rb_desc = reg.get("RadioButton").expect("RadioButton desc");
    let mut rb2 = reg
        .instantiate("RadioButton", "rb_sibling", Rect::new(12.0, y, 120.0, 20.0))
        .expect("sibling RadioButton instantiates");
    rb2.set_name("rb_sibling");
    if design_time_readonly {
        rb2.props.insert("readonly".to_string(), Value::Bool(true));
    }
    let (wc, ws, wk) = wire_events(rb_desc, &mut rb2, "rb_sibling");
    doc.add_child("form_main", rb2)
        .expect("add sibling RadioButton");
    placed.push(PlacedReadonly {
        class: "RadioButton".to_string(),
        effective_class: "RadioButton".to_string(),
        field: "rb_sibling".to_string(),
        guards_own_actions: false,
        wired_change: wc,
        wired_select: ws,
        wired_click: wk,
    });
    y += 26.0;

    // Editable DropDown ComboBox to exercise inner TextInput + dropdown refusal.
    let cbo_desc = reg.get("ComboBox").expect("ComboBox desc");
    let mut cbo_dd = reg
        .instantiate("ComboBox", "cbo_dropdown", Rect::new(12.0, y, 145.0, 24.0))
        .expect("DropDown ComboBox instantiates");
    cbo_dd.set_name("cbo_dropdown");
    cbo_dd
        .props
        .insert("style".to_string(), Value::Enum("DropDown".into()));
    if design_time_readonly {
        cbo_dd
            .props
            .insert("readonly".to_string(), Value::Bool(true));
    }
    let (wc, ws, wk) = wire_events(cbo_desc, &mut cbo_dd, "cbo_dropdown");
    doc.add_child("form_main", cbo_dd)
        .expect("add DropDown ComboBox");
    placed.push(PlacedReadonly {
        class: "ComboBox".to_string(),
        effective_class: "ComboBox".to_string(),
        field: "cbo_dropdown".to_string(),
        guards_own_actions: false,
        wired_change: wc,
        wired_select: ws,
        wired_click: wk,
    });
    y += 30.0;

    // Bound Edit so `dst1` is an active dataset adapter, plus dataset-bound Grid.
    let edit_desc = reg.get("Edit").expect("Edit desc");
    let mut bound_edit = reg
        .instantiate("Edit", "edt_bound", Rect::new(12.0, y, 160.0, 24.0))
        .expect("bound Edit instantiates");
    bound_edit.set_name("edt_bound");
    if design_time_readonly {
        bound_edit
            .props
            .insert("readonly".to_string(), Value::Bool(true));
    }
    bound_edit.set_binding(
        "text",
        BindingDef::new("dst1", BindingMode::TwoWay).with_field("name"),
    );
    let (wc, ws, wk) = wire_events(edit_desc, &mut bound_edit, "edt_bound");
    doc.add_child("form_main", bound_edit)
        .expect("add bound Edit");
    placed.push(PlacedReadonly {
        class: "Edit".to_string(),
        effective_class: "Edit".to_string(),
        field: "edt_bound".to_string(),
        guards_own_actions: false,
        wired_change: wc,
        wired_select: ws,
        wired_click: wk,
    });
    y += 30.0;

    let grid_desc = reg.get("Grid").expect("Grid desc");
    let mut bound_grid = reg
        .instantiate("Grid", "grd_bound", Rect::new(220.0, y, 320.0, 160.0))
        .expect("bound Grid instantiates");
    bound_grid.set_name("grd_bound");
    bound_grid
        .props
        .insert("data_source".to_string(), Value::Ref("dst1".into()));
    if design_time_readonly {
        bound_grid
            .props
            .insert("readonly".to_string(), Value::Bool(true));
    }
    let (wc, ws, wk) = wire_events(grid_desc, &mut bound_grid, "grd_bound");
    doc.add_child("form_main", bound_grid)
        .expect("add bound Grid");
    let mut col = reg
        .instantiate(
            "GridColumn",
            "grd_bound_col",
            Rect::new(0.0, 0.0, 28.0, 28.0),
        )
        .expect("GridColumn instantiates");
    col.set_name("grd_bound_col");
    col.props
        .insert("field".to_string(), Value::Str("name".into()));
    col.events
        .insert("on_validate".to_string(), "grd_bound_validate".to_string());
    col.events.insert(
        "on_button_click".to_string(),
        "grd_bound_button".to_string(),
    );
    doc.add_child("grd_bound", col).expect("add GridColumn");
    placed.push(PlacedReadonly {
        class: "Grid".to_string(),
        effective_class: "Grid".to_string(),
        field: "grd_bound".to_string(),
        guards_own_actions: true,
        wired_change: wc,
        wired_select: ws,
        wired_click: wk,
    });

    doc.validate().expect("valid Makepad readonly document");
    (doc, placed)
}

fn generate_makepad_designer(doc: &Document, reg: &Registry) -> String {
    GeradorMakepad
        .gerar(doc, "guard_mp_ro", reg)
        .expect("Makepad generation succeeds")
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

/// Splits a Makepad designer into `(dsl, sync_ui, handle_actions, handle_event)`.
fn split_makepad_designer(designer: &str) -> (&str, &str, &str, &str) {
    let dsl_start = designer.find("live_design! {").unwrap_or(0);
    let sync_start = designer
        .find("pub fn sync_ui(&mut self")
        .expect("makepad sync_ui");
    let form_struct = designer[sync_start..]
        .find("pub struct FormMain")
        .map(|i| sync_start + i)
        .unwrap_or(designer.len());
    let actions_start = designer
        .find("fn handle_actions(&mut self")
        .expect("makepad handle_actions");
    let event_start = designer
        .find("fn handle_event(&mut self")
        .expect("makepad handle_event");

    let dsl = &designer[dsl_start..sync_start];
    let sync_ui = &designer[sync_start..form_struct];
    let handle_actions = &designer[actions_start..event_start];
    let handle_event = &designer[event_start..];
    (dsl, sync_ui, handle_actions, handle_event)
}

/// Discovers from the emitted `live_design!` DSL whether a placed readonly
/// control owns a `<TextInput>`, `<CrawradComboBox>`, `<CrawradStringGrid>`, or
/// `<CrawradDataGrid>` widget — derived from the DSL itself, not a class list.
fn discover_widget_readonly_kind(dsl: &str, field: &str) -> Option<(WidgetReadonlyKind, String)> {
    let direct_text = format!("{field} = <CrawradTextField>");
    let inner_text = format!("{field}_");
    let combo = format!("{field} = <CrawradComboBox>");
    let sgrid = format!("{field} = <CrawradStringGrid>");
    let dgrid = format!("{field} = <CrawradDataGrid>");

    let lines: Vec<&str> = dsl.lines().collect();
    for (idx, line) in lines.iter().enumerate() {
        let t = line.trim();
        if t.starts_with(&combo) {
            return Some((WidgetReadonlyKind::ComboBox, collect_block(&lines, idx)));
        }
        if t.starts_with(&sgrid) {
            return Some((WidgetReadonlyKind::StringGrid, collect_block(&lines, idx)));
        }
        if t.starts_with(&dgrid) {
            return Some((WidgetReadonlyKind::DataGrid, collect_block(&lines, idx)));
        }
        if t.starts_with(&direct_text)
            || (t.starts_with(&inner_text)
                && (t.contains("= <TextInput>") || t.contains("= <CrawradTextField>")))
        {
            return Some((WidgetReadonlyKind::TextInput, collect_block(&lines, idx)));
        }
    }
    None
}

fn collect_block(lines: &[&str], start: usize) -> String {
    let mut out = String::new();
    let mut depth = 0i32;
    let mut opened = false;
    for line in &lines[start..] {
        out.push_str(line);
        out.push('\n');
        depth += brace_delta(line);
        if depth > 0 {
            opened = true;
        }
        if opened && depth <= 0 {
            break;
        }
    }
    out
}

/// Checks whether `haystack` contains `needle` not followed by an identifier char.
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

/// Collects all `sync_ui` segments belonging to `field`'s `<TextInput>` sync
/// (so an earlier one-line data-binding `set_text` never hides the component's
/// own `let ti = self.ui.text_input(...)` sync block).
fn sync_segment_for_text_input(sync_ui: &str, field: &str) -> String {
    let lines: Vec<&str> = sync_ui.lines().collect();
    let needle_direct = format!("self.ui.text_input(id!({field}))");
    let needle_child = format!("self.ui.text_input(id!({field}_");
    let needle_nested = format!("self.ui.text_input(id!({field}.");

    let mut combined = String::new();
    for (idx, line) in lines.iter().enumerate() {
        let t = line.trim();
        if t.contains(&needle_direct) || t.contains(&needle_child) || t.contains(&needle_nested) {
            let mut seg = String::new();
            let mut depth = 0i32;
            for next in &lines[idx..] {
                let nt = next.trim();
                if !seg.is_empty() && depth == 0 && nt.contains(").set_visible(cx,") {
                    break;
                }
                depth += brace_delta(next);
                seg.push_str(next);
                seg.push('\n');
                if depth < 0 {
                    break;
                }
            }
            combined.push_str(&seg);
        }
    }
    combined
}

/// Rule 1 (Widget seam): every Makepad readonly control whose DSL carries a
/// `<TextInput>`, `<CrawradComboBox>`, `<CrawradStringGrid>`, or `<CrawradDataGrid>`
/// MUST tell the widget about `self.form.<field>.readonly` in `sync_ui` (and
/// set `is_read_only: true` in DSL when `design_time_readonly == true`), NEVER
/// deriving `read_only` from `.enabled`.
fn check_makepad_widget_readonly_wiring(
    designer: &str,
    placed: &[PlacedReadonly],
    design_time_readonly: bool,
) -> (usize, Vec<String>) {
    let (dsl, sync_ui, _, _) = split_makepad_designer(designer);
    let mut widget_checked = 0usize;
    let mut violations = Vec::new();

    for ctrl in placed {
        let Some((kind, widget_dsl)) = discover_widget_readonly_kind(dsl, &ctrl.field) else {
            continue;
        };
        widget_checked += 1;
        let f = &ctrl.field;

        match kind {
            WidgetReadonlyKind::TextInput => {
                let seg = sync_segment_for_text_input(sync_ui, f);
                if !seg.contains("set_is_read_only(cx,") {
                    violations.push(format!(
                        "{} ({f}): <TextInput> never calls `set_is_read_only(cx, ...)` in `sync_ui`",
                        ctrl.class
                    ));
                }
                let ro_line = seg.lines().find(|l| {
                    let t = l.trim();
                    !t.starts_with("//")
                        && (t.starts_with("let read_only =") || t.contains("set_is_read_only("))
                });
                match ro_line {
                    None => violations.push(format!(
                        "{} ({f}): missing `read_only` computation for <TextInput> in `sync_ui`",
                        ctrl.class
                    )),
                    Some(line) => {
                        if !contains_ident_access(line, &format!("self.form.{f}.readonly")) {
                            violations.push(format!(
                                "{} ({f}): <TextInput> `read_only` does not read `self.form.{f}.readonly`: `{}`",
                                ctrl.class,
                                line.trim()
                            ));
                        }
                        if line.contains(".enabled") {
                            violations.push(format!(
                                "{} ({f}): <TextInput> conflates `read_only` with `.enabled` (violates #74): `{}`",
                                ctrl.class,
                                line.trim()
                            ));
                        }
                    }
                }
                if design_time_readonly && !widget_dsl.contains("is_read_only: true") {
                    violations.push(format!(
                        "{} ({f}): design-time `readonly = true` did not emit `is_read_only: true` in <TextInput> DSL",
                        ctrl.class
                    ));
                }
            }
            WidgetReadonlyKind::ComboBox => {
                let want = format!("set_read_only(cx, self.form.{f}.readonly)");
                if !sync_ui.contains(&want) {
                    violations.push(format!(
                        "{} ({f}): <CrawradComboBox> never calls `{want}` in `sync_ui`",
                        ctrl.class
                    ));
                }
            }
            WidgetReadonlyKind::StringGrid => {
                let want = format!("!self.form.{f}.readonly");
                let set_grid_line = sync_ui
                    .lines()
                    .find(|l| l.contains(&format!("crawrad_string_grid(id!({f})).set_grid(")));
                match set_grid_line {
                    None => violations.push(format!(
                        "{} ({f}): <CrawradStringGrid> missing `set_grid(...)` in `sync_ui`",
                        ctrl.class
                    )),
                    Some(line) => {
                        if !line.contains(&want) {
                            violations.push(format!(
                                "{} ({f}): <CrawradStringGrid> `set_grid` does not gate editing with `{want}`: `{}`",
                                ctrl.class,
                                line.trim()
                            ));
                        }
                    }
                }
            }
            WidgetReadonlyKind::DataGrid => {
                let want = format!(
                    "crawrad_data_grid(&self.ui, id!({f})).set_read_only(cx, self.form.{f}.readonly)"
                );
                if !sync_ui.contains(&want) {
                    violations.push(format!(
                        "{} ({f}): <CrawradDataGrid> never calls `{want}` in `sync_ui`",
                        ctrl.class
                    ));
                }
            }
        }
    }

    (widget_checked, violations)
}

/// Rule 2 (#74 appearance rule): across `sync_ui`, `handle_actions`, and
/// `handle_event`, `readonly` must NEVER be wired into `enabled::apply`,
/// `set_enabled`, `set_disabled`, or `_dim` overlay visibility; and `enabled`
/// must NEVER be folded into `read_only` / `set_is_read_only` / `set_read_only`.
fn check_makepad_readonly_never_conflates_with_enabled(designer: &str) -> Vec<String> {
    let (_, sync_ui, handle_actions, handle_event) = split_makepad_designer(designer);
    let mut violations = Vec::new();

    for (section, body) in [
        ("sync_ui", sync_ui),
        ("handle_actions", handle_actions),
        ("handle_event", handle_event),
    ] {
        for (idx, line) in body.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            let disables_or_dims = trimmed.contains("enabled::apply(")
                || trimmed.contains("_dim)).set_visible(")
                || trimmed.contains(".set_enabled(")
                || trimmed.contains(".set_disabled(");
            if disables_or_dims && trimmed.contains(".readonly") {
                violations.push(format!(
                    "[{section}] line {}: implements `readonly` via disabling/dimming (violates #74): `{trimmed}`",
                    idx + 1
                ));
            }

            let sets_read_only = trimmed.starts_with("let read_only =")
                || trimmed.contains("set_is_read_only(")
                || trimmed.contains("set_read_only(");
            if sets_read_only && trimmed.contains(".enabled") {
                violations.push(format!(
                    "[{section}] line {}: derives `read_only` from `.enabled` (violates #74): `{trimmed}`",
                    idx + 1
                ));
            }
        }
    }

    violations
}

/// Checks whether a line mutates `self.form.<field>.<prop>` (ignoring `==`/`!=`
/// and read-only grid selection `selected`).
fn line_mutates_field(trimmed: &str, field: &str, allow_selection_write: bool) -> bool {
    let prefix = format!("self.form.{field}.");
    if trimmed.contains(&format!("&mut self.form.{field}.")) {
        return true;
    }
    let mut rest = trimmed;
    while let Some(pos) = rest.find(&prefix) {
        let after = &rest[pos + prefix.len()..];
        let prop_end = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(after.len());
        let prop = &after[..prop_end];
        let tail = after[prop_end..].trim_start();
        let is_assign = (tail.starts_with('=') && !tail.starts_with("=="))
            || tail.starts_with("+=")
            || tail.starts_with("-=");
        let is_mut_call = tail.starts_with(".set(")
            || tail.starts_with(".remove(")
            || tail.starts_with(".push(")
            || tail.starts_with(".clear(");
        if (is_assign || is_mut_call) && !(allow_selection_write && prop == "selected") {
            return true;
        }
        rest = &rest[pos + prefix.len()..];
    }
    false
}

/// Rule 3 (Action seam & `handle_event` seam):
/// - Every mutation and every `on_change` / `on_select` / widget-owned `on_click`
///   call in `handle_actions` for every readonly control sits inside a
///   `!self.form.<field>.readonly` guard.
/// - Every `self.form.<field>` mutation in `handle_event` (such as
///   `step_date_time_input`) sits inside a guard checking BOTH
///   `self.form.<field>.enabled` AND `!self.form.<field>.readonly`.
/// - Every `RadioButton` sibling in the same parent guards its action on
///   `![(self.form.<other>.checked, self.form.<other>.readonly)].contains(&(true, true))`.
fn check_makepad_action_and_event_guards(
    designer: &str,
    placed: &[PlacedReadonly],
) -> (usize, Vec<String>) {
    let (_, _, handle_actions, handle_event) = split_makepad_designer(designer);
    let mut violations = Vec::new();
    let mut guarded_mutations_checked = 0usize;

    // 1. Scan `handle_actions` per placed readonly control using brace depth.
    for ctrl in placed {
        let f = &ctrl.field;
        let ro_guard = format!("!self.form.{f}.readonly");
        let sibling_ro_guard = format!("(self.form.{f}.checked, self.form.{f}.readonly)");
        let mut depth = 0i32;
        let mut guard_depths: Vec<i32> = Vec::new();
        let mut pending_guard = false;

        for (idx, line) in handle_actions.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            let has_guard = trimmed.contains(&ro_guard) || trimmed.contains(&sibling_ro_guard);
            let next_depth = depth + brace_delta(line);
            let inside_guard = !guard_depths.is_empty() || has_guard || pending_guard;

            let mutates = line_mutates_field(trimmed, f, ctrl.guards_own_actions);
            let calls_change = ctrl
                .wired_change
                .as_deref()
                .is_some_and(|h| trimmed.contains(&format!("self.form.{h}(")));
            let calls_select = ctrl
                .wired_select
                .as_deref()
                .is_some_and(|h| trimmed.contains(&format!("self.form.{h}(")));
            // For non-Grid controls, an `on_click` called in `handle_actions`
            // is widget-owned (e.g. CheckBox/RadioButton/RadioGroup/Toggle/Chips)
            // and must not fire on a refused mutation.
            let calls_owned_click = !ctrl.guards_own_actions
                && ctrl
                    .wired_click
                    .as_deref()
                    .is_some_and(|h| trimmed.contains(&format!("self.form.{h}(")));

            let mutating_grid_hook = ctrl.guards_own_actions
                && (trimmed.contains(&format!("id!({f})).pending_check()"))
                    || trimmed.contains(&format!("id!({f})).pending_button()"))
                    || trimmed.contains(&format!("id!({f})).cell_edited(")));

            if mutates || calls_change || calls_select || calls_owned_click || mutating_grid_hook {
                guarded_mutations_checked += 1;
                if !inside_guard {
                    violations.push(format!(
                        "[handle_actions] {} ({f}) line {}: unguarded mutation/handler outside `{ro_guard}`: `{trimmed}`",
                        ctrl.class,
                        idx + 1
                    ));
                }
            }

            if (has_guard || pending_guard) && next_depth > depth {
                guard_depths.push(depth);
                pending_guard = false;
            } else if has_guard && next_depth == depth && !trimmed.ends_with(';') {
                pending_guard = true;
            } else if trimmed.ends_with(';') || trimmed.starts_with('}') {
                pending_guard = false;
            }
            depth = next_depth;
            while guard_depths.last().is_some_and(|&d| depth <= d) {
                guard_depths.pop();
            }
        }
    }

    // 2. Scan `handle_event` for ANY mutation of a readonly control's state
    //    (e.g. `step_date_time_input(&mut self.form.dtp.date_time, ...)`).
    for ctrl in placed {
        let f = &ctrl.field;
        let ro_guard = format!("!self.form.{f}.readonly");
        let en_guard = format!("self.form.{f}.enabled");
        let mut depth = 0i32;
        let mut ro_depths: Vec<i32> = Vec::new();
        let mut en_depths: Vec<i32> = Vec::new();
        let mut cond_has_ro = false;
        let mut cond_has_en = false;
        let mut in_if_header = false;

        for (idx, line) in handle_event.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            if trimmed.starts_with("if ") {
                in_if_header = true;
                cond_has_ro = false;
                cond_has_en = false;
            }
            if in_if_header {
                if trimmed.contains(&ro_guard) {
                    cond_has_ro = true;
                }
                if trimmed.contains(&en_guard) {
                    cond_has_en = true;
                }
            }

            let next_depth = depth + brace_delta(line);
            let inside_ro = !ro_depths.is_empty() || cond_has_ro;
            let inside_en = !en_depths.is_empty() || cond_has_en;

            let mutates = line_mutates_field(trimmed, f, false);
            let calls_change = ctrl
                .wired_change
                .as_deref()
                .is_some_and(|h| trimmed.contains(&format!("self.form.{h}(")));

            if mutates || calls_change {
                guarded_mutations_checked += 1;
                if !inside_ro {
                    violations.push(format!(
                        "[handle_event] {} ({f}) line {}: mutates or fires change outside `{ro_guard}`: `{trimmed}`",
                        ctrl.class,
                        idx + 1
                    ));
                }
                if !inside_en {
                    violations.push(format!(
                        "[handle_event] {} ({f}) line {}: mutates or fires change outside `{en_guard}`: `{trimmed}`",
                        ctrl.class,
                        idx + 1
                    ));
                }
            }

            if next_depth > depth && in_if_header {
                if cond_has_ro {
                    ro_depths.push(depth);
                }
                if cond_has_en {
                    en_depths.push(depth);
                }
                in_if_header = false;
                cond_has_ro = false;
                cond_has_en = false;
            } else if trimmed.ends_with(';') {
                in_if_header = false;
                cond_has_ro = false;
                cond_has_en = false;
            }

            depth = next_depth;
            while ro_depths.last().is_some_and(|&d| depth <= d) {
                ro_depths.pop();
            }
            while en_depths.last().is_some_and(|&d| depth <= d) {
                en_depths.pop();
            }
        }
    }

    // 3. RadioButton sibling lock: whenever two RadioButtons exist in `placed`
    //    (same parent), each one's `handle_actions` entry must lock against a
    //    checked readonly sibling.
    let radios: Vec<&PlacedReadonly> = placed
        .iter()
        .filter(|c| c.effective_class == "RadioButton")
        .collect();
    if radios.len() >= 2 {
        for r in &radios {
            let other_locks: Vec<String> = radios
                .iter()
                .filter(|o| o.field != r.field)
                .map(|o| {
                    format!(
                        "(self.form.{}.checked, self.form.{}.readonly)",
                        o.field, o.field
                    )
                })
                .collect();
            let line = handle_actions.lines().find(|l| {
                l.contains(&format!(
                    "self.ui.radio_button(id!({})).widget_uid()",
                    r.field
                ))
            });
            match line {
                None => violations.push(format!(
                    "[handle_actions] RadioButton ({}): missing action dispatch line",
                    r.field
                )),
                Some(l) => {
                    for lock in &other_locks {
                        if !l.contains(lock) {
                            violations.push(format!(
                                "[handle_actions] RadioButton ({}): missing sibling readonly lock `{lock}`: `{}`",
                                r.field,
                                l.trim()
                            ));
                        }
                    }
                }
            }
        }
    }

    (guarded_mutations_checked, violations)
}

/// **Guard 1**: every Makepad `readonly` class in the catalogue (plus inheriting
/// `PriceEdit`, sibling `RadioButton`, editable `DropDown` `ComboBox`, and
/// dataset-bound `Grid`) refuses edits at its widget seam (derived from the
/// emitted DSL) and at its action / `handle_event` seam, without ever deriving
/// `readonly` from `enabled` or implementing `readonly` via disabling/dimming.
#[test]
fn every_makepad_readonly_class_refuses_input_without_conflating_with_enabled() {
    let reg = catalog_with_extensions();
    for design_time_readonly in [false, true] {
        let (doc, placed) = form_with_all_makepad_readonly_classes(&reg, design_time_readonly);
        let distinct_classes: BTreeSet<&str> = placed.iter().map(|c| c.class.as_str()).collect();
        assert!(
            distinct_classes.len() >= 17,
            "expected >= 17 Makepad readonly classes (16 built-ins + PriceEdit), got {}: {distinct_classes:?}",
            distinct_classes.len()
        );

        let designer = generate_makepad_designer(&doc, &reg);

        let (widget_checked, widget_violations) =
            check_makepad_widget_readonly_wiring(&designer, &placed, design_time_readonly);
        // Edit (2) + MaskEdit + Memo + DateTimePicker + SpinEdit + PriceEdit
        // + ComboBox (2) + Grid (2) = 11 widget-level readonly controls.
        assert!(
            widget_checked >= 11,
            "guard discovered only {widget_checked} widget-level readonly controls in DSL — check scanner"
        );
        assert!(
            widget_violations.is_empty(),
            "Makepad widget-level readonly wiring failed (design_time_readonly={design_time_readonly}):\n  {}",
            widget_violations.join("\n  ")
        );

        let conflation_violations = check_makepad_readonly_never_conflates_with_enabled(&designer);
        assert!(
            conflation_violations.is_empty(),
            "Makepad readonly conflated with enabled/dimming (violates #74):\n  {}",
            conflation_violations.join("\n  ")
        );

        let (checked_muts, action_violations) =
            check_makepad_action_and_event_guards(&designer, &placed);
        assert!(
            checked_muts >= 40,
            "guard checked only {checked_muts} action/event mutations — check scanner"
        );
        assert!(
            action_violations.is_empty(),
            "Makepad action/handle_event readonly guard failed:\n  {}",
            action_violations.join("\n  ")
        );
    }
}

/// **Guard 2 (Dataset-bound Grid & SpinEdit focus release)**:
/// - A Makepad Grid bound to a dataset in Browse derives its effective `readonly`
///   from `declared_readonly || !takes_rows()` and pushes it to `CrawradDataGrid::set_read_only`,
///   never disabling via `.enabled`.
/// - `SpinEdit` and inheriting `PriceEdit` address their inner `<field>_edit`
///   `TextInput` in `crawrad_tab` so `release_disabled` takes keyboard focus back
///   when `enabled == false` without needing to fold `!enabled` into `is_read_only`.
#[test]
fn makepad_bound_grid_follows_dataset_and_spin_edit_releases_inner_text_focus() {
    let reg = catalog_with_extensions();
    let (doc, placed) = form_with_all_makepad_readonly_classes(&reg, false);
    let designer = generate_makepad_designer(&doc, &reg);

    assert!(
        designer.contains(
            "self.form.grd_bound.readonly = self.grd_bound_declared_readonly || !self.dst1_adapter.as_ref().is_some_and(|adapter| adapter.takes_rows(self.form.dst1.auto_edit));"
        ),
        "Makepad bound Grid must derive effective readonly from declared || !takes_rows()"
    );
    assert!(
        designer.contains(
            "crawrad_runtime_makepad::CrawradDataGridWidgetRefExt::crawrad_data_grid(&self.ui, id!(grd_bound)).set_read_only(cx, self.form.grd_bound.readonly);"
        ),
        "Makepad bound Grid must forward effective readonly to CrawradDataGrid::set_read_only"
    );

    // Every SpinEdit (including inheriting PriceEdit) and DateTimePicker must
    // register its inner `<field>_edit` TextInput in `crawrad_tab` so
    // `release_disabled` takes keyboard focus back when `enabled == false`
    // without folding `!enabled` into `is_read_only`.
    let tab_start = designer.find("let crawrad_tab = [").expect("crawrad_tab");
    let tab_end = tab_start + designer[tab_start..].find("];").expect("crawrad_tab end");
    let tab_slice = &designer[tab_start..tab_end];
    let inner_text_controls: Vec<&PlacedReadonly> = placed
        .iter()
        .filter(|c| c.effective_class == "SpinEdit" || c.effective_class == "DateTimePicker")
        .collect();
    assert!(
        inner_text_controls.len() >= 3,
        "expected SpinEdit + PriceEdit + DateTimePicker in placed controls, found {inner_text_controls:?}"
    );
    for ctrl in inner_text_controls {
        let needle = format!("self.ui.widget(id!({}_edit))", ctrl.field);
        assert!(
            tab_slice.contains(&needle),
            "{} ({}) must expose `{needle}` in crawrad_tab so `release_disabled` drops focus when disabled:\n{tab_slice}",
            ctrl.class,
            ctrl.field
        );
    }
}

/// **Guard 3 ("the guard bites")**: synthetic broken Makepad designers for every
/// regression class from #125 and #74 are fed into the exact guard helpers and
/// every single one must be caught.
#[test]
fn the_guard_catches_every_makepad_readonly_regression() {
    let sample_placed = vec![
        PlacedReadonly {
            class: "DateTimePicker".to_string(),
            effective_class: "DateTimePicker".to_string(),
            field: "dtp1".to_string(),
            guards_own_actions: false,
            wired_change: Some("dtp1_on_change".to_string()),
            wired_select: None,
            wired_click: None,
        },
        PlacedReadonly {
            class: "SpinEdit".to_string(),
            effective_class: "SpinEdit".to_string(),
            field: "spn1".to_string(),
            guards_own_actions: false,
            wired_change: Some("spn1_on_change".to_string()),
            wired_select: None,
            wired_click: None,
        },
        PlacedReadonly {
            class: "ComboBox".to_string(),
            effective_class: "ComboBox".to_string(),
            field: "cbo1".to_string(),
            guards_own_actions: false,
            wired_change: Some("cbo1_on_change".to_string()),
            wired_select: Some("cbo1_on_select".to_string()),
            wired_click: None,
        },
        PlacedReadonly {
            class: "Grid".to_string(),
            effective_class: "Grid".to_string(),
            field: "grd1".to_string(),
            guards_own_actions: true,
            wired_change: None,
            wired_select: None,
            wired_click: None,
        },
        PlacedReadonly {
            class: "Grid".to_string(),
            effective_class: "Grid".to_string(),
            field: "grd_bound".to_string(),
            guards_own_actions: true,
            wired_change: None,
            wired_select: None,
            wired_click: None,
        },
        PlacedReadonly {
            class: "RadioButton".to_string(),
            effective_class: "RadioButton".to_string(),
            field: "rb1".to_string(),
            guards_own_actions: false,
            wired_change: Some("rb1_on_change".to_string()),
            wired_select: None,
            wired_click: Some("rb1_on_click".to_string()),
        },
        PlacedReadonly {
            class: "RadioButton".to_string(),
            effective_class: "RadioButton".to_string(),
            field: "rb2".to_string(),
            guards_own_actions: false,
            wired_change: Some("rb2_on_change".to_string()),
            wired_select: None,
            wired_click: Some("rb2_on_click".to_string()),
        },
    ];

    // Broken designer reproducing EVERY #125 defect at once:
    // - DateTimePicker conflates read_only with !enabled and leaves step_date_time_input unguarded
    // - SpinEdit conflates read_only with !editor_enabled || !enabled
    // - ComboBox omits set_read_only
    // - Unbound Grid omits && !readonly in set_grid
    // - Bound Grid omits set_read_only
    // - RadioButton omits sibling readonly lock and drops !readonly on rb1
    // - Dim overlay / enabled::apply illegally touches .readonly
    let broken = "\
        live_design! {\n\
            dtp1 = <View> {\n\
                dtp1_edit = <CrawradTextField> { text: \"01/01/2000\" }\n\
            }\n\
            spn1 = <View> {\n\
                spn1_edit = <CrawradTextField> { empty_text: \"\" }\n\
            }\n\
            cbo1 = <CrawradComboBox> {}\n\
            grd1 = <CrawradStringGrid> {}\n\
            grd_bound = <CrawradDataGrid> {}\n\
        }\n\
        pub fn sync_ui(&mut self, cx: &mut Cx) {\n\
            {\n\
                let ti = self.ui.text_input(id!(dtp1_edit));\n\
                let read_only = !self.form.dtp1.enabled;\n\
                if ti.is_read_only() != read_only { ti.set_is_read_only(cx, read_only); }\n\
            }\n\
            {\n\
                let ti = self.ui.text_input(id!(spn1_edit));\n\
                let read_only = !self.form.spn1.editor_enabled || !self.form.spn1.enabled;\n\
                if ti.is_read_only() != read_only { ti.set_is_read_only(cx, read_only); }\n\
            }\n\
            {\n\
                let combo_box = self.ui.crawrad_combo_box(id!(cbo1));\n\
                combo_box.set_editable(cx, self.form.cbo1.style == \"DropDown\");\n\
            }\n\
            self.ui.crawrad_string_grid(id!(grd1)).set_grid(cx, layout, &self.form.grd1.cells, true, self.form.grd1.editing);\n\
            crawrad_runtime_makepad::enabled::apply(cx, &self.ui, id!(cbo1), self.form.cbo1.enabled && !self.form.cbo1.readonly);\n\
            self.ui.widget(id!(dtp1_dim)).set_visible(cx, self.form.dtp1.visible && (!self.form.dtp1.enabled || self.form.dtp1.readonly));\n\
        }\n\
        pub struct FormMain {}\n\
        fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {\n\
            if self.form.rb1.enabled && let RadioButtonAction::Clicked = actions.find_widget_action_cast(self.ui.radio_button(id!(rb1)).widget_uid()) {\n\
                self.form.rb1.checked = true;\n\
                self.form.rb1_on_click();\n\
            }\n\
            if self.form.rb2.enabled && !self.form.rb2.readonly && let RadioButtonAction::Clicked = actions.find_widget_action_cast(self.ui.radio_button(id!(rb2)).widget_uid()) {\n\
                if self.form.rb1.checked { self.form.rb1.checked = false; self.form.rb1_on_change(); }\n\
                self.form.rb2.checked = true;\n\
            }\n\
        }\n\
        fn handle_event(&mut self, cx: &mut Cx, event: &Event) {\n\
            if crawrad_runtime_makepad::edit::step_date_time_input(cx, &self.ui.text_input(id!(dtp1_edit)), event, &self.form.dtp1.kind, &mut self.form.dtp1.date_time, &self.form.dtp1.min_date, &self.form.dtp1.max_date) {\n\
                self.form.dtp1.shown = String::new();\n\
                self.form.dtp1_on_change();\n\
            }\n\
        }\n";

    let (checked, widget_hits) = check_makepad_widget_readonly_wiring(broken, &sample_placed, true);
    assert_eq!(checked, 5);
    assert!(
        widget_hits
            .iter()
            .any(|h| h.contains("dtp1") && h.contains("self.form.dtp1.readonly")),
        "must catch DateTimePicker ignoring .readonly: {widget_hits:?}"
    );
    assert!(
        widget_hits
            .iter()
            .any(|h| h.contains("spn1") && h.contains("conflates")),
        "must catch SpinEdit conflating read_only with .enabled: {widget_hits:?}"
    );
    assert!(
        widget_hits
            .iter()
            .any(|h| h.contains("cbo1") && h.contains("set_read_only")),
        "must catch ComboBox missing set_read_only: {widget_hits:?}"
    );
    assert!(
        widget_hits
            .iter()
            .any(|h| h.contains("grd1") && h.contains("set_grid")),
        "must catch unbound Grid missing !readonly in set_grid: {widget_hits:?}"
    );
    assert!(
        widget_hits
            .iter()
            .any(|h| h.contains("grd_bound") && h.contains("set_read_only")),
        "must catch bound Grid missing set_read_only: {widget_hits:?}"
    );

    let conflation_hits = check_makepad_readonly_never_conflates_with_enabled(broken);
    assert!(
        conflation_hits.len() >= 4,
        "must catch enabled::apply, _dim overlay, dtp1 read_only, and spn1 read_only conflations: {conflation_hits:?}"
    );

    let (_, action_hits) = check_makepad_action_and_event_guards(broken, &sample_placed);
    assert!(
        action_hits.iter().any(|h| h.contains("[handle_event]")
            && h.contains("dtp1")
            && h.contains("!self.form.dtp1.readonly")),
        "must catch unguarded step_date_time_input missing !readonly: {action_hits:?}"
    );
    assert!(
        action_hits.iter().any(|h| h.contains("[handle_event]")
            && h.contains("dtp1")
            && h.contains("self.form.dtp1.enabled")),
        "must catch unguarded step_date_time_input missing enabled: {action_hits:?}"
    );
    assert!(
        action_hits
            .iter()
            .any(|h| h.contains("rb1") && h.contains("unguarded mutation")),
        "must catch unguarded rb1 action mutation/click: {action_hits:?}"
    );
    assert!(
        action_hits
            .iter()
            .any(|h| h.contains("RadioButton (rb2)") && h.contains("sibling readonly lock")),
        "must catch missing RadioButton sibling readonly lock: {action_hits:?}"
    );
}
