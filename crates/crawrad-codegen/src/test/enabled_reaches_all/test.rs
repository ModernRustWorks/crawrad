//! Guard and coverage for issue #40 (`enabled` reaches every interactive
//! component in Slint and egui) — phrased generally as **"every bindable model
//! property reaches the markup"** for Slint so future properties of the same
//! family (such as `Drawer.opened`, #128) plug into the exact same sweep.
//!
//! # Why this guard exists
//!
//! Each component emitter was written correctly for itself and simply never
//! asked whether it had covered the model's shared properties. Measuring by
//! grepping per-file emitters also lied: Slint's `Button`/`BitBtn`/`SpeedButton`/
//! `LinkLabel` receive `enabled:` from central injection (`TAKES_ENABLED` in
//! `targets/slint/components/mod.rs`), and egui's `MaskEdit` delegates to
//! `edit::emit_text_box`.
//!
//! This guard therefore measures the **generated designer output** across the
//! entire built-in catalogue (`Registry::builtin()`), both top-level and nested
//! inside containers, and checks:
//!
//! 1. **Slint — every bindable model property reaches the markup and `sync_ui`**:
//!    for every visual class and every property in [`SLINT_BINDABLE_MODEL_PROPS`],
//!    the window declares the root `in-out property`, `sync_ui` pushes it, and
//!    the `.slint` element tree reads `root.<field>_<prop>` (never silently
//!    dropped or baked as a design-time literal).
//! 2. **Slint — zero unguarded interactive elements or callbacks**: every
//!    emitted `TouchArea`, `TextInput`, and `CheckBox` in the `.slint` tree
//!    binds `enabled: root.<field>_enabled;` (never omits it or bakes a literal
//!    `enabled: true/false`), and every `window.on_<field>_*` / `slint::Timer`
//!    callback for a component declaring `enabled` checks `f.form.<field>.enabled`.
//! 3. **egui — every interactive component and popup trigger gates on `enabled`**:
//!    every component declaring `enabled` gates its widgets/interactions on
//!    `self.<field>.enabled`, zero active `ui.interact(..., Sense::click()/drag())`
//!    calls sit outside an `enabled` guard, `MaskEdit` wraps its box in
//!    `add_enabled_ui`, `MenuItem`s use `add_enabled`/`add_enabled_ui`, and
//!    `popup_trigger` checks `self.<control>.visible && self.<control>.enabled`.
//! 4. **Self-tests ("the guard bites")**: synthetic broken snippets — including
//!    a baked-literal `opened` property shaped like #128 — are fed into the
//!    exact same helpers to prove every check actually fails on regressions.

use crate::targets::slint::{GeradorSlint, components as slint_components};
use crate::{Gerador, GeradorRxp};
use crawrad_ir::{Document, Node, Rect, Value};
use crawrad_registry::{ComponentDesc, Registry};

/// How a bindable model property must appear in generated Slint output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SlintReach {
    /// Must declare `in-out property <bool> <field>_<suffix>:`, push
    /// `window.set_<field>_<suffix>(`, AND appear as `root.<field>_<suffix>`
    /// inside the `.slint` element tree.
    InMarkup,
    /// Must declare the root property and push it in `sync_ui`, AND either
    /// appear in the `.slint` element tree OR guard a Rust callback with
    /// `f.form.<field>.<model_prop>` (for properties such as `readonly`, where
    /// most Slint std-widgets have no native `read-only` property).
    InMarkupOrCallback,
}

/// Model properties bound from the Rust state struct into Slint at runtime.
///
/// Adding a new bindable property of this family (for example `opened` on
/// `Drawer`, #128) is a single row here:
/// `BindableProperty { model_prop: "opened", slint_suffix: "opened", reach: SlintReach::InMarkup }`.
#[derive(Debug, Clone, Copy)]
struct BindableProperty {
    model_prop: &'static str,
    slint_suffix: &'static str,
    reach: SlintReach,
}

const SLINT_BINDABLE_MODEL_PROPS: &[BindableProperty] = &[
    BindableProperty {
        model_prop: "visible",
        slint_suffix: "visible",
        reach: SlintReach::InMarkup,
    },
    BindableProperty {
        model_prop: "enabled",
        slint_suffix: "enabled",
        reach: SlintReach::InMarkup,
    },
    BindableProperty {
        model_prop: "readonly",
        slint_suffix: "readonly",
        reach: SlintReach::InMarkupOrCallback,
    },
];

