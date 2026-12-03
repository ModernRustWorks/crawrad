//! Slint component implementation for `CheckBox`.

use super::{codegen::SlintComponentCodegen, util};
use crate::identificador;
use crawrad_ir::{Document, Node};

pub struct CheckBoxCodegen;

impl SlintComponentCodegen for CheckBoxCodegen {
    fn class(&self) -> &'static str {
        "CheckBox"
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
             \x20           window.set_{field}_checked(app_guard.form.{field}.checked);\n\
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
        vec![format!("callback {name}_toggled(bool);")]
    }

    fn slint_properties(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        let checked = crate::targets::slint::layout::is_checked(node);
        vec![format!("in-out property <bool> {name}_checked: {checked};")]
    }

    fn std_widgets(&self) -> &'static [&'static str] {
        &["CheckBox"]
    }
}

pub fn struct_definition() -> String {
    let desc = crawrad_registry::components::check_box();
    util::checked_control_struct("CheckBox", &desc)
}

pub fn emit_default(node: &Node) -> String {
    let desc = crawrad_registry::components::check_box();
    util::checked_control_default("CheckBox", node, &desc)
}

pub fn emit_actions(node: &Node, field: &str) -> Result<String, crate::Erro> {
    util::emit_toggle_action(node, field, "toggled", "checked", None)
}

pub fn emit_slint(node: &Node, x: f32, y: f32, w: f32, h: f32) -> Result<String, crate::Erro> {
    let (name, caption_esc, _checked, en, pos) = util::layout_props_checked(node, x, y)?;

    // Slint's `CheckBox` widget has no `read-only` property. Bind `checked`
    // two-way to a root property so the Rust callback can refuse toggles when
    // `readonly` is true and `sync_ui` snaps the checkbox back without greying it out.
    let mut out = String::new();
    out.push_str(&format!("        {name} := CheckBox {{\n"));
    out.push_str(&format!("            {pos}\n"));
    out.push_str(&format!("            width: {w:.1}px;\n"));
    out.push_str(&format!("            height: {h:.1}px;\n"));
    out.push_str(&format!("            text: \"{caption_esc}\";\n"));
    out.push_str(&format!("            checked <=> root.{name}_checked;\n"));
    if !en {
        out.push_str("            enabled: false;\n");
    }
    out.push_str(&format!(
        "            toggled => {{ root.{name}_toggled(self.checked); }}\n"
    ));
    out.push_str("        }\n");
    Ok(out)
}
