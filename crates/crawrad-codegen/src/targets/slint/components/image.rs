//! Slint component implementation for `Image`.

use super::codegen::SlintComponentCodegen;
use super::util;
use crate::identificador;
use crate::targets::slint::layout;
use crawrad_ir::{Document, Node, Value};

pub struct ImageCodegen;

impl SlintComponentCodegen for ImageCodegen {
    fn class(&self) -> &'static str {
        "Image"
    }

    fn struct_definition(&self) -> String {
        util::standard_control_struct("Image", &crawrad_registry::components::image())
    }

    fn emit_default(&self, node: &Node) -> String {
        util::standard_control_default("Image", node, &crawrad_registry::components::image())
    }

    fn emit_slint(
        &self,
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
        let name = identificador(node.name())?;
        let pos = layout::position(x, y);
        Ok(format!(
            "        {name} := Rectangle {{\n\
             \x20           {pos}\n\
             \x20           width: {w:.1}px;\n\
             \x20           height: {h:.1}px;\n\
             \x20           border-radius: root.{name}_corner_radius;\n\
             \x20           clip: true;\n\
             \x20           Image {{ width: 100%; height: 100%; image-fit: contain; }}\n\
             \x20       }}\n"
        ))
    }

    fn slint_properties(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        let radius = match node.props.get("corner_radius") {
            Some(Value::Int(i)) => (*i).max(0),
            _ => 0,
        };
        vec![format!(
            "in-out property <length> {name}_corner_radius: {radius}px;"
        )]
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        format!(
            "        if let Ok(app_guard) = app.lock() {{\n\
             \x20           window.set_{field}_corner_radius(app_guard.form.{field}.corner_radius.max(0) as f32);\n\
             \x20       }}\n"
        )
    }
}
