use super::*;
use std::path::PathBuf;

use crate::blockchain_template::blockchain;
use crate::cuda_template::cuda;
use crate::project_template::create_answering;
use serde_json::json;

/// A project made from a template, in a folder that goes away with it.
pub(crate) struct Project(PathBuf);

impl Project {
    pub(crate) fn created(template: &str, options: serde_json::Value) -> Self {
        static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let at = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let name = format!("crawrad-example-{template}-{at}-{}", std::process::id());
        let base = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&base);
        let makepad = AlvoGerador::Makepad;
        create_answering(&base, "my_app", template, false, makepad, Some(&options))
            .expect("created");
        Self(base)
    }

    pub(crate) fn read(&self, file: &str) -> String {
        let path = self.0.join("my_app/my_app").join(file);
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn every_example() -> [(&'static str, Example); 2] {
    [
        ("blockchain", blockchain(&Default::default())),
        ("cuda", cuda()),
    ]
}

#[test]
fn the_project_has_the_form_the_sources_and_the_crates() {
    for (id, example) in every_example() {
        let project = Project::created(id, json!({}));
        for (file, source) in &example.sources {
            assert_eq!(project.read(file), *source, "{id}: {file}");
        }
        let form = project.read("src/form_main.rs");
        assert!(form.starts_with("//! **This file is yours.**"), "{form}");
        assert_eq!(form.matches("impl FormMain").count(), 1);
        assert_eq!(form.matches("use crate::form_main_designer::*;").count(), 1);
        let designer = project.read("src/form_main.designer.rs");
        assert!(designer.contains("My App"), "the window has the name");
        let manifest = project.read("Cargo.toml");
        for dep in &example.crates {
            assert!(manifest.contains(dep.nome()), "{id}: {manifest}");
        }
    }
}

#[test]
fn every_handler_of_the_form_is_in_its_code() {
    for (id, example) in every_example() {
        let form = crawrad_ir::Document::from_json(example.form).expect("a form");
        let handlers: Vec<_> = form
            .nodes
            .values()
            .flat_map(|n| n.events.values())
            .collect();
        assert!(handlers.len() >= 10, "{id}: {handlers:?}");
        for handler in handlers {
            let line = format!("pub fn {handler}(");
            assert!(example.form_code.contains(&line), "{id}: {handler}");
        }
    }
}
