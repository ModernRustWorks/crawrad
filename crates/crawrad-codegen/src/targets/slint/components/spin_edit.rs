//! Slint component implementation for `SpinEdit`.

use super::{codegen::SlintComponentCodegen, util};
use crate::{identificador, targets::slint::layout};
use crawrad_ir::{Document, Node, Value};

pub struct SpinEditCodegen;

impl SlintComponentCodegen for SpinEditCodegen {
    fn class(&self) -> &'static str {
        "SpinEdit"
    }

    fn struct_definition(&self) -> String {
        struct_definition()
    }

    fn emit_default(&self, node: &Node) -> String {
        emit_default(node)
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        format!(
            "        if let Ok(app_guard) = app.lock() {{\n\
             \x20           window.set_{field}_value(app_guard.form.{field}.value as i32);\n\
             \x20       }}\n"
        )
    }

    fn emit_actions(
        &self,
        // target doc
        _doc: &Document,
        node: &Node,
        // field name
        field: &str,
        // emitted nodes
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        emit_actions(node, field)
    }

    fn emit_slint(
        &self,
        // target doc
        _doc: &Document,
        _reg: &crawrad_registry::Registry,
        // target node
        node: &Node,
        // coords
        x: f32,
        y: f32,
        // dimensions
        w: f32,
        // height
        h: f32,
    ) -> Result<String, crate::Erro> {
        emit_slint(node, x, y, w, h)
    }

    fn slint_callbacks(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        vec![format!("callback {name}_edited(int);")]
    }

    fn slint_properties(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        let val = match node.props.get("value") {
            Some(Value::Int(i)) => *i,
            _ => 0,
        };
        vec![format!("in-out property <int> {name}_value: {val};")]
    }

    fn std_widgets(&self) -> &'static [&'static str] {
        &["SpinBox"]
    }
}

pub fn struct_definition() -> String {
    let desc = crawrad_registry::components::spin_edit();
    let mut fields = util::common_control_fields();
    fields.extend(util::catalogue_fields(&desc, &["visible", "enabled"]));
    let body = fields.join("\n");
    format!("#[derive(Debug, Clone, Default)]\npub struct SpinEdit {{\n{body}\n}}\n")
}

pub fn emit_default(node: &Node) -> String {
    let mut inits = util::common_control_inits(node);
    let desc = crawrad_registry::components::spin_edit();
    inits.extend(util::catalogue_inits(node, &desc, &["visible", "enabled"]));
    let body = inits.join(", ");
    format!("SpinEdit {{ {body} }}")
}

pub fn emit_actions(node: &Node, field: &str) -> Result<String, crate::Erro> {
    let on_change_call = util::format_handler_call(node, "on_change")?;
    let tail = util::emit_sync_tail(16);
    // Slint's `SpinBox` widget has no `read-only` property at all. Refuse
    // edits in the callback when `readonly` is true and let `sync_ui` snap
    // `value` (and its inner text display) back to the stored Rust state.
    Ok(format!(
        "        {{\n\
         \x20           let form = app.clone();\n\
         \x20           let weak = window.as_weak();\n\
         \x20           window.on_{field}_edited(move |val| {{\n\
         \x20               if let Ok(mut f) = form.lock()\n\
         \x20                   && !f.form.{field}.readonly\n\
         \x20               {{\n\
         \x20                   f.form.{field}.value = val as i64;\n\
         {on_change_call}\
         \x20               }}\n\
         {tail}\
         \x20           }});\n\
         \x20       }}\n"
    ))
}

pub fn emit_slint(node: &Node, x: f32, y: f32, w: f32, h: f32) -> Result<String, crate::Erro> {
    let name = identificador(node.name())?;
    let min_val = match node.props.get("min_value") {
        Some(Value::Int(i)) => *i,
        _ => 0,
    };
    let max_val = match node.props.get("max_value") {
        Some(Value::Int(i)) => *i,
        _ => 100,
    };
    let en = layout::is_enabled(node);
    let pos = layout::position(x, y);

    // Slint's `SpinBox` widget has no `read-only` property at all. Bind `value`
    // two-way to a root property so the Rust callback can refuse edits when
    // `readonly` is true and `sync_ui` restores the displayed value without greying out.
    let mut out = String::new();
    out.push_str(&format!("        {name} := SpinBox {{\n"));
    out.push_str(&format!("            {pos}\n"));
    out.push_str(&format!("            width: {w:.1}px;\n"));
    out.push_str(&format!("            height: {h:.1}px;\n"));
    out.push_str(&format!("            minimum: {min_val};\n"));
    out.push_str(&format!("            maximum: {max_val};\n"));
    out.push_str(&format!("            value <=> root.{name}_value;\n"));
    if !en {
        out.push_str("            enabled: false;\n");
    }
    out.push_str(&format!(
        "            edited(val) => {{ root.{name}_edited(val); }}\n"
    ));
    out.push_str("        }\n");
    Ok(out)
}
