//! Makepad component implementation for `PopupMenu`.

use super::codegen::MakepadComponentCodegen;
use crate::targets::makepad::{menus, state};
use crawrad_ir::{Document, Node};

pub struct PopupMenuCodegen;

impl MakepadComponentCodegen for PopupMenuCodegen {
    fn class(&self) -> &'static str {
        "PopupMenu"
    }

    fn struct_definition(&self) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("PopupMenu").expect("PopupMenu desc");
        let fields = state::fields_of(desc);
        let body = crate::targets::makepad::state::struct_lines(&fields);
        format!(
            "#[derive(Debug, Clone, Default)]\npub struct PopupMenu {{\n{body}\n\
             \x20   asked: Option<(f32, f32)>,\n}}\n\n\
             impl PopupMenu {{\n\
             \x20   /// Opens the menu at a point of the form, as a right click there does.\n\
             \x20   pub fn popup(&mut self, x: f32, y: f32) {{\n\
             \x20       self.asked = Some((x, y));\n\
             \x20   }}\n}}\n"
        )
    }

    fn emit_default(&self, node: &Node) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("PopupMenu").expect("PopupMenu desc");
        let inits = state::inits_of(node, desc);
        let body = inits
            .iter()
            .map(|(n, v)| format!("{n}: {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        let comma = if body.is_empty() { "" } else { ", " };
        format!("PopupMenu {{ {body}{comma}asked: None }}")
    }

    fn emit_sync(&self, doc: &Document, node: &Node, field: &str) -> String {
        // a name that is no identifier was refused before any sync is written
        let open = menus::popup_asked(doc, node).unwrap_or_default();
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("PopupMenu").expect("PopupMenu desc");
        let fields = state::fields_of(desc);
        if fields.is_empty() {
            return open;
        }
        let reads = fields
            .iter()
            .map(|(f, _)| format!("&self.form.{field}.{f}"))
            .collect::<Vec<_>>()
            .join(", ");
        // one field is no tuple (`unused_parens`)
        if fields.len() == 1 {
            format!("        let _ = {reads};\n{open}")
        } else {
            format!("        let _ = ({reads});\n{open}")
        }
    }

    fn emit_actions(
        &self,
        _doc: &Document,
        _node: &Node,
        _field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        Ok(String::new())
    }

    fn emit_dsl(
        &self,
        _doc: &Document,
        _reg: &crawrad_registry::Registry,
        _node: &Node,
        _x: f32,
        _y: f32,
        _w: f32,
        _h: f32,
    ) -> Result<String, crate::Erro> {
        Ok(String::new())
    }
}
