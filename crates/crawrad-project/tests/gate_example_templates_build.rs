//! The projects of the Examples templates that have a form pass clippy and their own tests,
//! untouched.

use std::path::PathBuf;
use std::process::Command;

use crawrad_project::project_template::create_project_template;

fn is_clean_and_passes(template: &str) {
    let folder = format!("crawrad-{template}-gate-{}", std::process::id());
    let base = std::env::temp_dir().join(folder);
    let _ = std::fs::remove_dir_all(&base);
    let makepad = crawrad_codegen::AlvoGerador::Makepad;
    let name = format!("gate_{template}");
    let member = create_project_template(&base, &name, template, false, makepad)
        .expect("the project is created");
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || std::env::temp_dir().join("crawrad-game-template-gate-target"),
        PathBuf::from,
    );
    let cargo = |args: &[&str]| {
        Command::new("cargo")
            .args(args)
            .current_dir(&member)
            .env("CARGO_TARGET_DIR", &target)
            .status()
            .expect("cargo runs")
            .success()
    };
    let formatted = cargo(&["fmt", "--check"]);
    let clean = cargo(&["clippy", "--all-targets", "--", "-D", "warnings"]);
    let passed = cargo(&["test"]);
    let _ = std::fs::remove_dir_all(&base);
    assert!(formatted, "{template}: the code is not formatted");
    assert!(clean, "{template}: clippy found something");
    assert!(passed, "{template}: a test of the project failed");
}

#[test]
#[ignore = "builds a generated Makepad project; runs in the gate's #[ignore] step"]
fn the_blockchain_project_is_clean_and_its_tests_pass() {
    is_clean_and_passes("blockchain");
}

#[test]
#[ignore = "builds a generated Makepad project; runs in the gate's #[ignore] step"]
fn the_cuda_project_is_clean_and_its_tests_pass() {
    is_clean_and_passes("cuda");
}

/// What a person gets from New Project is as `cargo fmt` leaves it: the first `cargo fmt` of
/// theirs changes nothing.
#[test]
fn every_template_is_born_formatted() {
    let base = std::env::temp_dir().join(format!("crawrad-fmt-gate-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let makepad = crawrad_codegen::AlvoGerador::Makepad;
    let mut wrong = Vec::new();
    for template in crawrad_project::project_template::TEMPLATES {
        let name = format!("born_{}", template.id);
        let member = create_project_template(&base, &name, template.id, false, makepad)
            .unwrap_or_else(|why| panic!("{}: {why}", template.id));
        let found = Command::new("cargo")
            .args(["fmt", "--check"])
            .current_dir(&member)
            .output()
            .expect("cargo runs");
        if !found.status.success() {
            let said = String::from_utf8_lossy(&found.stdout).into_owned();
            let said: String = said.chars().take(900).collect();
            wrong.push(format!("{}:\n{said}", template.id));
        }
    }
    let _ = std::fs::remove_dir_all(&base);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
