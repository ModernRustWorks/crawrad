//! Slint component mapping and registry module.

pub mod prelude {
    pub use super::codegen::SlintComponentCodegen;
    pub use super::util;
    pub use crate::identificador;
    pub use crate::targets::slint::layout;
    pub use crawrad_ir::{Document, Node, Value};
}

// Actions and indicators
pub mod action_list;
pub mod badge;
pub mod bevel;
pub mod bit_btn;
pub mod breadcrumb;
// Buttons and cards
pub mod button;
pub mod card;
pub mod category_panel;
pub mod check_list_box;
// Inputs and selectors
pub mod checkbox;
pub mod chips;
pub mod codegen;
pub mod color_box;
pub mod combobox;
// Date and layout
pub mod date_time_picker;
pub mod drawer;
pub mod edit;
pub mod grid;
pub mod group_box;
// Display and lists
pub mod image;
pub mod image_list;
// Labels and text
pub mod label;
pub mod link_label;
pub mod list_box;
pub mod list_view;
// Menus and text
pub mod main_menu;
pub mod mask_edit;
pub mod memo;
pub mod message_dialog;
pub mod multi_select;
// Navigation and dialogs
pub mod folder_dialog;
pub mod open_dialog;
pub mod page_control;
pub mod pagination;
pub mod paint_box;
pub mod panel;
// Menus and bars
pub mod popup_menu;
pub mod progress_bar;
pub mod radio_button;
pub mod radio_group;
pub mod save_dialog;
// Scroll and shapes
pub mod scroll_bar;
pub mod scroll_box;
pub mod shape;
pub mod speed_button;
pub mod spin_edit;
// Splitter and status
pub mod splitter;
pub mod status_bar;
pub mod timer;
pub mod toggle;
pub mod tool_bar;
// Advanced components and utilities
pub mod track_bar;
pub mod tree_view;
pub mod util;

pub use codegen::SlintComponentCodegen;

use crate::Erro;
use crawrad_ir::{Document, Node, Value};
use crawrad_registry::{PropKind, Registry};
use std::sync::OnceLock;

fn builtin_registry() -> &'static Registry {
    static REG: OnceLock<Registry> = OnceLock::new();
    REG.get_or_init(Registry::builtin)
}

static REGISTRY: &[&'static dyn SlintComponentCodegen] = &[
    &button::ButtonCodegen,
    &label::LabelCodegen,
    &edit::EditCodegen,
    &memo::MemoCodegen,
    &checkbox::CheckBoxCodegen,
    &toggle::ToggleCodegen,
    &combobox::ComboBoxCodegen,
    &list_box::ListBoxCodegen,
    &progress_bar::ProgressBarCodegen,
    &track_bar::TrackBarCodegen,
    &spin_edit::SpinEditCodegen,
    &panel::PanelCodegen,
    &group_box::GroupBoxCodegen,
    &radio_button::RadioButtonCodegen,
    &radio_group::RadioGroupCodegen,
    &page_control::PageControlCodegen,
    &page_control::TabSheetCodegen,
    &speed_button::SpeedButtonCodegen,
    &bit_btn::BitBtnCodegen,
    &link_label::LinkLabelCodegen,
    &image::ImageCodegen,
    &shape::ShapeCodegen,
    &paint_box::PaintBoxCodegen,
    &bevel::BevelCodegen,
    &timer::TimerCodegen,
    &open_dialog::OpenDialogCodegen,
    &folder_dialog::FolderDialogCodegen,
    &save_dialog::SaveDialogCodegen,
    &message_dialog::MessageDialogCodegen,
    &badge::BadgeCodegen,
    &chips::ChipsCodegen,
    &breadcrumb::BreadcrumbCodegen,
    &pagination::PaginationCodegen,
    &scroll_bar::ScrollBarCodegen,
    &scroll_box::ScrollBoxCodegen,
    &splitter::SplitterCodegen,
    &drawer::DrawerCodegen,
    &card::CardCodegen,
    &category_panel::CategoryPanelCodegen,
    &status_bar::StatusBarCodegen,
    &status_bar::StatusPanelCodegen,
    &tool_bar::ToolBarCodegen,
    &main_menu::MainMenuCodegen,
    &main_menu::MenuItemCodegen,
    &popup_menu::PopupMenuCodegen,
    &color_box::ColorBoxCodegen,
    &date_time_picker::DateTimePickerCodegen,
    &mask_edit::MaskEditCodegen,
    &multi_select::MultiSelectCodegen,
    &action_list::ActionListCodegen,
    &action_list::ActionCodegen,
    &image_list::ImageListCodegen,
    &check_list_box::CheckListBoxCodegen,
    &list_view::ListViewCodegen,
    &list_view::ListColumnCodegen,
    &tree_view::TreeViewCodegen,
    &grid::GridCodegen,
];

