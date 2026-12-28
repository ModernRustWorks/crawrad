//! Slint component implementation for `OpenDialog`.

use super::codegen::SlintComponentCodegen;
use super::util;
use crawrad_ir::Node;

pub struct OpenDialogCodegen;

impl SlintComponentCodegen for OpenDialogCodegen {
    fn class(&self) -> &'static str {
        "OpenDialog"
    }

    fn emits_slint_element(&self) -> bool {
        false
    }

    fn struct_definition(&self) -> String {
        let desc = crawrad_registry::components::open_dialog();
        let mut fields = vec![
            "    pub file_name: String,".to_string(),
            "    pub files: Vec<String>,".to_string(),
        ];
        fields.extend(util::catalogue_fields(&desc, &["file_name", "files"]));
        let body = fields.join("\n");
        format!(
            "#[derive(Debug, Clone, Default)]\n\
             pub struct OpenDialog {{\n\
             {body}\n\
             }}\n\n\
             impl OpenDialog {{\n\
             \x20   pub fn execute(&mut self) -> bool {{\n\
             \x20       let req = crawrad_runtime_slint::FileDialogRequest {{\n\
             \x20           title: self.title.clone(),\n\
             \x20           filter: self.filter.clone(),\n\
             \x20           initial_dir: self.initial_dir.clone(),\n\
             \x20           file_name: self.file_name.clone(),\n\
             \x20           default_ext: self.default_ext.clone(),\n\
             \x20           multi: self.multi_select,\n\
             \x20       }};\n\
             \x20       let Some(paths) = crawrad_runtime_slint::pick_open(&req) else {{\n\
             \x20           return false;\n\
             \x20       }};\n\
             \x20       self.files = paths.iter().map(|p| p.to_string_lossy().into_owned()).collect();\n\
             \x20       self.file_name = self.files.first().cloned().unwrap_or_default();\n\
             \x20       true\n\
             \x20   }}\n\
             }}\n"
        )
    }

    fn emit_default(&self, node: &Node) -> String {
        let desc = crawrad_registry::components::open_dialog();
        let mut inits = vec![
            "file_name: String::new()".to_string(),
            "files: Vec::new()".to_string(),
        ];
        inits.extend(util::catalogue_inits(node, &desc, &["file_name", "files"]));
        let body = inits.join(", ");
        format!("OpenDialog {{ {body} }}")
    }
}
