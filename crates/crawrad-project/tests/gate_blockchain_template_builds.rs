//! The project of the `blockchain` template passes clippy and its own tests, untouched.

use std::path::PathBuf;
use std::process::Command;

use crawrad_project::project_template::create_project_template;

#[test]
#[ignore = "builds a generated Makepad project; runs in the gate's #[ignore] step"]
fn the_blockchain_project_is_clean_and_its_tests_pass() {
    let base = std::env::temp_dir().join(format!("crawrad-chain-gate-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let makepad = crawrad_codegen::AlvoGerador::Makepad;
    let member = create_project_template(&base, "gate_chain", "blockchain", false, makepad)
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
    assert!(formatted, "the code of the template is not formatted");
    assert!(clean, "clippy found something in the project");
    assert!(passed, "the tests of the project failed");
}
