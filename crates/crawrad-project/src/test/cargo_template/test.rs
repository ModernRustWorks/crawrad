use super::*;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;

struct TempGuard(PathBuf);

impl TempGuard {
    fn new(prefix: &str) -> Self {
        Self(crate::fixture::folder(prefix))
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

fn write_sample_template(root: &Path) -> Vec<u8> {
    std::fs::create_dir_all(root.join("src").join("{{crate_name}}_extra")).unwrap();
    std::fs::create_dir_all(root.join("docs")).unwrap();

    let config = r#"[template]
ignore = ["docs/**"]

[crawrad]
category = "Console"
description = "Sample template"
icon = "terminal"

[placeholders.greeting]
type = "string"
prompt = "Greeting message"
default = "hello"

[placeholders.use_logging]
type = "bool"
prompt = "Enable logging?"

[placeholders.edition]
type = "string"
prompt = "Rust edition"
choices = ["2021", "2024"]
default = "2024"
"#;
    std::fs::write(root.join("cargo-generate.toml"), config).unwrap();
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"{{project-name}}\"\nedition = \"{{edition}}\"\n",
    )
    .unwrap();
    std::fs::write(
        root.join("src").join("main.rs.liquid"),
        "fn main() {\n    println!(\"{{ greeting }}\");\n}\n",
    )
    .unwrap();
    std::fs::write(
        root.join("src").join("{{crate_name}}_extra").join("mod.rs"),
        "pub fn extra() {}\n",
    )
    .unwrap();
    std::fs::write(
        root.join("README.md"),
        "# {{project-name}}\n{% if use_logging %}Logging is enabled.\n{% endif %}",
    )
    .unwrap();
    std::fs::write(root.join("docs").join("x.md"), "ignored doc\n").unwrap();

    let icon_bytes = vec![0x89, 0x50, 0x4E, 0x47, 0xFF, 0xFE, 0x00, 0x80];
    std::fs::write(root.join("icon.png"), &icon_bytes).unwrap();
    icon_bytes
}

#[test]
fn open_preserves_placeholder_order_and_meta() {
    let guard = TempGuard::new("cargo-tpl-open");
    let tpl_dir = guard.path().join("template");
    std::fs::create_dir_all(&tpl_dir).unwrap();
    write_sample_template(&tpl_dir);

    let tpl = CargoTemplate::open(&tpl_dir).unwrap();
    let names: Vec<&str> = tpl.placeholders().iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, vec!["greeting", "use_logging", "edition"]);

    assert_eq!(tpl.placeholders()[0].kind, PlaceholderKind::Text);
    assert_eq!(tpl.placeholders()[0].default.as_deref(), Some("hello"));
    assert_eq!(tpl.placeholders()[1].kind, PlaceholderKind::Bool);
    assert_eq!(tpl.placeholders()[1].default, None);
    assert_eq!(
        tpl.placeholders()[2].kind,
        PlaceholderKind::Choice(vec!["2021".to_string(), "2024".to_string()])
    );
    assert_eq!(tpl.placeholders()[2].default.as_deref(), Some("2024"));

    assert_eq!(tpl.meta().category.as_deref(), Some("Console"));
    assert_eq!(tpl.meta().description.as_deref(), Some("Sample template"));
    assert_eq!(tpl.meta().icon.as_deref(), Some("terminal"));
}

#[test]
fn check_answers_fills_defaults_and_validates() {
    let guard = TempGuard::new("cargo-tpl-answers");
    let tpl_dir = guard.path().join("template");
    std::fs::create_dir_all(&tpl_dir).unwrap();
    write_sample_template(&tpl_dir);

    let tpl = CargoTemplate::open(&tpl_dir).unwrap();

    // Missing required `use_logging` (no default).
    let empty = BTreeMap::new();
    let err = tpl.check_answers(&empty).unwrap_err();
    assert!(err.contains("use_logging"), "unexpected error: {err}");

    // Invalid bool.
    let mut bad_bool = BTreeMap::new();
    bad_bool.insert("use_logging".to_string(), "maybe".to_string());
    let err = tpl.check_answers(&bad_bool).unwrap_err();
    assert!(err.contains("use_logging"), "unexpected error: {err}");

    // Invalid choice.
    let mut bad_choice = BTreeMap::new();
    bad_choice.insert("use_logging".to_string(), "true".to_string());
    bad_choice.insert("edition".to_string(), "2018".to_string());
    let err = tpl.check_answers(&bad_choice).unwrap_err();
    assert!(err.contains("edition"), "unexpected error: {err}");

    // Valid with defaults filled.
    let mut valid = BTreeMap::new();
    valid.insert("use_logging".to_string(), "true".to_string());
    let checked = tpl.check_answers(&valid).unwrap();
    assert_eq!(checked.get("greeting").map(String::as_str), Some("hello"));
    assert_eq!(checked.get("use_logging").map(String::as_str), Some("true"));
    assert_eq!(checked.get("edition").map(String::as_str), Some("2024"));
}

