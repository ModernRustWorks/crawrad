//! Slint component implementation for `RadioButton`.

use super::{codegen::SlintComponentCodegen, util};
use crate::identificador;
use crawrad_ir::{Document, Node};

pub struct RadioButtonCodegen;

impl SlintComponentCodegen for RadioButtonCodegen {
    fn class(&self) -> &'static str {
        "RadioButton"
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
        vec![format!("callback {name}_clicked();")]
    }

    fn slint_properties(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        let checked = crate::targets::slint::layout::is_checked(node);
        vec![format!("in-out property <bool> {name}_checked: {checked};")]
    }
}

pub fn struct_definition() -> String {
    let desc = crawrad_registry::components::radio_button();
    util::checked_control_struct("RadioButton", &desc)
}

pub fn emit_default(node: &Node) -> String {
    let desc = crawrad_registry::components::radio_button();
    util::checked_control_default("RadioButton", node, &desc)
}

pub fn emit_actions(node: &Node, field: &str) -> Result<String, crate::Erro> {
    // `callback x_clicked()` carries no value: a radio button cannot untick
    // itself, so a click always means `true`.
    util::emit_toggle_action(node, field, "clicked", "checked", Some("true"))
}

pub fn emit_slint(node: &Node, x: f32, y: f32, w: f32, h: f32) -> Result<String, crate::Erro> {
    let (name, caption_esc, _checked, en, pos) = util::layout_props_checked(node, x, y)?;

    // Slint 1.9 has no built-in `RadioButton` widget or `read-only` property;
    // drive the inner dot from `root.{name}_checked` and refuse clicks in the
    // Rust callback when `readonly` is true so appearance stays normal.
    let mut out = String::new();
    out.push_str(&format!("        {name} := HorizontalLayout {{\n"));
    out.push_str(&format!("            {pos}\n"));
    out.push_str(&format!("            width: {w:.1}px;\n"));
    out.push_str(&format!("            height: {h:.1}px;\n"));
    out.push_str("            spacing: 6px;\n");
    // A fixed-height child of a HorizontalLayout is NOT centred vertically:
    // the dot sat at the top of a 44px row while the label sat in the middle.
    // Wrapping it in a layout that centres is what puts them on one line.
    out.push_str(&util::emit_radio_dot(12, &format!("root.{name}_checked")));
    out.push_str("            Text {\n");
    out.push_str(&format!("                text: \"{caption_esc}\";\n"));
    out.push_str("                vertical-alignment: center;\n");
    if !en {
        out.push_str("                color: Palette.foreground.darker(0.4);\n");
    }
    out.push_str("            }\n");
    out.push_str("            TouchArea {\n");
    out.push_str(&format!(
        "                clicked => {{ root.{name}_clicked(); }}\n"
    ));
    out.push_str("            }\n");
    out.push_str("        }\n");
    Ok(out)
}
