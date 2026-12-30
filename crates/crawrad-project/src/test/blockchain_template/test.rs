use super::*;
use std::path::PathBuf;

use crate::project_template::create_answering;
use serde_json::json;

/// A project of the template, in a folder that goes away with it.
struct Project(PathBuf);

impl Project {
    fn created(place: &str, options: serde_json::Value) -> Self {
        let name = format!("crawrad-chain-{place}-{}", std::process::id());
        let base = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&base);
        let makepad = AlvoGerador::Makepad;
        create_answering(
            &base,
            "my_chain",
            "blockchain",
            false,
            makepad,
            Some(&options),
        )
        .expect("created");
        Self(base)
    }

    fn read(&self, file: &str) -> String {
        let path = self.0.join("my_chain/my_chain").join(file);
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_project_has_the_form_the_chain_and_its_tests() {
    let project = Project::created("whole", json!({}));
    for (file, source) in SOURCES {
        assert_eq!(project.read(file), source);
    }
    let form = project.read("src/form_main.rs");
    assert!(form.starts_with("//! **This file is yours.**"), "{form}");
    assert_eq!(form.matches("impl FormMain").count(), 1);
    assert_eq!(form.matches("use crate::form_main_designer::*;").count(), 1);
    let designer = project.read("src/form_main.designer.rs");
    assert!(
        designer.contains("My Chain"),
        "the window has the project's name"
    );
    let manifest = project.read("Cargo.toml");
    for name in ["sha2", "ed25519-dalek", "getrandom", "makepad-widgets"] {
        assert!(manifest.contains(name), "{name} in {manifest}");
    }
}

#[test]
fn every_handler_of_the_form_is_in_its_code() {
    let form = crawrad_ir::Document::from_json(FORM).expect("a form");
    let code = FORM_CODE;
    let mut handlers = 0;
    for node in form.nodes.values() {
        for handler in node.events.values() {
            assert!(code.contains(&format!("pub fn {handler}(")), "{handler}");
            handlers += 1;
        }
    }
    assert_eq!(handlers, 14);
}

#[test]
fn the_answer_is_how_much_work_a_block_takes() {
    for (answer, bits) in [("light", 12), ("normal", 16), ("heavy", 19)] {
        let project = Project::created(answer, json!({ "work": answer }));
        let line = format!("pub const WORK: u32 = {bits};");
        assert!(project.read("src/form_main/lab.rs").contains(&line));
    }
}
