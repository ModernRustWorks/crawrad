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

/// Which of the three shared states this class both HAS and slint ACCEPTS
/// directly on its outer element.
///
/// `visible` any element takes. `enabled` and `read-only` belong to the
/// std widgets, so asking only the Rust struct is not enough -- an element
/// that does not take the property fails to compile. The list is measured,
/// not guessed: inject for every class that declares the field, build, and
/// the slint compiler names the ones that refuse.
pub fn bindable_states(class: &str) -> Vec<(&'static str, &'static str)> {
    let mut v = Vec::new();
    if has_field(class, "visible") && emits_slint_element(class) {
        v.push(("visible", "visible"));
    }
    if has_field(class, "enabled") && TAKES_ENABLED.contains(&class) {
        v.push(("enabled", "enabled"));
    }
    if has_field(class, "readonly") && TAKES_READONLY.contains(&class) {
        v.push(("readonly", "read-only"));
    }
    v
}

/// Whether this class relies on outer `opacity` dimming for `enabled == false`
/// instead of a native Slint `enabled:` property on its outer element.
pub fn dims_outer_when_disabled(class: &str) -> bool {
    emits_slint_element(class) && has_field(class, "enabled") && !TAKES_ENABLED.contains(&class)
}

/// Injects the root-bound `visible`, `enabled` / `opacity`, and `read-only`
/// properties onto a component's outer Slint element, stripping only top-level
/// literal bindings (brace depth == 1) so nested child `TouchArea` / `TextInput`
/// bindings remain untouched.
pub fn inject_shared_bindings(class: &str, field_name: &str, elem: &str) -> String {
    let bindable = bindable_states(class);
    let dim_outer = dims_outer_when_disabled(class);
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

    let mut bindings = String::new();
    for (state, prop) in &bindable {
        let extra: String = kept
            .iter()
            .filter(|(p, _)| p == prop)
            .map(|(_, e)| format!(" && ({e})"))
            .collect();
        bindings.push_str(&format!(
            "            {prop}: root.{field_name}_{state}{extra};\n"
        ));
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

/// Classes whose outer slint element natively accepts `enabled:`.
const TAKES_ENABLED: &[&str] = &[
    "Button",
    "BitBtn",
    "SpeedButton",
    "Edit",
    "Memo",
    "MaskEdit",
    "ComboBox",
    "CheckBox",
    "Toggle",
    "TrackBar",
    "ScrollBar",
    "ListBox",
    "LinkLabel",
    "GroupBox",
    "RadioGroup",
];

// Measured against `slint-interpreter 1.9.2`. Every other visual class draws as
// a plain `Rectangle`, `HorizontalLayout`, `Text`, or `Image` whose outer
// element has no `enabled:` property; `synced_shared_states` still declares
// `{field}_enabled` and pushes it in `sync_ui`, `inject_shared_bindings` dims
// the outer element via `opacity`, and each interactive emitter wires
// `enabled: root.{field}_enabled;` onto its inner `TouchArea`/`TextInput`/
// `CheckBox` elements and guards its Rust callbacks with `f.form.{field}.enabled`.

/// Classes whose slint outer element takes `read-only` directly.
// Only `LineEdit` and `TextEdit` accept `read-only` on the outer element.
// Two bind it on an inner element instead and are absent here on purpose:
// `SpinEdit`, whose outer element is a `Rectangle` and which binds
// `{field}_read_only` onto its inner `TextInput`, and `DateTimePicker`, which
// does the same. The other twelve value-bearing controls have no `read-only`
// property on their Slint widget at all, so they enforce `readonly` in their
// callbacks and let `sync_ui` restore the widget.
const TAKES_READONLY: &[&str] = &["Edit", "Memo", "MaskEdit"];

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