pub fn for_class(class: &str) -> Option<&'static dyn SlintComponentCodegen> {
    REGISTRY.iter().copied().find(|c| c.class_name() == class)
}

pub fn classes() -> Vec<&'static str> {
    REGISTRY.iter().map(|c| c.class()).collect()
}

pub fn emit_children(
    doc: &Document,
    reg: &crawrad_registry::Registry,
    parent: &Node,
    indent: &str,
) -> Result<String, Erro> {
    let mut out = String::new();
    for child_id in &parent.children {
        if let Some(child) = doc.node(child_id) {
            let effective = reg.effective_class(&child.class);
            if for_class(effective).is_none() {
                continue;
            }
            let child_rect = child
                .rect()
                .unwrap_or(crawrad_ir::Rect::new(0.0, 0.0, 80.0, 24.0));
            let child_slint = emit_slint(
                doc,
                reg,
                child,
                child_rect.x,
                child_rect.y,
                child_rect.w,
                child_rect.h,
            )?;
            let child_field = crate::identificador(child.name())?;
            let child_slint = inject_shared_bindings(&child.class, &child_field, &child_slint);
            for line in child_slint.lines() {
                out.push_str(indent);
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    Ok(out)
}

pub fn component_structs(doc: &Document, reg: &crawrad_registry::Registry) -> String {
    let mut out = String::new();
    let mut used_classes = std::collections::BTreeSet::new();
    for node in doc.nodes.values() {
        used_classes.insert(node.class.as_str());
        used_classes.insert(reg.effective_class(&node.class));
    }

    for class in used_classes {
        if let Some(c) = for_class(class) {
            out.push_str(&c.struct_definition());
            out.push('\n');
        }
    }
    out
}

pub fn emit_slint(
    // Source document
    doc: &Document,
    // Component registry
    reg: &crawrad_registry::Registry,
    // Component node
    node: &Node,
    // Coordinates and dimensions
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) -> Result<String, Erro> {
    if let Some(c) = for_class(&node.class) {
        c.emit_slint(doc, reg, node, x, y, w, h)
    } else {
        Ok(String::new())
    }
}

pub fn emit_default_com(_reg: &crawrad_registry::Registry, doc: &Document, node: &Node) -> String {
    if let Some(c) = for_class(&node.class) {
        c.emit_default_doc(doc, node)
    } else {
        format!("{}::default()", node.class)
    }
}

pub fn emit_actions(
    // Source document
    doc: &Document,
    // Target component node
    node: &Node,
    // Form struct field name
    field: &str,
    // Emitted nodes
    emitted: &[&Node],
) -> Result<String, Erro> {
    if let Some(c) = for_class(&node.class) {
        c.emit_actions(doc, node, field, emitted)
    } else {
        Ok(String::new())
    }
}

pub fn emit_sync(doc: &Document, node: &Node, field: &str) -> String {
    let mut out = if let Some(c) = for_class(&node.class) {
        c.emit_sync(doc, node, field)
    } else {
        String::new()
    };
    out.push_str(&sync_shared_state(&node.class, field));
    out
}

/// The state every component has, pushed for every component.
///
/// `visible` lives here and not in each component because slint accepts it
/// on any element, so one place serves all 54. Component-specific state
/// stays in each component's own `emit_sync`.
fn has_field(class: &str, field_name: &str) -> bool {
    for_class(class).is_some_and(|c| {
        c.struct_definition()
            .contains(&format!("pub {field_name}:"))
    })
}

pub fn emits_slint_element(class: &str) -> bool {
    for_class(class).is_some_and(|c| c.emits_slint_element())
}

/// Extracts the outer Slint element type from an emitted element block
/// (for example `"        btn1 := Button {\n..."` -> `Some("Button")`).
fn parse_outer_slint_element(elem: &str) -> Option<&str> {
    for line in elem.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        let after_id = trimmed
            .split_once(":=")
            .map_or(trimmed, |(_, rhs)| rhs)
            .trim();
        let elem_type = after_id.trim_end_matches('{').trim();
        return (!elem_type.is_empty()).then_some(elem_type);
    }
    None
}

/// Which catalogue `runtime_state` boolean properties on `class` map directly
/// onto an outer property of `outer_elem`.
///
/// Derived directly from `crawrad-registry` (`PropDesc::runtime_state` via
/// [`synced_shared_states`]) rather than hand-kept component class lists,
/// filtered only by what Slint 1.9.2's `outer_elem` element type accepts:
///
/// - `visible` -> `visible` (accepted by every visual Slint element)
/// - `opened` -> `visible` (composed with `visible` via `&&` in
///   [`inject_shared_bindings`], never dimming or disabling — #74 / #128)
/// - `enabled` -> `enabled` (only when `outer_elem` is in
///   [`SLINT_OUTER_ELEMENTS_WITH_ENABLED`]; plain `Rectangle`,
///   `HorizontalLayout`, `Text`, and `Image` elements refuse `enabled:` in
///   Slint 1.9.2 and fall back to outer `opacity` dimming via
///   [`dims_outer_when_disabled`])
/// - `readonly` -> `read-only` (only when `outer_elem` is in
///   [`SLINT_OUTER_ELEMENTS_WITH_READONLY`], i.e. `LineEdit`, `TextEdit`,
///   `TextInput`; every other Slint element refuses `read-only:`)
///
/// Other catalogue boolean runtime states (`checked` on two-way widgets or
/// custom `RadioButton`, `collapsed` on `CategoryPanel`) still receive root
/// declarations and `sync_ui` pushes centrally via [`synced_shared_states`],
/// while each emitter wires them into its own Slint syntax.
pub fn bindable_states(class: &str, outer_elem: &str) -> Vec<(&'static str, &'static str)> {
    let mut v: Vec<(&'static str, &'static str)> = synced_shared_states(class)
        .into_iter()
        .filter_map(|state| match state {
            "visible" => Some(("visible", "visible")),
            "opened" => Some(("opened", "visible")),
            "enabled" if SLINT_OUTER_ELEMENTS_WITH_ENABLED.contains(&outer_elem) => {
                Some(("enabled", "enabled"))
            }
            "readonly" if SLINT_OUTER_ELEMENTS_WITH_READONLY.contains(&outer_elem) => {
                Some(("readonly", "read-only"))
            }
            _ => None,
        })
        .collect();
    v.sort_by_key(|(state, prop)| match (*prop, *state) {
        ("visible", "visible") => 0,
        ("visible", _) => 1,
        ("enabled", _) => 2,
        ("read-only", _) => 3,
        _ => 4,
    });
    v
}

/// Whether `class` relies on outer `opacity` dimming for `enabled == false`
/// instead of a native Slint `enabled:` property on `outer_elem`.
///
/// Derived from `crawrad-registry` (`synced_shared_states(class)` contains
/// `"enabled"`) and Slint 1.9.2's outer element capability; never triggered for
/// `readonly`, `opened`, or `collapsed` (#74).
pub fn dims_outer_when_disabled(class: &str, outer_elem: &str) -> bool {
    synced_shared_states(class).contains(&"enabled")
        && !SLINT_OUTER_ELEMENTS_WITH_ENABLED.contains(&outer_elem)
}

/// Injects the catalogue-derived outer bindings (`visible` / composed `opened`,
/// `enabled` / `opacity`, and `read-only`) onto a component's outer Slint
/// element, stripping only top-level literal bindings (brace depth == 1) so
/// nested child `TouchArea` / `TextInput` bindings remain untouched.
pub fn inject_shared_bindings(class: &str, field_name: &str, elem: &str) -> String {
    let Some(outer_elem) = parse_outer_slint_element(elem) else {
        return elem.to_string();
    };
    let bindable = bindable_states(class, outer_elem);
    let dim_outer = dims_outer_when_disabled(class, outer_elem);
    if bindable.is_empty() && !dim_outer {
        return elem.to_string();
    }

    let mut kept: Vec<(String, String)> = Vec::new();
    let mut depth: usize = 0;
    let mut without_literal = String::with_capacity(elem.len());
    for line in elem.lines() {
        let trimmed = line.trim_start();
        let line_depth = depth;
        let mut drop_line = false;
        if line_depth == 1 {
            for (_, prop) in &bindable {
                if let Some(rest) = trimmed.strip_prefix(&format!("{prop}:")) {
                    let expr = rest.trim().trim_end_matches(';').trim();
                    if expr != "true" && expr != "false" {
                        kept.push(((*prop).to_string(), expr.to_string()));
                    }
                    drop_line = true;
                    break;
                }
            }
        }
        if !drop_line {
            without_literal.push_str(line);
            without_literal.push('\n');
        }
        // Advance brace depth outside string literals so captions containing
        // `{` or `}` never skew property-depth tracking.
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
                    '{' => depth += 1,
                    '}' => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
        }
    }

    let mut unique_props: Vec<&'static str> = Vec::new();
    for (_, prop) in &bindable {
        if !unique_props.contains(prop) {
            unique_props.push(*prop);
        }
    }

    let mut bindings = String::new();
    for prop in unique_props {
        let mut terms: Vec<String> = bindable
            .iter()
            .filter(|(_, p)| *p == prop)
            .map(|(state, _)| format!("root.{field_name}_{state}"))
            .collect();
        for (p, expr) in &kept {
            if p == prop && !terms.iter().any(|t| t == expr) {
                terms.push(format!("({expr})"));
            }
        }
        bindings.push_str(&format!("            {prop}: {};\n", terms.join(" && ")));
    }
    if dim_outer {
        bindings.push_str(&format!(
            "            opacity: root.{field_name}_enabled ? 1.0 : 0.45;\n"
        ));
    }

    match without_literal.find("{\n") {
        Some(i) => format!(
            "{}{{\n{bindings}{}",
            &without_literal[..i],
            &without_literal[i + 2..]
        ),
        None => without_literal,
    }
}

/// Slint 1.9.2 outer element types that natively accept `enabled:`.
///
/// Measured against `slint-interpreter 1.9.2`. Every other outer Slint element
/// emitted by this target (`Rectangle`, `HorizontalLayout`, `Text`, `Image`)
/// refuses `enabled:` at Slint compile time; those classes still declare and
/// sync `{field}_enabled` via [`synced_shared_states`], dim via outer `opacity`
/// (`dims_outer_when_disabled`), wire `enabled: root.{field}_enabled;` onto
/// their inner `TouchArea`/`TextInput`/`CheckBox` elements, and guard their
/// Rust callbacks with `f.form.{field}.enabled`.
const SLINT_OUTER_ELEMENTS_WITH_ENABLED: &[&str] = &[
    "Button",
    "LineEdit",
    "TextEdit",
    "ComboBox",
    "CheckBox",
    "Switch",
    "Slider",
    "StandardListView",
    "GroupBox",
    "TouchArea",
];

/// Slint 1.9.2 outer element types that natively accept `read-only:`.
///
/// Only `LineEdit`, `TextEdit`, and `TextInput` accept `read-only:` in Slint
/// 1.9.2. Every other outer element refuses it: `SpinEdit` and `DateTimePicker`
/// emit a `Rectangle` wrapper and bind `read-only:` onto their inner
/// `TextInput`, while the remaining value-bearing controls enforce `readonly`
/// in their callbacks and let `sync_ui` restore the widget without changing
/// appearance (#74).
const SLINT_OUTER_ELEMENTS_WITH_READONLY: &[&str] = &["LineEdit", "TextEdit", "TextInput"];

/// Runtime-state boolean fields that receive a root `in-out property <bool>`
/// and a `sync_ui` push, derived directly from the component catalogue
/// (`PropDesc::runtime_state` with `PropKind::Bool`).
///
/// Every visual Slint class (`emits_slint_element(class) == true`) that
/// declares a boolean `runtime_state` property in `crawrad-registry` AND
/// carries a matching `pub <prop>:` field on its generated struct automatically
/// gets root declaration + `sync_ui` pushing — covering `visible`, `enabled`,
/// `readonly`, `opened` (`Drawer`), `collapsed` (`CategoryPanel`), `checked`
/// (`CheckBox`/`Toggle`/`RadioButton`), and any future boolean runtime state
/// without keeping a hand-maintained property list here.
pub fn synced_shared_states(class: &str) -> Vec<&'static str> {
    if !emits_slint_element(class) {
        return Vec::new();
    }
    let Some(desc) = builtin_registry().get(class) else {
        return Vec::new();
    };
    desc.props
        .iter()
        .filter(|p| p.runtime_state && p.kind == PropKind::Bool)
        .filter(|p| has_field(class, p.key))
        .map(|p| p.key)
        .collect()
}

