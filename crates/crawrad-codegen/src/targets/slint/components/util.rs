//! Agnostic utility helpers for Slint component property formatting.

use crate::targets::slint::layout;
use crawrad_ir::{Node, Value};
use crawrad_registry::{ComponentDesc, PropDesc};

pub const FIELD_VISIBLE: &str = "    pub visible: bool,";
pub const FIELD_ENABLED: &str = "    pub enabled: bool,";
pub const FIELD_TEXT: &str = "    pub text: String,";
pub const FIELD_CHECKED: &str = "    pub checked: bool,";
pub const FIELD_SELECTED: &str = "    pub selected: Option<usize>,";
pub const FIELD_SELECTION: &str = "    pub selection: Vec<usize>,";
pub const FIELD_ITEMS: &str = "    pub items: Strings,";
pub const FIELD_LINES: &str = "    pub lines: Strings,";

/// Escapes a string for inclusion in `.slint` markup.
pub fn escape_slint_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\u{0d}"),
            '\t' => out.push_str("\\u{09}"),
            other => out.push(other),
        }
    }
    out
}

/// Extracts string items from a property value supporting both string lists and item maps.
pub fn extract_string_items(v: &Value) -> Vec<String> {
    match v {
        Value::List(items) => items
            .iter()
            .filter_map(|it| match it {
                Value::Str(s) => Some(s.clone()),
                Value::Map(m) => match m.get("text") {
                    Some(Value::Str(s)) => Some(s.clone()),
                    _ => None,
                },
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

pub fn common_control_fields() -> Vec<String> {
    vec![FIELD_VISIBLE.to_string(), FIELD_ENABLED.to_string()]
}

pub fn common_control_inits(node: &Node) -> Vec<String> {
    vec![init_visible(node), init_enabled(node)]
}

pub fn init_visible(node: &Node) -> String {
    let vis = layout::is_visible(node);
    format!("visible: {vis}")
}

pub fn init_enabled(node: &Node) -> String {
    let en = layout::is_enabled(node);
    format!("enabled: {en}")
}

pub fn init_text(node: &Node) -> String {
    let txt = layout::text(node);
    let txt_lit = crate::literal(&txt);
    format!("text: {txt_lit}.to_string()")
}

pub fn init_checked(node: &Node) -> String {
    let chk = layout::is_checked(node);
    format!("checked: {chk}")
}

pub fn format_field(name: &str, ty: &str) -> String {
    format!("    pub {name}: {ty},")
}

pub fn value_to_rust_literal(val: &Value) -> String {
    match val {
        Value::Bool(b) => b.to_string(),
        Value::Int(i) => i.to_string(),
        Value::Float(f) => format!("{f:.1}"),
        Value::Str(s) | Value::Enum(s) | Value::Ref(s) => {
            let lit = crate::literal(s);
            format!("{lit}.to_string()")
        }
        Value::DateTime(dt) => format!(
            "DateTime::new({}, {}, {}, {}, {}, {})",
            dt.year, dt.month, dt.day, dt.hour, dt.minute, dt.second
        ),
        Value::FilePath(fp) => {
            let lit = crate::literal(&fp.path);
            format!("FilePath::new({lit})")
        }
        Value::Cursor(c) => format!("Cursor::{c:?}"),
        Value::ModalResult(m) => format!("ModalResult::{m:?}"),
        Value::Shortcut(sc) => {
            if sc.is_none() {
                "Shortcut::NONE".to_string()
            } else {
                format!(
                    "Shortcut {{ key: crawrad_runtime::prelude::Key::{:?}, ctrl: {}, alt: {}, shift: {}, meta: {} }}",
                    sc.key, sc.ctrl, sc.alt, sc.shift, sc.meta
                )
            }
        }
        Value::Color(c) => format!("Color::rgba({}, {}, {}, {})", c.r, c.g, c.b, c.a),
        Value::Font(_) => crate::targets::shared::literal_da_peca(val)
            .unwrap_or_else(|| "Font::default()".to_string()),
        Value::Picture(p) => {
            if p.is_empty() {
                if let Some(src) = &p.source {
                    format!("Picture::empty().with_source({})", crate::literal(src))
                } else {
                    "Picture::empty()".to_string()
                }
            } else {
                crate::targets::shared::literal_da_peca(val)
                    .unwrap_or_else(|| "Picture::empty()".to_string())
            }
        }
        _ => "Default::default()".to_string(),
    }
}

fn written_by_hand_or_not_emitted(prop: &PropDesc, by_hand: &[&str]) -> bool {
    matches!(prop.key, "name" | "rect" | "action")
        || by_hand.contains(&prop.key)
        || crate::emission::why_not_set(prop.key, prop.category).is_some()
}

pub fn catalogue_fields(desc: &ComponentDesc, by_hand: &[&str]) -> Vec<String> {
    let mut fields = Vec::new();
    for prop in &desc.props {
        if written_by_hand_or_not_emitted(prop, by_hand) {
            continue;
        }
        let ty = crate::targets::makepad::state::rust_type_of(&prop.default);
        fields.push(format_field(prop.key, ty));
    }
    fields
}

pub fn catalogue_inits(node: &Node, desc: &ComponentDesc, by_hand: &[&str]) -> Vec<String> {
    let mut inits = Vec::new();
    for prop in &desc.props {
        if written_by_hand_or_not_emitted(prop, by_hand) {
            continue;
        }
        let val_str = match node.props.get(prop.key) {
            Some(v) => value_to_rust_literal(v),
            None => value_to_rust_literal(&prop.default),
        };
        inits.push(format!("{}: {val_str}", prop.key));
    }
    inits
}

/// Helper that extracts caption layout properties.
pub fn layout_props_caption(
    node: &Node,
    x: f32,
    y: f32,
) -> Result<(String, String, String), crate::Erro> {
    let name = crate::identificador(node.name())?;
    let caption = layout::text(node);
    let caption_esc = escape_slint_string(&caption);
    let pos = layout::position(x, y);
    Ok((name, caption_esc, pos))
}

/// `desc` without its Font and its Color: Slint's standard `Button` takes
/// neither, and a field the drawing never reads would be a promise not kept.
pub fn without_look(mut desc: ComponentDesc) -> ComponentDesc {
    let look = ["font", "parent_font", "color", "parent_color"];
    desc.props.retain(|prop| !look.contains(&prop.key));
    desc
}

/// Helper that builds struct fields for standard text controls.
pub fn struct_fields_with_text(desc: &ComponentDesc) -> String {
    let mut fields = common_control_fields();
    fields.push(FIELD_TEXT.to_string());
    fields.extend(catalogue_fields(desc, &["visible", "enabled", "text"]));
    fields.join("\n")
}

/// Helper that builds default struct inits for standard text controls.
pub fn struct_inits_with_text(node: &Node, desc: &ComponentDesc) -> String {
    let mut inits = common_control_inits(node);
    inits.push(init_text(node));
    inits.extend(catalogue_inits(node, desc, &["visible", "enabled", "text"]));
    inits.join(", ")
}

/// Helper for standard text control struct definition.
pub fn standard_text_control_struct(class_name: &str, desc: &ComponentDesc) -> String {
    let body = struct_fields_with_text(desc);
    format!("#[derive(Debug, Clone, Default)]\npub struct {class_name} {{\n{body}\n}}\n")
}

/// Helper for standard text control default initialization.
pub fn standard_text_control_default(
    class_name: &str,
    node: &Node,
    desc: &ComponentDesc,
) -> String {
    let body = struct_inits_with_text(node, desc);
    format!("{class_name} {{ {body} }}")
}

/// Helper that emits window click handler wiring.
pub fn emit_click_action(node: &Node, field: &str) -> Result<String, crate::Erro> {
    let mut code = String::new();
    if let Some(h) = layout::event_handler(node, "on_click") {
        let h_name = crate::identificador(&h)?;
        let tail = emit_sync_tail(16);
        code.push_str(&format!(
            // The handler mutates state and then pushes it onto the window.
            // On a retained toolkit the second half is not optional: without
            // it the state changes and the screen never hears about it (#68).
            // `as_weak` is slint's own idiom -- the closure outlives this
            // scope and must not hold the window alive.
            "        {{\n\
             \x20           let form = app.clone();\n\
             \x20           let weak = window.as_weak();\n\
             \x20           window.on_{field}_clicked(move || {{\n\
             \x20               if let Ok(mut f) = form.lock()\n\
             \x20                   && f.form.{field}.enabled\n\
             \x20               {{\n\
             \x20                   f.form.{h_name}();\n\
             \x20               }}\n\
             {tail}\
             \x20           }});\n\
             \x20       }}\n"
        ));
    }
    Ok(code)
}

/// Helper that emits window click callback definition.
pub fn click_callbacks(node: &Node) -> Vec<String> {
    let name = crate::identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
    if layout::event_handler(node, "on_click").is_some() {
        vec![format!("callback {name}_clicked();")]
    } else {
        Vec::new()
    }
}

/// Helper that builds standard visual component structs with common fields.
pub fn standard_control_struct(class_name: &str, desc: &ComponentDesc) -> String {
    let mut fields = common_control_fields();
    fields.extend(catalogue_fields(desc, &["visible", "enabled"]));
    let body = fields.join("\n");
    format!("#[derive(Debug, Clone, Default)]\npub struct {class_name} {{\n{body}\n}}\n")
}

/// Helper that builds standard visual component default inits with common fields.
pub fn standard_control_default(class_name: &str, node: &Node, desc: &ComponentDesc) -> String {
    let mut inits = common_control_inits(node);
    inits.extend(catalogue_inits(node, desc, &["visible", "enabled"]));
    let body = inits.join(", ");
    format!("{class_name} {{ {body} }}")
}

/// Helper for list and item-index extraction.
pub fn extract_items_and_selected(node: &Node) -> (String, String, Vec<String>) {
    let items = match node.props.get("items") {
        Some(v) => extract_string_items(v),
        None => Vec::new(),
    };
    let items_quoted: Vec<String> = items.iter().map(|it| crate::literal(it)).collect();
    let items_slice = items_quoted.join(", ");
    let selected = match node.props.get("item_index") {
        Some(Value::Int(i)) if *i >= 0 => format!("Some({i})"),
        _ => "None".to_string(),
    };
    (items_slice, selected, items)
}

/// Helper for checked-control structs.
pub fn checked_control_struct(class_name: &str, desc: &ComponentDesc) -> String {
    let mut fields = common_control_fields();
    fields.push(FIELD_CHECKED.to_string());
    fields.push(FIELD_TEXT.to_string());
    fields.extend(catalogue_fields(
        desc,
        &["visible", "enabled", "checked", "text"],
    ));
    let body = fields.join("\n");
    format!("#[derive(Debug, Clone, Default)]\npub struct {class_name} {{\n{body}\n}}\n")
}

/// Helper for checked-control defaults.
pub fn checked_control_default(class_name: &str, node: &Node, desc: &ComponentDesc) -> String {
    let mut inits = common_control_inits(node);
    inits.push(init_checked(node));
    inits.push(init_text(node));
    inits.extend(catalogue_inits(
        node,
        desc,
        &["visible", "enabled", "checked", "text"],
    ));
    let body = inits.join(", ");
    format!("{class_name} {{ {body} }}")
}

/// Helper for checked layout properties extraction.
pub fn layout_props_checked(
    node: &Node,
    x: f32,
    y: f32,
) -> Result<(String, String, bool, bool, String), crate::Erro> {
    let name = crate::identificador(node.name())?;
    let caption = layout::text(node);
    let caption_esc = escape_slint_string(&caption);
    let checked = layout::is_checked(node);
    let en = layout::is_enabled(node);
    let pos = layout::position(x, y);
    Ok((name, caption_esc, checked, en, pos))
}

/// Helper for standard rectangle container slint emission.
pub fn emit_simple_rectangle(
    node: &Node,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    style: &str,
) -> Result<String, crate::Erro> {
    let name = crate::identificador(node.name())?;
    let pos = layout::position(x, y);
    Ok(format!(
        "        {name} := Rectangle {{\n            {pos}\n            width: {w:.1}px;\n            height: {h:.1}px;\n{style}        }}\n"
    ))
}

/// Helper for toggled/change event action emission.
/// `value` is what the handler writes into the state field.
///
/// `None` means the callback carries one, as CheckBox and Toggle declare with
/// `callback x_toggled(bool)`, and the closure takes it as `val`. `Some(expr)`
/// means the callback declares no parameter, so the closure takes none either
/// and writes `expr`. RadioButton is the second kind: `callback x_clicked()`
/// carries nothing because a radio button cannot untick itself -- a click
/// always means `true`. Emitting `move |val|` against a parameterless callback
/// is what kept the slint target from compiling at all (#75).
pub fn emit_toggle_action(
    node: &Node,
    field: &str,
    cb_name: &str,
    state_field: &str,
    value: Option<&str>,
) -> Result<String, crate::Erro> {
    let mut calls = String::new();
    for ev in ["on_click", "on_change"] {
        if let Some(h) = layout::event_handler(node, ev) {
            let h_name = crate::identificador(&h)?;
            calls.push_str(&format!("                    f.form.{h_name}();\n"));
        }
    }
    // Every callback pushes the state back onto the window, not only the
    // `clicked` ones. 24 of the 28 callbacks a form registers used to
    // mutate state and stop there, so picking a colour set `selected`
    // and the swatch stayed black: the same retained-mode defect as #68,
    // reached through a different door.
    // Slint's CheckBox, Switch, and custom RadioButton have no `read-only`
    // property; guard the mutation here and let `sync_ui` snap the widget back.
    let lock_open = emit_lock_readonly_open(field, 16);
    let close = emit_lock_sync_close(16);
    Ok(format!(
        "        {{\n            let form = app.clone();\n            let weak = window.as_weak();\n            window.on_{field}_{cb_name}(move {args} {{\n{lock_open}                    f.form.{field}.{state_field} = {escrito};\n{calls}{close}",
        args = if value.is_some() { "||" } else { "|val|" },
        escrito = value.unwrap_or("val")
    ))
}

/// Reads `slint.border-radius` from node props, falling back to `fallback`.
pub fn border_radius_px(node: &Node, fallback: f32) -> String {
    if let Some(v) = node.props.get("slint.border-radius") {
        let val = match v {
            Value::Int(i) => *i as f32,
            Value::Float(f) => *f as f32,
            _ => fallback,
        };
        format!("{val:.1}px")
    } else if fallback.fract() == 0.0 {
        format!("{}px", fallback as i64)
    } else {
        format!("{fallback:.1}px")
    }
}

/// The root properties behind a container's outline and corners: the form's
/// code changes them while the app runs.
pub fn outline_properties(node: &Node, radius: i64) -> Vec<String> {
    let name = crate::identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
    let whole = |key: &str, default: i64| match node.props.get(key) {
        Some(Value::Int(i)) => (*i).max(0),
        _ => default,
    };
    let (own, color) = match node.props.get("border_color") {
        Some(Value::Color(c)) if c.a > 0 => (true, c.to_hex()),
        _ => (false, "transparent".to_string()),
    };
    vec![
        format!(
            "in-out property <length> {name}_border_width: {}px;",
            whole("border_width", 1)
        ),
        format!(
            "in-out property <length> {name}_corner_radius: {}px;",
            whole("corner_radius", radius)
        ),
        format!("in-out property <bool> {name}_own_border: {own};"),
        format!("in-out property <color> {name}_border_color: {color};"),
    ]
}

/// Pushes what [`outline_properties`] declares, as the form holds it now.
pub fn outline_sync(field: &str) -> String {
    format!(
        "        if let Ok(app_guard) = app.lock() {{\n\
         \x20           let c = app_guard.form.{field}.border_color;\n\
         \x20           window.set_{field}_border_width(app_guard.form.{field}.border_width.max(0) as f32);\n\
         \x20           window.set_{field}_corner_radius(app_guard.form.{field}.corner_radius.max(0) as f32);\n\
         \x20           window.set_{field}_own_border(c.a > 0);\n\
         \x20           window.set_{field}_border_color(slint::Color::from_argb_u8(c.a, c.r, c.g, c.b));\n\
         \x20       }}\n"
    )
}

/// The lines of the rectangle that draws the outline; a radius written for
/// slint alone (`slint.border-radius`) wins over `CornerRadius`.
pub fn outline_lines(node: &Node, name: &str) -> String {
    let radius = if node.props.contains_key("slint.border-radius") {
        border_radius_px(node, 0.0)
    } else {
        format!("root.{name}_corner_radius")
    };
    format!(
        "            border-radius: {radius};\n\
         \x20           border-width: root.{name}_border_width;\n\
         \x20           border-color: root.{name}_own_border ? root.{name}_border_color : Palette.border;\n"
    )
}

/// Helper that formats an optional single event handler call inside an action block.
pub fn format_handler_call(node: &Node, event: &str) -> Result<String, crate::Erro> {
    if let Some(h) = layout::event_handler(node, event) {
        let h_name = crate::identificador(&h)?;
        Ok(format!("                    f.form.{h_name}();\n"))
    } else {
        Ok(String::new())
    }
}

/// Helper that emits standard text edit event wiring (on_edited and optional on_change).
pub fn emit_text_edited_action(node: &Node, field: &str) -> Result<String, crate::Erro> {
    let on_change_call = format_handler_call(node, "on_change")?;
    let lock_open = emit_lock_readonly_open(field, 16);
    let close = emit_lock_sync_close(16);
    Ok(format!(
        "        {{\n\
         \x20           let form = app.clone();\n\
         \x20           let weak = window.as_weak();\n\
         \x20           window.on_{field}_edited(move |val| {{\n\
         {lock_open}\
         \x20                   f.form.{field}.text = val.to_string();\n\
         {on_change_call}\
         {close}"
    ))
}

/// Helper that emits the opening Rectangle of a container with standard layout, styling and borders.
/// The radio dot: a ring, a filled centre when chosen, drawn at `indent`.
///
/// slint 1.9 ships no `RadioButton`, so both the standalone component and
/// the options inside a `RadioGroup` build one out of Rectangles. They were
/// two copies of the same markup until the duplication gate said so, which
/// also meant the vertical-centring fix had to be made twice.
///
/// The `VerticalLayout` is not decoration: a fixed-height child of a
/// `HorizontalLayout` is NOT centred vertically, so without it the 16px dot
/// rides at the top of the row while its label sits in the middle.
/// The tail every callback needs: push the mutated state back onto the
/// window.
///
/// slint is RETAINED -- the screen keeps what it was last given -- so a
/// handler that only mutates state leaves the window showing the old value.
/// A generated form registers 28 callbacks and 4 of them used to re-sync,
/// which is why picking a colour set `selected` and the swatch stayed black.
///
/// `as_weak` is slint's own idiom: the closure outlives this scope and must
/// not hold the window alive.
pub fn emit_sync_tail(indent: usize) -> String {
    let p = " ".repeat(indent);
    let mut out = String::new();
    out.push_str(&format!("{p}if let Some(window) = weak.upgrade() {{\n"));
    out.push_str(&format!("{p}    sync_ui(&window, &form);\n"));
    out.push_str(&format!("{p}}}\n"));
    out
}

/// Opening lines of a callback's `form.lock()` + `enabled && !readonly` guard, drawn at `indent`.
pub fn emit_lock_readonly_open(field: &str, indent: usize) -> String {
    emit_lock_readonly_open_binding(field, "mut f", indent)
}

/// Same as [`emit_lock_readonly_open`], letting callers choose the lock binding
/// (for example `"f"` when an unwired callback only reads `.readonly` and would
/// otherwise trigger `unused_mut`).
pub fn emit_lock_readonly_open_binding(field: &str, binding: &str, indent: usize) -> String {
    let p = " ".repeat(indent);
    let mut out = String::new();
    out.push_str(&format!("{p}if let Ok({binding}) = form.lock()\n"));
    out.push_str(&format!("{p}    && f.form.{field}.enabled\n"));
    out.push_str(&format!("{p}    && !f.form.{field}.readonly\n"));
    out.push_str(&format!("{p}{{\n"));
    out
}

/// Closing lines of a callback's `form.lock()` block followed by `sync_ui` and
/// the outer callback/scope braces, aligned to the lock block at `indent`.
pub fn emit_lock_sync_close(indent: usize) -> String {
    let p = " ".repeat(indent);
    let tail = emit_sync_tail(indent);
    let cb_indent = " ".repeat(indent.saturating_sub(4));
    let block_indent = " ".repeat(indent.saturating_sub(8));
    format!("{p}}}\n{tail}{cb_indent}}});\n{block_indent}}}\n")
}

/// Emits a Slint callback closure guarded by `f.form.{field}.enabled`, running
/// `body` under the lock and re-syncing the window afterward.
pub fn emit_enabled_callback_action(field: &str, cb_name: &str, args: &str, body: &str) -> String {
    let close = emit_lock_sync_close(16);
    format!(
        "        {{\n\
         \x20           let form = app.clone();\n\
         \x20           let weak = window.as_weak();\n\
         \x20           window.on_{field}_{cb_name}(move {args} {{\n\
         \x20               if let Ok(mut f) = form.lock()\n\
         \x20                   && f.form.{field}.enabled\n\
         \x20               {{\n\
         {body}\
         {close}"
    )
}

/// Declares the root `<int>` property carrying a list/tree control's initial
/// `item_index` (or `-1` when unset/negative).
pub fn selected_index_property(node: &Node, suffix: &str) -> String {
    let name = crate::identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
    let selected_idx = match node.props.get("item_index") {
        Some(Value::Int(i)) if *i >= 0 => *i,
        _ => -1,
    };
    format!("in-out property <int> {name}_{suffix}: {selected_idx};")
}

/// Declares the root `<string>` property carrying an editable control's text.
pub fn text_property(node: &Node) -> Vec<String> {
    let name = crate::identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
    let text = layout::text(node);
    let text_esc = escape_slint_string(&text);
    vec![format!(
        "in-out property <string> {name}_text: \"{text_esc}\";"
    )]
}

/// Pushes an editable control's `text` field onto its Slint root property when
/// it differs from the window's current text.
pub fn emit_text_sync(field: &str) -> String {
    format!(
        "        if let Ok(app_guard) = app.lock()\n\
         \x20           && window.get_{field}_text().as_str() != app_guard.form.{field}.text\n\
         \x20       {{\n\
         \x20           window.set_{field}_text(app_guard.form.{field}.text.as_str().into());\n\
         \x20       }}\n"
    )
}

pub fn emit_radio_dot(indent: usize, checked_expr: &str) -> String {
    let p = " ".repeat(indent);
    let mut out = String::new();
    out.push_str(&format!("{p}VerticalLayout {{\n"));
    out.push_str(&format!("{p}    alignment: center;\n"));
    out.push_str(&format!("{p}    Rectangle {{\n"));
    out.push_str(&format!("{p}        width: 16px;\n"));
    out.push_str(&format!("{p}        height: 16px;\n"));
    out.push_str(&format!("{p}        border-radius: 8px;\n"));
    out.push_str(&format!("{p}        border-width: 1px;\n"));
    out.push_str(&format!("{p}        border-color: Palette.border;\n"));
    out.push_str(&format!("{p}        background: transparent;\n"));
    // Use Slint's conditional element (`if <expr> : Rectangle`) instead of a
    // nested `visible:` property: `form.rs` rewrites every `visible:` line in
    // an emitted block onto the outer element, which would hide the entire
    // unchecked RadioButton or RadioGroup.
    out.push_str(&format!("{p}        if {checked_expr} : Rectangle {{\n"));
    out.push_str(&format!("{p}            width: 8px;\n"));
    out.push_str(&format!("{p}            height: 8px;\n"));
    out.push_str(&format!("{p}            border-radius: 4px;\n"));
    out.push_str(&format!(
        "{p}            background: Palette.accent-background;\n"
    ));
    out.push_str(&format!("{p}        }}\n"));
    out.push_str(&format!("{p}    }}\n"));
    out.push_str(&format!("{p}}}\n"));
    out
}

/// The background of a control's OUTER surface, honouring `ParentColor`.
///
/// Every component used to write its own `background:` line, so the RAD
/// parenting rule had 20 places to be forgotten -- and slint forgot it in
/// all of them. With the switch ON the control must paint the theme surface
/// (letting the form behind it read through); with it OFF and a real colour,
/// it paints what the designer chose.
///
/// `fallback` is the theme token this control used before, so turning the
/// rule on changes nothing for a form that never set a colour.
///
/// This is for the OUTER rectangle only. A chip's accent fill or a grid's
/// alternating row are decoration, not the control's background, and they
/// keep their own tokens.
pub fn surface(node: &Node, fallback: &str) -> String {
    if crate::targets::shared::parenting::paints_own_background(node)
        && let Some(crawrad_ir::Value::Color(c)) = node.props.get("color")
    {
        return c.to_hex();
    }
    fallback.to_string()
}

pub fn emit_container_header(
    node: &Node,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    border_radius_fallback: f32,
    clip: bool,
) -> Result<String, crate::Erro> {
    emit_container_header_on(
        node,
        x,
        y,
        w,
        h,
        ContainerSurface {
            border_radius_fallback,
            clip,
            fallback_token: "Palette.alternate-background",
        },
    )
}

/// `emit_container_header` with the surface token spelled out.
///
/// A container that wraps one of slint's own widgets -- a `ComboBox`, a
/// `LineEdit` -- must sit on the SAME token that widget paints itself with,
/// or the control reads as two colours with a strip of container showing
/// beside the field. Those pass `Palette.control-background`.
pub struct ContainerSurface<'a> {
    pub border_radius_fallback: f32,
    pub clip: bool,
    /// What the container paints when the form chose no colour of its own.
    pub fallback_token: &'a str,
}

pub fn emit_container_header_on(
    node: &Node,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    style: ContainerSurface<'_>,
) -> Result<String, crate::Erro> {
    let name = crate::identificador(node.name())?;
    let pos = layout::position(x, y);
    let vis = layout::is_visible(node);
    let br = border_radius_px(node, style.border_radius_fallback);
    // PARENTING lives in `surface`; the token here is what a container falls
    // back to when the form chose no colour.
    let surface_value = surface(node, style.fallback_token);
    let mut s = format!(
        "        {name} := Rectangle {{\n\
         \x20           {pos}\n\
         \x20           width: {w:.1}px;\n\
         \x20           height: {h:.1}px;\n\
         \x20           border-width: 1px;\n\
         \x20           border-color: Palette.border;\n\
         \x20           border-radius: {br};\n\
         \x20           background: {surface_value};\n"
    );
    if style.clip {
        s.push_str("            clip: true;\n");
    }
    if !vis {
        s.push_str("            visible: false;\n");
    }
    Ok(s)
}

/// Helper that extracts min and max float values from a node's props.
pub fn extract_min_max_f32(node: &Node, def_min: f32, def_max: f32) -> (f32, f32) {
    let min = match node.props.get("min") {
        Some(Value::Int(i)) => *i as f32,
        Some(Value::Float(f)) => *f as f32,
        _ => def_min,
    };
    let max = match node.props.get("max") {
        Some(Value::Int(i)) => *i as f32,
        Some(Value::Float(f)) => *f as f32,
        _ => def_max,
    };
    (min, max)
}

/// Helper that emits window return/accepted handler wiring.
pub fn emit_return_action(node: &Node, field: &str) -> Result<String, crate::Erro> {
    if let Some(h) = layout::event_handler(node, "on_return") {
        let h_name = crate::identificador(&h)?;
        let tail = emit_sync_tail(16);
        Ok(format!(
            "        {{\n\
             \x20           let form = app.clone();\n\
             \x20           let weak = window.as_weak();\n\
             \x20           window.on_{field}_accepted(move || {{\n\
             \x20               if let Ok(mut f) = form.lock()\n\
             \x20                   && f.form.{field}.enabled\n\
             \x20               {{\n\
             \x20                   f.form.{h_name}();\n\
             \x20               }}\n\
             {tail}\
             \x20           }});\n\
             \x20       }}\n"
        ))
    } else {
        Ok(String::new())
    }
}

/// Helper that emits a `TouchArea` at `indent` spaces bound to
/// `root.{name}_enabled`, with `body` lines inside.
pub fn emit_enabled_touch_area(indent: usize, name: &str, body: &str) -> String {
    let p = " ".repeat(indent);
    format!(
        "{p}TouchArea {{\n\
         {p}    enabled: root.{name}_enabled;\n\
         {body}\
         {p}}}\n"
    )
}

/// Helper that emits TouchArea click block if on_click handler exists.
pub fn emit_touch_area_click(name: &str) -> String {
    emit_enabled_touch_area(
        12,
        name,
        &format!("                clicked => {{ root.{name}_clicked(); }}\n"),
    )
}

/// Helper that formats the base Rectangle opening with position and dimensions.
pub fn emit_rectangle_header(
    node: &Node,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) -> Result<String, crate::Erro> {
    let name = crate::identificador(node.name())?;
    let pos = layout::position(x, y);
    Ok(format!(
        "        {name} := Rectangle {{\n\
         \x20           {pos}\n\
         \x20           width: {w:.1}px;\n\
         \x20           height: {h:.1}px;\n"
    ))
}

/// Helper that emits horizontal layout header with position and dimensions.
pub fn emit_horizontal_layout_header(
    node: &Node,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) -> Result<String, crate::Erro> {
    let name = crate::identificador(node.name())?;
    let pos = layout::position(x, y);
    Ok(format!(
        "        {name} := HorizontalLayout {{\n\
         \x20           {pos}\n\
         \x20           width: {w:.1}px;\n\
         \x20           height: {h:.1}px;\n"
    ))
}