/// Passive components excluded from interactive-only checks by issue #40.
///
/// Note: in Slint, passive visual components STILL receive `visible` and
/// `enabled` (`opacity` / native `GroupBox.enabled`) via central injection, so
/// the bindable-property sweep covers them too. In egui, passive components
/// still read `.enabled` to dim; this list only clarifies which classes are
/// display/container surfaces versus interactive controls.
const PASSIVE_CLASSES: &[&str] = &[
    "Badge",
    "Bevel",
    "Card",
    "GroupBox",
    "Image",
    "Label",
    "PaintBox",
    "Panel",
    "ProgressBar",
    "ScrollBox",
    "Shape",
    "StatusBar",
    "TabSheet",
];

#[derive(Debug, Clone)]
struct PlacedControl {
    class: String,
    field: String,
    has_enabled: bool,
    visual: bool,
    has_timer: bool,
    is_page_item: bool,
    is_menu_item: bool,
    model_props: Vec<String>,
}

fn placed_from_desc(desc: &ComponentDesc, field: String) -> PlacedControl {
    PlacedControl {
        class: desc.class.to_string(),
        field,
        has_enabled: desc.props.iter().any(|p| p.key == "enabled"),
        visual: desc.visual,
        has_timer: desc.events.iter().any(|e| e.name == "on_timer"),
        is_page_item: desc.visual && desc.palette.is_empty(),
        is_menu_item: !desc.visual
            && desc.props.iter().any(|p| p.key == "shortcut")
            && desc.events.iter().any(|e| e.name == "on_click"),
        model_props: desc.props.iter().map(|p| p.key.to_string()).collect(),
    }
}

fn wire_sample_events_and_items(desc: &ComponentDesc, node: &mut Node, field: &str) {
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
        node.props.insert(
            "items".to_string(),
            Value::List(vec![
                Value::Str("Alpha".to_string()),
                Value::Str("Beta".to_string()),
            ]),
        );
    }
    if desc.props.iter().any(|p| p.key == "removable") {
        node.props
            .insert("removable".to_string(), Value::Bool(true));
    }
    if desc.props.iter().any(|p| p.key == "opened") {
        node.props.insert("opened".to_string(), Value::Bool(true));
    }
}

fn first_node_id_of_class(doc: &Document, wanted: &str) -> Option<String> {
    doc.nodes
        .values()
        .find(|n| n.class == wanted)
        .map(|n| n.id.clone())
}