#[test]
fn check_answers_enforces_regex() {
    let guard = TempGuard::new("cargo-tpl-regex");
    let tpl_dir = guard.path().join("template");
    std::fs::create_dir_all(&tpl_dir).unwrap();
    std::fs::write(
        tpl_dir.join("cargo-generate.toml"),
        "[placeholders.ident]\nprompt = \"Identifier\"\nregex = \"^[a-z_]+$\"\n",
    )
    .unwrap();

    let tpl = CargoTemplate::open(&tpl_dir).unwrap();
    let mut invalid = BTreeMap::new();
    invalid.insert("ident".to_string(), "Invalid-Name".to_string());
    let err = tpl.check_answers(&invalid).unwrap_err();
    assert!(err.contains("ident"), "unexpected error: {err}");

    let mut valid = BTreeMap::new();
    valid.insert("ident".to_string(), "valid_name".to_string());
    assert!(tpl.check_answers(&valid).is_ok());
}

#[test]
fn preview_and_generate_render_paths_text_and_binary() {
    let guard = TempGuard::new("cargo-tpl-gen");
    let tpl_dir = guard.path().join("template");
    std::fs::create_dir_all(&tpl_dir).unwrap();
    let icon_bytes = write_sample_template(&tpl_dir);

    let tpl = CargoTemplate::open(&tpl_dir).unwrap();
    let mut answers = BTreeMap::new();
    answers.insert("use_logging".to_string(), "true".to_string());

    let preview = tpl.preview("my-app", &answers).unwrap();
    assert_eq!(
        preview,
        vec![
            PathBuf::from("Cargo.toml"),
            PathBuf::from("README.md"),
            PathBuf::from("icon.png"),
            PathBuf::from("src").join("main.rs"),
            PathBuf::from("src").join("my_app_extra").join("mod.rs"),
        ]
    );

    let dest_true = guard.path().join("out_true");
    assert!(!dest_true.exists());

    let written = tpl.generate(&dest_true, "my-app", &answers).unwrap();
    assert_eq!(written, preview);

    let cargo_toml = std::fs::read_to_string(dest_true.join("Cargo.toml")).unwrap();
    assert!(cargo_toml.contains("name = \"my-app\""));
    assert!(cargo_toml.contains("edition = \"2024\""));

    let main_rs = std::fs::read_to_string(dest_true.join("src").join("main.rs")).unwrap();
    assert!(main_rs.contains("println!(\"hello\");"));

    let readme_true = std::fs::read_to_string(dest_true.join("README.md")).unwrap();
    assert!(readme_true.contains("Logging is enabled."));

    let written_icon = std::fs::read(dest_true.join("icon.png")).unwrap();
    assert_eq!(written_icon, icon_bytes);

    // Non-empty destination is refused.
    let err = tpl.generate(&dest_true, "my-app", &answers).unwrap_err();
    assert!(err.contains("not empty"), "unexpected error: {err}");

    // When `use_logging` is false, the conditional block is omitted.
    let dest_false = guard.path().join("out_false");
    let mut answers_false = BTreeMap::new();
    answers_false.insert("use_logging".to_string(), "false".to_string());
    tpl.generate(&dest_false, "my-app", &answers_false).unwrap();
    let readme_false = std::fs::read_to_string(dest_false.join("README.md")).unwrap();
    assert!(!readme_false.contains("Logging is enabled."));
}

#[test]
fn open_without_config_succeeds_with_no_placeholders() {
    let guard = TempGuard::new("cargo-tpl-noconfig");
    let tpl_dir = guard.path().join("template");
    std::fs::create_dir_all(&tpl_dir).unwrap();
    std::fs::write(tpl_dir.join("hello.txt"), "Hello {{project-name}}!").unwrap();

    let tpl = CargoTemplate::open(&tpl_dir).unwrap();
    assert!(tpl.placeholders().is_empty());

    let dest = guard.path().join("out");
    let written = tpl.generate(&dest, "demo", &BTreeMap::new()).unwrap();
    assert_eq!(written, vec![PathBuf::from("hello.txt")]);
    assert_eq!(
        std::fs::read_to_string(dest.join("hello.txt")).unwrap(),
        "Hello demo!"
    );
}

#[test]
fn fetch_git_refuses_dash_url_and_clones_local_repo() {
    let guard = TempGuard::new("cargo-tpl-git");

    let refused = fetch_git("--upload-pack=evil", &guard.path().join("bad"));
    assert!(refused.is_err());

    let Ok(git_version) = Command::new("git").arg("--version").output() else {
        // Skip when git is not installed on PATH.
        return;
    };
    if !git_version.status.success() {
        return;
    }

    let origin = guard.path().join("origin");
    std::fs::create_dir_all(&origin).unwrap();

    let init = Command::new("git")
        .arg("init")
        .current_dir(&origin)
        .output()
        .unwrap();
    assert!(init.status.success());

    std::fs::write(origin.join("README.md"), "# {{project-name}}\n").unwrap();

    let add = Command::new("git")
        .args(["add", "README.md"])
        .current_dir(&origin)
        .output()
        .unwrap();
    assert!(add.status.success());

    let commit = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-m",
            "init",
        ])
        .current_dir(&origin)
        .output()
        .unwrap();
    assert!(commit.status.success());

    let raw = origin.to_string_lossy().replace('\\', "/");
    let file_url = if raw.starts_with('/') {
        format!("file://{raw}")
    } else {
        format!("file:///{raw}")
    };

    let cloned = guard.path().join("cloned");
    let res = fetch_git(&file_url, &cloned).unwrap();
    assert_eq!(res, cloned);
    assert!(cloned.join("README.md").is_file());
}
