//! What the templates of the Examples category have in common: a form drawn in the IDE, the
//! code of its handlers, and the sources the person owns.

use std::borrow::Cow;
use std::path::Path;

use crawrad_codegen::{AlvoGerador, dependencias::Dependencia};

use crate::project_template::write_file;

/// A finished program, ready to be written as a new project.
pub(crate) struct Example {
    /// The `.crawform`, as the IDE saved it.
    pub form: &'static str,
    /// The code of the form, from its first `use`.
    pub form_code: &'static str,
    /// The other files, by their path in the project.
    pub sources: Vec<(&'static str, Cow<'static, str>)>,
    /// The crates it is written with, besides the ones of every form.
    pub crates: Vec<Dependencia>,
}

impl Example {
    /// Writes the project to `folder`, with `title` in its window.
    ///
    /// # Errors
    ///
    /// The file that could not be written, in words for the dialog.
    pub(crate) fn write(
        &self,
        folder: &Path,
        name: &str,
        template_id: &str,
        title: &str,
    ) -> Result<(), String> {
        let makepad = AlvoGerador::Makepad;
        let manifest = crawrad_codegen::dependencias::cargo_toml_at(
            folder,
            name,
            makepad,
            true,
            false,
            &self.crates,
        );
        write_file(folder, "Cargo.toml", manifest)?;
        let main_rs = crawrad_codegen::scaffold::scaffold_main_rs(makepad, name, template_id);
        write_file(folder, "src/main.rs", main_rs)?;

        let mut doc = crawrad_ir::Document::from_json(self.form)
            .map_err(|e| format!("Failed to read the form of the template: {e}"))?;
        if let Some(root) = doc.node_mut(&doc.root.clone()) {
            root.set_text(title);
        }
        for (path, source) in &self.sources {
            if let Some(parent) = folder.join(path).parent() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    format!("Could not create directory '{}': {e}", parent.display())
                })?;
            }
            write_file(folder, path, source.as_bytes())?;
        }
        doc.save(folder.join("src").join("form_main.crawform"))
            .map_err(|e| format!("Failed to write src/form_main.crawform: {e}"))?;
        crate::generator::generate_for_new_project_with(folder, &doc, makepad)?;

        // The generator wrote the file of the form with what CrawRAD says of it at the top:
        // that stays, and the code of the template takes the place of the empty one.
        let form = folder.join("src").join("form_main.rs");
        let generated = std::fs::read_to_string(&form)
            .map_err(|e| format!("Failed to read src/form_main.rs: {e}"))?;
        let top = generated.find("use crate::").unwrap_or(0);
        write_file(
            folder,
            "src/form_main.rs",
            format!("{}{}", &generated[..top], self.form_code),
        )
    }
}

#[cfg(test)]
#[path = "test/example_template/test.rs"]
mod tests;