/// Builds a form carrying every built-in component for `target`, with wired
/// events, populated items, menus with submenus, a `PopupMenu` attached to a
/// control, and nested interactive controls inside containers (`Panel`,
/// `GroupBox`, `ToolBar`, `PageControl`/`TabSheet`).
fn form_with_all_components(target: &str) -> (Document, Vec<PlacedControl>) {
    let reg = Registry::builtin();
    let mut doc = Document::new("form_main", "Form");
    {
        let root = doc.node_mut("form_main").expect("root form");
        root.set_rect(Rect::new(0.0, 0.0, 960.0, 720.0));
        root.set_name("form_main");
        root.set_text("Enabled Guard Form");
    }

    let mut placed = Vec::new();
    let mut y = 8.0;
    let mut descs: Vec<&ComponentDesc> = reg.all().collect();
    // Place collection owners before collection items.
    descs.sort_by_key(|d| reg.all().any(|o| o.item_class() == Some(d.class)));

    for desc in descs {
        // Skip the root form and off-palette visual page items (`TabSheet`),
        // which are attached explicitly to their owning page control below.
        if (desc.visual && desc.palette.is_empty()) || !desc.supports(target) {
            continue;
        }
        let id = reg.suggest_id(desc.class, |i| doc.node(i).is_some());
        let (w, h) = desc.default_size;
        let mut node = reg
            .instantiate(desc.class, id, Rect::new(8.0, y, w, h))
            .expect("catalogue instantiates class");
        let field = crate::identificador(node.name()).expect("valid ident");
        wire_sample_events_and_items(desc, &mut node, &field);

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

    // Populate menu items inside every menu container (PopupMenu + MainMenu submenu)
    // and attach the popup menu to a visual control.
    let menu_item_desc = reg.get("MenuItem").expect("MenuItem desc");
    let menu_owners: Vec<String> = doc
        .nodes
        .values()
        .filter(|n| {
            let is_popup_menu = reg
                .get(&n.class)
                .is_some_and(|d| d.events.iter().any(|e| e.name == "on_popup"));
            let is_top_menu_item = n.class == menu_item_desc.class
                && doc.parent_of(&n.id).is_some_and(|p| {
                    doc.node(p)
                        .and_then(|pn| reg.get(&pn.class))
                        .is_some_and(|pd| {
                            pd.item_class() == Some(menu_item_desc.class)
                                && !pd.events.iter().any(|e| e.name == "on_popup")
                        })
                });
            is_popup_menu || is_top_menu_item
        })
        .map(|n| n.id.clone())
        .collect();
    for owner in menu_owners {
        let id = reg.suggest_id(menu_item_desc.class, |i| doc.node(i).is_some());
        let mut item = reg
            .instantiate(menu_item_desc.class, id, Rect::new(0.0, 0.0, 28.0, 28.0))
            .expect("instantiate MenuItem");
        let field = crate::identificador(item.name()).expect("valid ident");
        wire_sample_events_and_items(menu_item_desc, &mut item, &field);
        doc.add_child(&owner, item).expect("add menu item");
        placed.push(placed_from_desc(menu_item_desc, field));
    }

    if let (Some(pop_id), Some(host_id)) = (
        doc.nodes
            .values()
            .find(|n| {
                reg.get(&n.class)
                    .is_some_and(|d| d.events.iter().any(|e| e.name == "on_popup"))
            })
            .map(|n| n.id.clone()),
        doc.nodes
            .values()
            .find(|n| {
                reg.get(&n.class)
                    .is_some_and(|d| d.visual && d.props.iter().any(|p| p.key == "popup_menu"))
            })
            .map(|n| n.id.clone()),
    ) {
        doc.node_mut(&host_id)
            .expect("host node")
            .props
            .insert("popup_menu".to_string(), Value::Ref(pop_id));
    }

    // Add nested interactive controls inside containers so container child
    // injection (`emit_children` in Slint, wrapper containers in egui) is covered.
    let container_children = [
        ("ToolBar", "SpeedButton", "nested_tbr_sbtn"),
        ("Panel", "Button", "nested_pnl_btn"),
        ("GroupBox", "RadioButton", "nested_grp_rb"),
    ];
    for (parent_class, child_class, child_name) in container_children {
        if let Some(parent_id) = first_node_id_of_class(&doc, parent_class) {
            let desc = reg.get(child_class).expect("child desc");
            let mut child = reg
                .instantiate(child_class, child_name, Rect::new(4.0, 4.0, 80.0, 24.0))
                .expect("instantiate nested child");
            child.set_name(child_name);
            wire_sample_events_and_items(desc, &mut child, child_name);
            doc.add_child(&parent_id, child).expect("add nested child");
            placed.push(placed_from_desc(desc, child_name.to_string()));
        }
    }

    // Add a TabSheet inside PageControl with a nested Edit inside it.
    if let Some(pgc_id) = doc
        .nodes
        .values()
        .find(|n| {
            reg.get(&n.class)
                .is_some_and(|d| d.props.iter().any(|p| p.key == "active_page"))
        })
        .map(|n| n.id.clone())
    {
        let tab_desc = reg.get("TabSheet").expect("TabSheet desc");
        let mut tab = reg
            .instantiate("TabSheet", "tab_guard", Rect::new(0.0, 24.0, 200.0, 120.0))
            .expect("instantiate TabSheet");
        tab.set_name("tab_guard");
        doc.add_child(&pgc_id, tab).expect("add TabSheet");
        placed.push(placed_from_desc(tab_desc, "tab_guard".to_string()));

        let edit_desc = reg.get("Edit").expect("Edit desc");
        let mut edit = reg
            .instantiate("Edit", "nested_tab_edit", Rect::new(8.0, 8.0, 120.0, 24.0))
            .expect("instantiate nested Edit");
        edit.set_name("nested_tab_edit");
        wire_sample_events_and_items(edit_desc, &mut edit, "nested_tab_edit");
        doc.add_child("tab_guard", edit).expect("add nested Edit");
        placed.push(placed_from_desc(edit_desc, "nested_tab_edit".to_string()));
    }

    doc.validate().expect("valid guard document");
    (doc, placed)
}

fn generate_designer(generator: impl Gerador, doc: &Document) -> String {
    generator
        .gerar(doc, "guard_app", &Registry::builtin())
        .expect("generation succeeds")
        .into_iter()
        .find(|f| f.caminho.to_string_lossy().ends_with("designer.rs"))
        .expect("designer file")
        .conteudo
}

/// Splits a Slint designer file into:
/// `(slint_header, slint_element_tree, sync_ui_body, app_main_body)`.
fn split_slint_designer(designer: &str) -> (&str, &str, &str, &str) {
    let slint_start = designer
        .find("export component ")
        .expect("slint window component");
    let sync_start = designer.find("fn sync_ui(").expect("slint sync_ui");
    let app_start = designer.find("pub fn app_main()").expect("slint app_main");
    // Walk braces from `export component ...Window {` to its matching `}` so
    // the Rust component structs that follow `slint::slint! { ... }` are never
    // scanned as Slint markup.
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

/// Checks that every bindable model property declared on each visual Slint
/// component reaches the root window, `sync_ui`, and the `.slint` element tree
/// (or callback when [`SlintReach::InMarkupOrCallback`]).
fn missing_bindable_properties_in_slint(
    designer: &str,
    placed: &[PlacedControl],
    props: &[BindableProperty],
) -> Vec<String> {
    let (slint_header, slint_tree, sync_body, app_body) = split_slint_designer(designer);
    let mut violations = Vec::new();

    for ctrl in placed {
        if !slint_components::emits_slint_element(&ctrl.class) {
            continue;
        }
        for spec in props {
            if !ctrl.model_props.iter().any(|p| p == spec.model_prop) {
                continue;
            }
            // Some widgets fold `readonly || !editor_enabled` into `<field>_read_only`
            // alongside the shared `<field>_readonly` property.
            let root_prop = format!("{}_{}", ctrl.field, spec.slint_suffix);
            let alt_root_prop =
                (spec.model_prop == "readonly").then(|| format!("{}_read_only", ctrl.field));

            let declared = slint_header.contains(&format!("in-out property <bool> {root_prop}:"))
                || alt_root_prop.as_ref().is_some_and(|alt| {
                    slint_header.contains(&format!("in-out property <bool> {alt}:"))
                });
            if !declared {
                violations.push(format!(
                    "{} ({}): missing root `in-out property <bool> {root_prop}`",
                    ctrl.class, ctrl.field
                ));
            }

            let pushed = sync_body.contains(&format!("window.set_{root_prop}("))
                || alt_root_prop
                    .as_ref()
                    .is_some_and(|alt| sync_body.contains(&format!("window.set_{alt}(")));
            if !pushed {
                violations.push(format!(
                    "{} ({}): missing `window.set_{root_prop}(...)` in `sync_ui`",
                    ctrl.class, ctrl.field
                ));
            }

            let in_markup = slint_tree.contains(&format!("root.{root_prop}"))
                || alt_root_prop
                    .as_ref()
                    .is_some_and(|alt| slint_tree.contains(&format!("root.{alt}")));
            let in_callback =
                app_body.contains(&format!("f.form.{}.{}", ctrl.field, spec.model_prop));

            let reached = match spec.reach {
                SlintReach::InMarkup => in_markup,
                SlintReach::InMarkupOrCallback => in_markup || in_callback,
            };
            if !reached {
                violations.push(format!(
                    "{} ({}): bindable model property `{}` never reaches `.slint` markup (`root.{root_prop}`)",
                    ctrl.class, ctrl.field, spec.model_prop
                ));
            }
        }
    }
    violations
}

/// Advances brace depth over one Slint/Rust line while ignoring braces inside
/// string literals.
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

/// Scans every `TouchArea { ... }`, `TextInput { ... }`, and `CheckBox { ... }`
/// block in `.slint` markup and reports any that omits `enabled: root.*_enabled;`
/// or bakes a literal `enabled: true;` / `enabled: false;`.
///
/// Returns `(total_blocks_inspected, violations)`.
fn unguarded_slint_interactive_elements(slint_tree: &str) -> (usize, Vec<String>) {
    let lines: Vec<&str> = slint_tree.lines().collect();
    let mut inspected = 0usize;
    let mut violations = Vec::new();

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        let is_interactive_open = trimmed.ends_with("TouchArea {")
            || trimmed.ends_with("TextInput {")
            || trimmed.ends_with("CheckBox {");
        if !is_interactive_open {
            continue;
        }
        inspected += 1;

        let mut depth = brace_delta(line);
        let mut has_root_enabled = false;
        let mut baked_literal = None;

        for inner in lines.iter().skip(idx + 1) {
            let t = inner.trim();
            if depth == 1
                && let Some(rest) = t.strip_prefix("enabled:")
            {
                let expr = rest.trim().trim_end_matches(';').trim();
                if expr.starts_with("root.") && expr.ends_with("_enabled") {
                    has_root_enabled = true;
                } else if expr == "true" || expr == "false" {
                    baked_literal = Some(t.to_string());
                }
            }
            depth += brace_delta(inner);
            if depth <= 0 {
                break;
            }
        }

        if let Some(lit) = baked_literal {
            violations.push(format!(
                "line {}: `{trimmed}` bakes design-time literal `{lit}` instead of `root.<field>_enabled`",
                idx + 1
            ));
        } else if !has_root_enabled {
            violations.push(format!(
                "line {}: `{trimmed}` has no `enabled: root.<field>_enabled;` binding",
                idx + 1
            ));
        }
    }

    (inspected, violations)
}

/// Scans every `window.on_<field>_<event>(...) { ... }` callback and every
/// `slint::Timer` callback in `app_main()` and asserts that each callback whose
/// owning component declares `enabled` checks `f.form.<field>.enabled`.
///
/// Returns `(total_callbacks_inspected, violations)`.
fn unguarded_slint_callbacks(app_body: &str, enabled_fields: &[String]) -> (usize, Vec<String>) {
    let lines: Vec<&str> = app_body.lines().collect();
    let mut inspected = 0usize;
    let mut violations = Vec::new();

    // Sort longest field first so `foo_bar` matches before `foo`.
    let mut sorted_fields: Vec<&str> = enabled_fields.iter().map(String::as_str).collect();
    sorted_fields.sort_by_key(|f| std::cmp::Reverse(f.len()));

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        let field = if let Some(after) = trimmed.strip_prefix("window.on_") {
            let cb_name = after.split('(').next().unwrap_or("");
            sorted_fields
                .iter()
                .copied()
                .find(|f| cb_name.starts_with(&format!("{f}_")))
        } else if trimmed.starts_with("timer.start(") {
            // Find the timer field referenced inside this timer block.
            let mut depth = brace_delta(line);
            let mut block = String::new();
            for inner in lines.iter().skip(idx + 1) {
                block.push_str(inner);
                block.push('\n');
                depth += brace_delta(inner);
                if depth <= 0 {
                    break;
                }
            }
            sorted_fields.iter().copied().find(|f| {
                block.contains(&format!("f.form.{f}.")) || block.contains(&format!("f.form.{f}_"))
            })
        } else {
            None
        };

        let Some(field) = field else {
            continue;
        };
        inspected += 1;

        let mut depth = brace_delta(line);
        let mut body = String::new();
        for inner in lines.iter().skip(idx + 1) {
            body.push_str(inner);
            body.push('\n');
            depth += brace_delta(inner);
            if depth <= 0 {
                break;
            }
        }
        if !body.contains(&format!("f.form.{field}.enabled")) {
            violations.push(format!(
                "line {}: callback `{trimmed}` for `{field}` does not guard with `f.form.{field}.enabled`",
                idx + 1
            ));
        }
    }

    (inspected, violations)
}

