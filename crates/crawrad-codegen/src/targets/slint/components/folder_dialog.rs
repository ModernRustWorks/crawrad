//! Slint component implementation for `FolderDialog`.

use super::codegen::SlintComponentCodegen;
use super::util;
use crawrad_ir::Node;

pub struct FolderDialogCodegen;

impl SlintComponentCodegen for FolderDialogCodegen {
    fn class(&self) -> &'static str {
        "FolderDialog"
    }

    fn emits_slint_element(&self) -> bool {
        false
    }

    fn struct_definition(&self) -> String {
        let desc = crawrad_registry::components::folder_dialog();
        let body = util::catalogue_fields(&desc, &[]).join("\n");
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
        let req = crawrad_runtime_slint::FileDialogRequest {{
            title: self.title.clone(),
            initial_dir: start.clone(),
            ..Default::default()
        }};
        let Some(path) = crawrad_runtime_slint::pick_folder(&req) else {{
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
        let desc = crawrad_registry::components::folder_dialog();
        let body = util::catalogue_inits(node, &desc, &[]).join(", ");
        format!("FolderDialog {{ {body} }}")
    }
}
