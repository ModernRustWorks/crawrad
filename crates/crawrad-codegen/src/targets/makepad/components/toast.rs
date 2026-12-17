//! Makepad component implementation for `Toast`.

use super::codegen::MakepadComponentCodegen;
use crate::identificador;
use crate::targets::makepad::layout;
use crawrad_ir::{Document, Node, Value};

pub struct ToastCodegen;

impl MakepadComponentCodegen for ToastCodegen {
    fn class(&self) -> &'static str {
        "Toast"
    }

    fn struct_definition(&self) -> String {
        "#[derive(Debug, Clone)]\n\
         pub struct Toast {\n\
         \x20   pub text: String,\n\
         \x20   pub action: String,\n\
         \x20   pub duration: i64,\n\
         \x20   pub source_id: u64,\n\
         }\n\n\
         impl Default for Toast {\n\
         \x20   fn default() -> Self {\n\
         \x20       Self {\n\
         \x20           text: String::new(),\n\
         \x20           action: String::new(),\n\
         \x20           duration: 3,\n\
         \x20           source_id: crawrad_runtime::toast::next_id(),\n\
         \x20       }\n\
         \x20   }\n\
         }\n\n\
         impl Toast {\n\
         \x20   /// Shows a toast notification with `text`, replacing any active toast.\n\
         \x20   pub fn show(&mut self, text: impl Into<String>) {\n\
         \x20       let msg = text.into();\n\
         \x20       self.text = msg.clone();\n\
         \x20       crawrad_runtime::toast::show(\n\
         \x20           self.source_id,\n\
         \x20           msg,\n\
         \x20           &self.action,\n\
         \x20           self.duration.max(1) as f64,\n\
         \x20       );\n\
         \x20   }\n\
         }\n"
        .to_string()
    }

    fn emit_default(&self, node: &Node) -> String {
        let text = match node.props.get("text") {
            Some(Value::Str(s)) => s.as_str(),
            _ => "",
        };
        let action = match node.props.get("action") {
            Some(Value::Str(s)) => s.as_str(),
            _ => "",
        };
        let duration = match node.props.get("duration") {
            Some(Value::Int(i)) => *i,
            _ => 3,
        };
        format!(
            "Toast {{ text: {}.to_string(), action: {}.to_string(), duration: {duration}, source_id: crawrad_runtime::toast::next_id() }}",
            crate::literal(text),
            crate::literal(action)
        )
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        format!(
            "        let _ = (&self.form.{field}.text, &self.form.{field}.action, self.form.{field}.duration);\n"
        )
    }

    fn emit_actions(
        &self,
        _doc: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        // Taken even with nothing wired: a press left pending would run the
        // action pass again on every event.
        let take = format!("crawrad_runtime::toast::take_action(self.form.{field}.source_id)");
        Ok(match layout::handler(node, "on_action") {
            Some(h) => format!(
                "        if {take} {{\n            self.form.{}();\n        }}\n",
                identificador(&h)?
            ),
            None => format!("        let _ = {take};\n"),
        })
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