/// Scans an egui component block (sliced from `show()`) for any active
/// `ui.interact(..., egui::Sense::click())` or `egui::Sense::drag()` call that
/// sits outside an `enabled` guard (`add_enabled_ui`, `builder.disabled()`,
/// `if self.<field>.enabled`, `if enabled { ... }`, or `let _... =`).
fn unguarded_egui_interactions(block: &str, field: &str) -> Vec<String> {
    let mut violations = Vec::new();
    let mut depth = 0i32;
    let mut guard_depths: Vec<i32> = Vec::new();
    let mut builder_disabled = false;
    let mut in_enabled_condition = false;

    for (idx, line) in block.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        if trimmed.contains("builder = builder.disabled()") {
            builder_disabled = true;
        }

        let mentions_enabled_guard = trimmed.contains(".add_enabled_ui(")
            || trimmed.contains(&format!("if self.{field}.enabled"))
            || trimmed.contains(&format!("&& self.{field}.enabled"))
            || trimmed.contains("if is_enabled")
            || trimmed.contains("if enabled ");

        let inline_guarded = in_enabled_condition
            || trimmed.contains(&format!("self.{field}.enabled &&"))
            || trimmed.contains("if enabled { egui::Sense::click() }")
            || trimmed.starts_with("let _");

        let is_active_interact = trimmed.contains("ui.interact(")
            && (trimmed.contains("Sense::click()") || trimmed.contains("Sense::drag()"));

        if is_active_interact && !inline_guarded && !builder_disabled && guard_depths.is_empty() {
            violations.push(format!(
                "{field} line {}: unguarded `ui.interact` outside any enabled guard: `{trimmed}`",
                idx + 1
            ));
        }

        let next_depth = depth + brace_delta(line);
        if (mentions_enabled_guard || in_enabled_condition) && next_depth > depth {
            guard_depths.push(depth);
            in_enabled_condition = false;
        } else if mentions_enabled_guard && next_depth == depth && !trimmed.ends_with(';') {
            in_enabled_condition = true;
        } else if trimmed.ends_with(';') || trimmed.starts_with('}') {
            in_enabled_condition = false;
        }
        depth = next_depth;
        while guard_depths.last().is_some_and(|&d| depth <= d) {
            guard_depths.pop();
        }
    }

    violations
}

