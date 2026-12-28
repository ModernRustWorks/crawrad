//! Makepad component implementation for `FolderDialog`.

use super::codegen::MakepadComponentCodegen;
use crate::targets::makepad::state;
use crawrad_ir::{Document, Node};

pub struct FolderDialogCodegen;

impl MakepadComponentCodegen for FolderDialogCodegen {
    fn class(&self) -> &'static str {
        "FolderDialog"
    }

    fn struct_definition(&self) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("FolderDialog").expect("FolderDialog desc");
        let fields = state::fields_of(desc);
        let body = crate::targets::makepad::state::struct_lines(&fields);
        format!(
            r#"#[derive(Debug, Clone, Default)]
pub struct FolderDialog {{
{body}
}}

impl FolderDialog {{
    /// Opens the system folder dialog; `true` when a folder was chosen
    /// (`folder`).
    pub fn execute(&mut self) -> bool {{
        let start = if self.folder.is_empty() {{ &self.initial_dir }} else {{ &self.folder }};
        let req = crawrad_runtime::file_dialog::FileDialogRequest {{
            title: self.title.clone(),
            initial_dir: start.clone(),
            ..Default::default()
        }};
        let Some(path) = crawrad_runtime::file_dialog::pick_folder(&req) else {{
            return false;
        }};
        self.folder = path.to_string_lossy().into_owned();
        true
    }}
}}
"#
        )
    }

    fn emit_default(&self, node: &Node) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("FolderDialog").expect("FolderDialog desc");
        let inits: Vec<String> = state::inits_of(node, desc)
            .iter()
            .map(|(n, v)| format!("{n}: {v}"))
            .collect();
        format!("FolderDialog {{ {} }}", inits.join(", "))
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, _field: &str) -> String {
        String::new()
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
