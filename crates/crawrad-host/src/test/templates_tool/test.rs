use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::json;

use super::*;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

struct TempGuard(PathBuf);

impl TempGuard {
    fn new(label: &str) -> Self {
        let n = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "crawrad_templates_tool_{}_{}_{}",
            std::process::id(),
            label,
            n
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write_template(dir: &Path, toml: &str, files: &[(&str, &str)]) {
    std::fs::create_dir_all(dir).expect("create template dir");
    std::fs::write(dir.join("cargo-generate.toml"), toml).expect("write cargo-generate.toml");
    for (rel, body) in files {
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create parent dir");
        }
        std::fs::write(path, body).expect("write template file");
    }
}

#[test]
fn every_listed_tool_is_answered_and_nothing_else_is() {
    let guard = TempGuard::new("dispatch");
    let store = guard.path().join("store");
    for name in TOOLS {
        assert!(
            run(&store, name, &json!({})).is_some(),
            "{name} should be answered"
        );
    }
    assert!(run(&store, "project.info", &json!({})).is_none());
    assert!(run(&store, "scm.stage", &json!({})).is_none());
}

#[test]
fn install_list_create_and_remove_folder_template() {
    let guard = TempGuard::new("lifecycle");
    let store = guard.path().join("store");
    let src = guard.path().join("web-starter");
    write_template(
        &src,
        concat!(
            "[crawrad]\n",
            "category = \"Web\"\n",
            "description = \"Minimal web service\"\n",
            "[placeholders.use_tls]\n",
            "prompt = \"Enable TLS?\"\n",
            "type = \"bool\"\n",
            "default = false\n",
            "[placeholders.backend]\n",
            "prompt = \"Backend\"\n",
            "choices = [\"axum\", \"actix\"]\n",
            "default = \"axum\"\n",
            "[placeholders.author]\n",
            "prompt = \"Author\"\n",
            "default = \"Dev\"\n",
        ),
        &[
            (
                "Cargo.toml.liquid",
                "[package]\nname = \"{{project-name}}\"\n",
            ),
            ("src/{{backend}}.rs", "// {{author}} tls={{use_tls}}\n"),
        ],
    );

    let installed = run(
        &store,
        "templates.install",
        &json!({ "source": src.to_string_lossy() }),
    )
    .expect("templates.install handled")
    .expect("templates.install succeeds");
    assert_eq!(installed["id"], "web-starter");
    assert_eq!(installed["category"], "Web");
    assert_eq!(installed["description"], "Minimal web service");

    let listed = run(&store, "templates.list", &json!({}))
        .expect("templates.list handled")
        .expect("templates.list succeeds");
    let templates = listed["templates"].as_array().expect("templates array");
    assert_eq!(templates.len(), 1);
    let tpl = &templates[0];
    assert_eq!(tpl["id"], "web-starter");
    assert_eq!(tpl["name"], "Web starter");
    assert_eq!(tpl["category"], "Web");
    assert_eq!(tpl["description"], "Minimal web service");
    assert!(tpl["source"].as_str().unwrap().starts_with("folder "));

    let questions = tpl["questions"].as_array().expect("questions array");
    assert_eq!(questions.len(), 3);
    assert_eq!(questions[0]["name"], "use_tls");
    assert_eq!(questions[0]["kind"], "bool");
    assert_eq!(questions[0]["default"], "false");
    assert_eq!(questions[1]["name"], "backend");
    assert_eq!(questions[1]["kind"], "choice");
    assert_eq!(questions[1]["choices"], json!(["axum", "actix"]));
    assert_eq!(questions[2]["name"], "author");
    assert_eq!(questions[2]["kind"], "text");

    let projects_dir = guard.path().join("projects");
    std::fs::create_dir_all(&projects_dir).expect("create projects dir");
    let created = run(
        &store,
        "templates.create",
        &json!({
            "id": "web-starter",
            "name": "my_api",
            "folder": projects_dir.to_string_lossy(),
            "answers": {
                "use_tls": true,
                "backend": "actix",
                "author": "Ada"
            }
        }),
    )
    .expect("templates.create handled")
    .expect("templates.create succeeds");
    let project_path = PathBuf::from(created["project"].as_str().expect("project path"));
    assert_eq!(project_path, projects_dir.join("my_api"));
    let generated =
        std::fs::read_to_string(project_path.join("src/actix.rs")).expect("read generated file");
    assert_eq!(generated, "// Ada tls=true\n");

    let removed = run(&store, "templates.remove", &json!({ "id": "web-starter" }))
        .expect("templates.remove handled")
        .expect("templates.remove succeeds");
    assert_eq!(removed["removed"], "web-starter");

    let after = run(&store, "templates.list", &json!({}))
        .expect("templates.list handled")
        .expect("templates.list succeeds");
    assert_eq!(after["templates"].as_array().unwrap().len(), 0);
}

#[test]
fn unknown_id_is_refused() {
    let guard = TempGuard::new("unknown");
    let store = guard.path().join("store");
    let projects_dir = guard.path().join("projects");
    std::fs::create_dir_all(&projects_dir).expect("create projects dir");

    let create_err = run(
        &store,
        "templates.create",
        &json!({
            "id": "missing-tpl",
            "name": "app",
            "folder": projects_dir.to_string_lossy()
        }),
    )
    .expect("templates.create handled")
    .expect_err("unknown id must be refused");
    assert!(create_err.contains("missing-tpl"), "{create_err}");

    let remove_err = run(&store, "templates.remove", &json!({ "id": "missing-tpl" }))
        .expect("templates.remove handled")
        .expect_err("unknown id must be refused");
    assert!(remove_err.contains("missing-tpl"), "{remove_err}");
}