/// Scans generated egui `show()` code for any secondary-click popup menu
/// trigger that omits `self.<control>.enabled`.
fn unguarded_egui_popup_triggers(show_body: &str) -> (usize, Vec<String>) {
    let mut count = 0usize;
    let mut violations = Vec::new();
    for (idx, line) in show_body.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.contains("pointer.secondary_clicked()") {
            count += 1;
            if !trimmed.contains(".enabled") {
                violations.push(format!(
                    "line {}: popup menu trigger omits `.enabled` guard: `{trimmed}`",
                    idx + 1
                ));
            }
        }
    }
    (count, violations)
}

/// Slices a single component's emitted section out of egui's `show()` using
/// the `// <field> — <Class>` header that `targets/egui/form.rs` writes before
/// every control.
fn egui_component_block<'a>(show_body: &'a str, field: &str, class: &str) -> Option<&'a str> {
    let marker = format!("// {field} — {class}");
    let start = show_body.find(&marker)?;
    let rest = &show_body[start + marker.len()..];
    // Ends at the next component header (`\n        // <ident> — <Class>`) or
    // the end of `show()`.
    let end = rest
        .match_indices("\n        // ")
        .find_map(|(pos, _)| {
            let line = rest[pos + 1..].lines().next()?;
            line.contains(" — ").then_some(pos)
        })
        .unwrap_or(rest.len());
    Some(&show_body[start..start + marker.len() + end])
}

