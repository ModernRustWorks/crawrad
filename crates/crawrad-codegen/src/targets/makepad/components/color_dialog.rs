//! Makepad component implementation for `ColorDialog`.

use super::codegen::MakepadComponentCodegen;
use crate::identificador;
use crate::targets::makepad::state;
use crawrad_ir::{Document, Node};

pub struct ColorDialogCodegen;

impl MakepadComponentCodegen for ColorDialogCodegen {
    fn class(&self) -> &'static str {
        "ColorDialog"
    }

    fn struct_definition(&self) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("ColorDialog").expect("ColorDialog desc");
        let fields = state::fields_of(desc);
        let body = crate::targets::makepad::state::struct_lines(&fields);
        format!(
            r#"#[derive(Debug, Clone, Default)]
pub struct ColorDialog {{
{body}
}}

impl ColorDialog {{
    /// Opens the colour window on `color`; the answer arrives in `color`,
    /// `modal_result` and `OnClose`.
    pub fn execute(&mut self) {{
        self.answer.open(&self.title, self.color.into());
    }}
}}
"#
        )
    }

    fn emit_default(&self, node: &Node) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("ColorDialog").expect("ColorDialog desc");
        let mut inits: Vec<String> = state::inits_of(node, desc)
            .iter()
            .map(|(n, v)| format!("{n}: {v}"))
            .collect();
        inits.push("modal_result: ModalResult::None".to_string());
        inits.push("answer: crawrad_runtime::color_dialog::PendingColor::default()".to_string());
        format!("ColorDialog {{ {} }}", inits.join(", "))
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, _field: &str) -> String {
        String::new()
    }

    fn emit_actions(
        &self,
        _doc: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        let on_close_stmt = match node.events.get("on_close").filter(|h| !h.trim().is_empty()) {
            Some(h) => format!("\n            self.form.{}();", identificador(h)?),
            None => String::new(),
        };
        Ok(format!(
            "        if let Some((r, color)) = self.form.{field}.answer.take() {{\n\
             \x20           self.form.{field}.modal_result = ModalResult::from_i32(r.as_i32()).unwrap_or_default();\n\
             \x20           self.form.{field}.color = color.into();{on_close_stmt}\n\
             \x20       }}\n"
        ))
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
