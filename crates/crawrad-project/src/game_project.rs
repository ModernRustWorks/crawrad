//! Writes a ready-made game to its project folder: the manifest, the flow and
//! the sources. What each game brings of its own is in its template's module.

use std::path::{Path, PathBuf};

use crawrad_codegen::{AlvoGerador, Arquivo, Dono};
use crawrad_game::Flow;

use crate::project_template::families_of_template;

/// A game to write: its template, its flow, and the user's files it brings
/// with their code, by path inside the project.
pub(crate) struct ReadyGame<'a> {
    pub template: &'a str,
    pub flow: Flow,
    pub sources: Vec<(&'a str, String)>,
}

fn put_user_file(files: &mut Vec<Arquivo>, path: &str, contents: String) {
    let path = PathBuf::from(path);
    match files.iter_mut().find(|file| file.caminho == path) {
        Some(existing) => existing.conteudo = contents,
        None => files.push(Arquivo {
            caminho: path,
            conteudo: contents,
            dono: Dono::Usuario,
            adicoes: Vec::new(),
        }),
    }
}

impl ReadyGame<'_> {
    /// Writes the game named `name` to `folder`.
    pub(crate) fn write(
        self,
        folder: &Path,
        name: &str,
        manifest: &dyn Fn(AlvoGerador, bool, bool) -> String,
    ) -> Result<(), String> {
        let families = families_of_template(self.template);
        let mut toml = manifest(AlvoGerador::Makepad, true, false);
        toml.push_str(&crate::platforms::manifest_block(families));
        std::fs::write(folder.join("Cargo.toml"), toml)
            .map_err(|e| format!("Failed to write Cargo.toml: {e}"))?;

        let flow_file = format!("{name}.crawflow");
        let flow_json = self
            .flow
            .to_json()
            .map_err(|e| format!("Failed to serialize {flow_file}: {e}"))?;
        std::fs::write(folder.join(&flow_file), flow_json)
            .map_err(|e| format!("Failed to write {flow_file}: {e}"))?;

        let mut files = crawrad_game::emit(&self.flow, &name.replace('-', "_"))
            .map_err(|problems| problems[0].to_string())?;
        for (path, contents) in self.sources {
            put_user_file(&mut files, path, contents);
        }
        crawrad_codegen::escrever(folder, &files).map_err(|e| e.to_string())?;
        Ok(())
    }
}