#[test]
fn every_bindable_model_property_reaches_slint_markup_and_sync_ui() {
    let (doc, placed) = form_with_all_components("slint");
    let designer = generate_designer(GeradorSlint, &doc);

    let visual_count = placed
        .iter()
        .filter(|c| slint_components::emits_slint_element(&c.class))
        .count();
    assert!(
        visual_count >= 45,
        "expected >= 45 visual Slint controls (44 catalogue classes + nested children), got {visual_count}"
    );

    let violations =
        missing_bindable_properties_in_slint(&designer, &placed, SLINT_BINDABLE_MODEL_PROPS);
    assert!(
        violations.is_empty(),
        "bindable model property dropped before reaching Slint markup / sync_ui:\n  {}",
        violations.join("\n  ")
    );
}

#[test]
fn every_slint_interactive_element_and_callback_honours_enabled() {
    let (doc, placed) = form_with_all_components("slint");
    let designer = generate_designer(GeradorSlint, &doc);
    let (_, slint_tree, _, app_body) = split_slint_designer(&designer);

    // 1. Every TouchArea, TextInput, and CheckBox in the markup binds
    //    `enabled: root.<field>_enabled;` and never bakes a literal.
    let (elem_count, elem_violations) = unguarded_slint_interactive_elements(slint_tree);
    assert!(
        elem_count >= 15,
        "guard inspected only {elem_count} interactive Slint sub-elements — check the scanner"
    );
    assert!(
        elem_violations.is_empty(),
        "interactive Slint element ignores or bakes `enabled`:\n  {}",
        elem_violations.join("\n  ")
    );

    // 2. Every Rust callback (including non-visual MenuItem and Timer) for a
    //    component declaring `enabled` checks `f.form.<field>.enabled`.
    let enabled_fields: Vec<String> = placed
        .iter()
        .filter(|c| c.has_enabled)
        .map(|c| c.field.clone())
        .collect();
    let (cb_count, cb_violations) = unguarded_slint_callbacks(app_body, &enabled_fields);
    assert!(
        cb_count >= 25,
        "guard inspected only {cb_count} Slint callbacks — check the scanner"
    );
    assert!(
        cb_violations.is_empty(),
        "Slint Rust callback fires while `enabled == false`:\n  {}",
        cb_violations.join("\n  ")
    );

    // 3. Nested controls inside containers (ToolBar, Panel, GroupBox, TabSheet)
    //    also receive root-bound `visible` and `enabled`/`opacity` via
    //    `components::inject_shared_bindings` in `emit_children`.
    for (field, native_enabled) in [
        ("nested_tbr_sbtn", true),
        ("nested_pnl_btn", true),
        ("nested_grp_rb", false),
        ("nested_tab_edit", true),
    ] {
        assert!(
            slint_tree.contains(&format!("visible: root.{field}_visible;")),
            "nested child `{field}` lost root-bound `visible`"
        );
        if native_enabled {
            assert!(
                slint_tree.contains(&format!("enabled: root.{field}_enabled;")),
                "nested child `{field}` lost root-bound `enabled`"
            );
        } else {
            assert!(
                slint_tree.contains(&format!("opacity: root.{field}_enabled ? 1.0 : 0.45;")),
                "nested child `{field}` lost outer opacity dimming"
            );
            assert!(
                slint_tree.contains(&format!("enabled: root.{field}_enabled;")),
                "nested child `{field}` lost inner TouchArea `enabled` binding"
            );
        }
    }
}

