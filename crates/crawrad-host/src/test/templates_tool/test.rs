use std::path::{Path, PathBuf};
use std::process::Command;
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
    let cache = guard.path().join("cache");
    std::fs::create_dir_all(&cache).expect("create cache dir");
    std::fs::write(cache.join("index.toml"), "version = 1\n").expect("write index.toml");
    for name in TOOLS {
        assert!(
            run_with_gallery(&store, &cache, "", name, &json!({})).is_some(),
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

#[test]
fn gallery_lists_and_installs_from_local_repo() {
    if Command::new("git").arg("--version").output().is_err() {
        eprintln!("skipping gallery_lists_and_installs_from_local_repo: git not on PATH");
        return;
    }

    let guard = TempGuard::new("gallery");
    let store = guard.path().join("store");
    let cache = guard.path().join("cache");
    let repo = guard.path().join("repo");
    write_template(
        &repo.join("templates/console-hello"),
        "[crawrad]\ncategory = \"Console\"\ndescription = \"Hello\"\n",
        &[("src/main.rs", "fn main() {}\n")],
    );
    std::fs::write(
        repo.join("index.toml"),
        "version = 1\n\n[[template]]\nid = \"console-hello\"\nname = \"Console hello\"\ncategory = \"Console\"\ndescription = \"Hello\"\npath = \"templates/console-hello\"\n",
    )
    .expect("write index.toml");

    assert!(
        Command::new("git")
            .arg("init")
            .current_dir(&repo)
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(
        Command::new("git")
            .args(["add", "."])
            .current_dir(&repo)
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(
        Command::new("git")
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-m",
                "init",
            ])
            .current_dir(&repo)
            .output()
            .unwrap()
            .status
            .success()
    );

    let url_s = repo.to_string_lossy().replace('\\', "/");
    let url = if url_s.starts_with('/') {
        format!("file://{url_s}")
    } else {
        format!("file:///{url_s}")
    };

    // First call with no cache refreshes automatically.
    let listed = run_with_gallery(&store, &cache, &url, "templates.gallery", &json!({}))
        .expect("templates.gallery handled")
        .expect("templates.gallery succeeds");
    let entries = listed["templates"].as_array().expect("templates array");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["id"], "console-hello");
    assert_eq!(entries[0]["installed"], false);

    // Install from gallery.
    let installed = run_with_gallery(
        &store,
        &cache,
        &url,
        "templates.install_from_gallery",
        &json!({ "id": "console-hello" }),
    )
    .expect("templates.install_from_gallery handled")
    .expect("templates.install_from_gallery succeeds");
    assert_eq!(installed["id"], "console-hello");

    // Gallery now reports installed = true.
    let after = run_with_gallery(
        &store,
        &cache,
        &url,
        "templates.gallery",
        &json!({ "refresh": true }),
    )
    .expect("templates.gallery handled")
    .expect("templates.gallery succeeds");
    assert_eq!(after["templates"][0]["installed"], true);

    // Unknown id is refused.
    let err = run_with_gallery(
        &store,
        &cache,
        &url,
        "templates.install_from_gallery",
        &json!({ "id": "missing" }),
    )
    .expect("templates.install_from_gallery handled")
    .expect_err("unknown gallery id must be refused");
    assert!(err.contains("missing"), "{err}");
}

#[test]
fn project_values_and_save_project_require_open_project_and_save_template() {
    let guard = TempGuard::new("save-project");
    let store = guard.path().join("store");
    let proj = guard.path().join("demo_app");
    std::fs::create_dir_all(proj.join("src")).unwrap();
    std::fs::write(
        proj.join("Cargo.toml"),
        "[package]\nname = \"demo_app\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(
        proj.join("src/main.rs"),
        "fn main() { println!(\"demo_app\"); }\n",
    )
    .unwrap();

    let err = run_with_project(&store, None, "templates.project_values", &json!({}))
        .unwrap()
        .unwrap_err();
    assert_eq!(err, "No project is open.");

    let err = run_with_project(
        &store,
        None,
        "templates.save_project",
        &json!({ "name": "x" }),
    )
    .unwrap()
    .unwrap_err();
    assert_eq!(err, "No project is open.");

    let vals = run_with_project(&store, Some(&proj), "templates.project_values", &json!({}))
        .unwrap()
        .unwrap();
    let arr = vals["values"].as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["value"], "demo_app");
    assert_eq!(arr[0]["placeholder"], "project-name");
    assert_eq!(arr[0]["always"], true);

    let saved = run_with_project(
        &store,
        Some(&proj),
        "templates.save_project",
        &json!({
            "name": "Demo Starter",
            "category": "Console",
            "description": "Saved demo",
            "values": []
        }),
    )
    .unwrap()
    .unwrap();
    assert_eq!(saved["id"], "demo-starter");
    assert_eq!(saved["files"], 2);
    assert_eq!(saved["questions"], 0);
}