fn sync_shared_state(class: &str, field: &str) -> String {
    let mut out = String::new();
    for field_name in synced_shared_states(class) {
        out.push_str(&format!(
            "        if let Ok(app_guard) = app.lock() {{
                         window.set_{field}_{field_name}(app_guard.form.{field}.{field_name});
                     }}
"
        ));
    }
    out
}

/// The root properties that `sync_shared_state` writes to, derived from the
/// catalogue (`PropDesc::runtime_state` with `PropKind::Bool`).
///
/// Each default is the DESIGN-TIME value (falling back to the catalogue's
/// `PropDesc::default`), so the first frame looks like the designer even before
/// anything calls `sync_ui`.
pub fn shared_state_properties(node: &Node, field: &str) -> Vec<String> {
    let desc = builtin_registry().get(&node.class);
    synced_shared_states(&node.class)
        .into_iter()
        .map(|field_name| {
            let default_val = desc
                .and_then(|d| d.prop(field_name))
                .is_some_and(|p| matches!(p.default, Value::Bool(true)));
            let initial = match node.props.get(field_name) {
                Some(Value::Bool(b)) => *b,
                _ => default_val,
            };
            format!("in-out property <bool> {field}_{field_name}: {initial};")
        })
        .collect()
}

pub fn slint_callbacks(node: &Node) -> Vec<String> {
    if let Some(c) = for_class(&node.class) {
        c.slint_callbacks(node)
    } else {
        Vec::new()
    }
}

pub fn slint_properties(node: &Node) -> Vec<String> {
    if let Some(c) = for_class(&node.class) {
        c.slint_properties(node)
    } else {
        Vec::new()
    }
}

pub fn std_widgets(class: &str) -> &'static [&'static str] {
    if let Some(c) = for_class(class) {
        c.std_widgets()
    } else {
        &[]
    }
}