#[test]
fn every_interactive_egui_component_honours_enabled() {
    let (doc, placed) = form_with_all_components("egui");
    let designer = generate_designer(GeradorRxp, &doc);
    let show_start = designer
        .find("pub fn show(&mut self")
        .expect("egui designer has show()");
    let show_body = &designer[show_start..];

    let mut checked_interactive = 0usize;
    let mut violations = Vec::new();

    for ctrl in &placed {
        if !ctrl.has_enabled || (!ctrl.visual && !ctrl.has_timer) || ctrl.is_page_item {
            continue;
        }
        let Some(block) = egui_component_block(show_body, &ctrl.field, &ctrl.class) else {
            violations.push(format!(
                "{} ({}): missing component block in egui show()",
                ctrl.class, ctrl.field
            ));
            continue;
        };

        // Never allow any unguarded active `ui.interact(..., Sense::click()/drag())`
        // (covers interactive controls AND clickable passive controls like Badge/Card).
        violations.extend(unguarded_egui_interactions(block, &ctrl.field));

        if PASSIVE_CLASSES.contains(&ctrl.class.as_str()) {
            continue;
        }
        checked_interactive += 1;

        let gates_interaction = block.contains(".add_enabled_ui(")
            || block.contains(".add_enabled(")
            || block.contains("builder = builder.disabled()")
            || block.contains(&format!("if self.{}.enabled", ctrl.field))
            || block.contains("scroll_bar(") && block.contains("enabled,")
            || block.contains("if enabled { egui::Sense::click() }");

        if !gates_interaction {
            violations.push(format!(
                "{} ({}): interactive egui component does not gate interaction on `enabled`",
                ctrl.class, ctrl.field
            ));
        }
    }

    assert!(
        checked_interactive >= 25,
        "guard inspected only {checked_interactive} interactive egui components — check the sweep"
    );

    // MaskEdit specifically delegates to `edit::emit_text_box` and wraps in `add_enabled_ui`.
    let mask_ctrl = placed
        .iter()
        .find(|c| c.model_props.iter().any(|p| p == "edit_mask"))
        .expect("MaskEdit placed");
    let mask_block = egui_component_block(show_body, &mask_ctrl.field, &mask_ctrl.class)
        .expect("MaskEdit block in show()");
    assert!(
        mask_block.contains(&format!(
            "let is_enabled = self.{}.enabled;",
            mask_ctrl.field
        )) && mask_block.contains(".add_enabled_ui(is_enabled, |ui|"),
        "egui MaskEdit must honour enabled via add_enabled_ui"
    );

    // PopupMenu trigger on a control must gate on `self.<control>.enabled`.
    let (trigger_count, trigger_violations) = unguarded_egui_popup_triggers(show_body);
    assert!(
        trigger_count >= 1,
        "expected at least 1 egui popup_trigger to inspect"
    );
    violations.extend(trigger_violations);

    // MenuItems (both in MainMenu and PopupMenu) must honour `enabled` via
    // `ui.add_enabled` or `ui.add_enabled_ui`.
    let menu_items: Vec<&PlacedControl> = placed.iter().filter(|c| c.is_menu_item).collect();
    assert!(
        menu_items.len() >= 2,
        "expected MenuItems in both MainMenu and PopupMenu"
    );
    for mi in menu_items {
        let honoured = show_body.contains(&format!("ui.add_enabled(self.{}.enabled", mi.field))
            || show_body.contains(&format!("ui.add_enabled_ui(self.{}.enabled", mi.field));
        if !honoured {
            violations.push(format!(
                "MenuItem ({}): not gated via `ui.add_enabled` / `ui.add_enabled_ui`",
                mi.field
            ));
        }
    }

    assert!(
        violations.is_empty(),
        "egui interactive component(s) or popup trigger failed enabled guard:\n  {}",
        violations.join("\n  ")
    );
}

