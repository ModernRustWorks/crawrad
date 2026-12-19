//! Gate that verifies a newly created `game_app` template project compiles.

use std::path::PathBuf;
use std::process::Command;

use crawrad_project::project_template::{
    ProjectTemplateOptions, create_answering, create_project_template_with_options,
};
use serde_json::json;

#[test]
#[ignore]
fn created_game_template_builds() {
    let base = std::env::temp_dir().join(format!("crawrad-game-gate-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let member = create_project_template_with_options(
        &base,
        "gate_game",
        "game_app",
        false,
        ProjectTemplateOptions::default(),
    )
    .expect("create game_app template project");

    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("crawrad-game-template-gate-target"));

    let status = Command::new("cargo")
        .arg("build")
        .current_dir(&member)
        .env("CARGO_TARGET_DIR", &target_dir)
        .status()
        .expect("invoke cargo build for created game_app project");

    let _ = std::fs::remove_dir_all(&base);
    assert!(
        status.success(),
        "created game_app project failed to build (exit: {status})"
    );
}

#[test]
#[ignore]
fn created_pong_template_builds() {
    let base = std::env::temp_dir().join(format!("crawrad-pong-gate-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let opts = json!({ "players": "computer" });
    let member = create_answering(
        &base,
        "gate_pong",
        "game_pong",
        false,
        crawrad_codegen::AlvoGerador::Makepad,
        Some(&opts),
    )
    .expect("create game_pong template project");

    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("crawrad-game-template-gate-target"));

    let status = Command::new("cargo")
        .arg("build")
        .current_dir(&member)
        .env("CARGO_TARGET_DIR", &target_dir)
        .status()
        .expect("invoke cargo build for created game_pong project");

    let _ = std::fs::remove_dir_all(&base);
    assert!(
        status.success(),
        "created game_pong project failed to build (exit: {status})"
    );
}

#[test]
#[ignore]
fn created_racer_template_builds() {
    let base = std::env::temp_dir().join(format!("crawrad-racer-gate-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let opts = json!({ "traffic": "heavy", "start_time": "90" });
    let member = create_answering(
        &base,
        "gate_racer",
        "game_racer",
        false,
        crawrad_codegen::AlvoGerador::Makepad,
        Some(&opts),
    )
    .expect("create game_racer template project");

    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("crawrad-game-template-gate-target"));

    let status = Command::new("cargo")
        .arg("build")
        .current_dir(&member)
        .env("CARGO_TARGET_DIR", &target_dir)
        .status()
        .expect("invoke cargo build for created game_racer project");

    let _ = std::fs::remove_dir_all(&base);
    assert!(
        status.success(),
        "created game_racer project failed to build (exit: {status})"
    );
}
