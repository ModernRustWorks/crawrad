//! Gate that verifies the committed `examples/games/pong` example compiles.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonicalize repo root")
}

#[test]
#[ignore]
fn pong_example_builds() {
    let root = repo_root();
    let pong_ws = root.join("examples/games/pong");
    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("crawrad-pong-gate-target"));

    let status = Command::new("cargo")
        .arg("build")
        .current_dir(&pong_ws)
        .env("CARGO_TARGET_DIR", &target_dir)
        .status()
        .expect("invoke cargo build for examples/games/pong");

    assert!(
        status.success(),
        "examples/games/pong failed to build (exit: {status})"
    );
}