/// **The guard bites**: feed broken Slint and egui snippets (including a
/// baked-literal `opened` property matching issue #128) into the exact guard
/// helpers and prove every regression is caught.
#[test]
fn the_guard_catches_dropped_enabled_and_baked_literal_properties() {
    // 1. Slint TouchArea omitting `enabled:`
    let missing_touch = "\
        rb1 := HorizontalLayout {\n\
            TouchArea {\n\
                clicked => { root.rb1_clicked(); }\n\
            }\n\
        }\n";
    let (_, hits) = unguarded_slint_interactive_elements(missing_touch);
    assert!(
        !hits.is_empty(),
        "guard must catch a TouchArea without `enabled: root.<field>_enabled;`"
    );

    // 2. Slint TextInput baking design-time literal `enabled: false;`
    let baked_input = "\
        dtp1 := Rectangle {\n\
            dtp1_input := TextInput {\n\
                enabled: false;\n\
            }\n\
        }\n";
    let (_, hits) = unguarded_slint_interactive_elements(baked_input);
    assert!(
        !hits.is_empty(),
        "guard must catch a TextInput with baked literal `enabled: false;`"
    );

    // 3. Slint Rust callback missing `f.form.<field>.enabled`
    let unguarded_cb = "\
        window.on_rb1_clicked(move || {\n\
            if let Ok(mut f) = form.lock() {\n\
                f.form.rb1.checked = true;\n\
            }\n\
        });\n";
    let (_, hits) = unguarded_slint_callbacks(unguarded_cb, &["rb1".to_string()]);
    assert!(
        !hits.is_empty(),
        "guard must catch a Slint callback missing `f.form.<field>.enabled`"
    );

    // 4. Generalized family check (#128): Drawer.opened baked as a design-time
    //    literal instead of bound to `root.drawer1_opened`.
    let baked_drawer_designer = "\
        export component FormMainWindow inherits Window {\n\
            in-out property <bool> drawer1_visible: true;\n\
            in-out property <bool> drawer1_enabled: true;\n\
            drawer1 := Rectangle {\n\
                visible: root.drawer1_visible && (true && false);\n\
                opacity: root.drawer1_enabled ? 1.0 : 0.45;\n\
            }\n\
        }\n\
        fn sync_ui(window: &FormMainWindow, app: &Arc<Mutex<FormMainApp>>) {\n\
            window.set_drawer1_visible(app_guard.form.drawer1.visible);\n\
            window.set_drawer1_enabled(app_guard.form.drawer1.enabled);\n\
        }\n\
        pub fn app_main() {}\n";
    let drawer_placed = vec![PlacedControl {
        class: "Drawer".to_string(),
        field: "drawer1".to_string(),
        has_enabled: true,
        visual: true,
        has_timer: false,
        is_page_item: false,
        is_menu_item: false,
        model_props: vec![
            "visible".to_string(),
            "enabled".to_string(),
            "opened".to_string(),
        ],
    }];
    let opened_spec = &[BindableProperty {
        model_prop: "opened",
        slint_suffix: "opened",
        reach: SlintReach::InMarkup,
    }];
    let hits =
        missing_bindable_properties_in_slint(baked_drawer_designer, &drawer_placed, opened_spec);
    assert_eq!(
        hits.len(),
        3,
        "generalized guard must catch missing root property, missing sync_ui push, and missing markup read for baked `opened`: {hits:?}"
    );

    // 5. egui popup_trigger omitting `.enabled`
    let bad_popup = "\
        if self.button1.visible && ui.rect_contains_pointer(r) && ui.input(|i| i.pointer.secondary_clicked()) {\n\
            egui::Popup::open_id(ui.ctx(), id);\n\
        }\n";
    let (_, hits) = unguarded_egui_popup_triggers(bad_popup);
    assert!(
        !hits.is_empty(),
        "guard must catch an egui popup_trigger missing `.enabled`"
    );

    // 6. egui component that dims via opacity yet leaves `ui.interact` unguarded
    let bad_egui_interact = "\
        if self.badge1.visible {\n\
            if !self.badge1.enabled {\n\
                painter.multiply_opacity(0.5);\n\
            }\n\
            if ui.interact(r, egui::Id::new(\"badge1\"), egui::Sense::click()).clicked() {\n\
                self.badge1_click();\n\
            }\n\
        }\n";
    let hits = unguarded_egui_interactions(bad_egui_interact, "badge1");
    assert!(
        !hits.is_empty(),
        "guard must catch an egui `ui.interact(..., Sense::click())` outside any enabled guard"
    );
}
