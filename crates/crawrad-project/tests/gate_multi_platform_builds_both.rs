//! **The multi-platform project really builds for both** (#182).
//!
//! The owner asked for one codebase that goes to the desktop or to the
//! browser, chosen at build time. The issue said that had to be MEASURED and
//! not assumed, and measuring it found a defect that would have made the type
//! impossible: the generated `build.rs` guarded its Windows resource with
//! `#[cfg(target_os = "windows")]`, which inside a build script describes the
//! machine doing the BUILDING. On Windows it was always true, so a
//! WebAssembly build compiled `app.rc` anyway and the link died with
//!
//! ```text
//! rust-lld: error: unknown file type: app.lib
//! ```
//!
//! That is why this gate links instead of checking: `cargo check` never sees
//! it. It is `#[ignore]`d because it is minutes, not seconds -- it runs in the
//! `--include-ignored` pass of `gate.ps1`.
//!
//! ```text
//! cargo test -p crawrad-project --test gate_multi_platform_builds_both -- --ignored
//! ```

use std::path::{Path, PathBuf};
use std::process::Command;

use crawrad_project::platforms::{PlatformFamily, families_of_member};

/// Where the project is written: one place, reused between runs so the second
/// run is warm (the house rule about a single place for test builds).
fn scratch() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/gate-multi-platform")
}

/// Builds `member` for `target` ("" = the host) and gives back cargo's own words.
fn build(member: &Path, target: &str) -> (bool, String) {
    let mut cmd = Command::new("cargo");
    cmd.arg("build")
        .arg("--manifest-path")
        .arg(member.join("Cargo.toml"));
    if !target.is_empty() {
        cmd.arg("--target").arg(target);
    }
    let out = cmd.output().expect("cargo did not start");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

#[test]
#[ignore = "builds a generated project twice, including a WebAssembly link"]
fn the_multi_platform_project_builds_for_the_desktop_and_for_the_browser() {
    let dir = scratch();
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the scratch folder");

    // What comes back is the PROJECT's folder, inside the workspace the
    // template also wrote -- not the workspace itself.
    let member = crawrad_project::project_template::create_project_template(
        &dir,
        "both_ways",
        "multi_platform_app",
        false,
        crawrad_codegen::AlvoGerador::Makepad,
    )
    .expect("the multi-platform template did not write a project");

    // What the project SAYS it is has to survive on disk: the IDE reads this
    // when the project is opened again, not when it was created.
    assert_eq!(
        families_of_member(&member),
        vec![PlatformFamily::Desktop, PlatformFamily::Web],
        "the generated project does not declare both families in its Cargo.toml"
    );

    let (ok, text) = build(&member, "");
    assert!(
        ok,
        "the generated project does not build for the desktop:\n{text}"
    );

    let (ok, text) = build(&member, "wasm32-unknown-unknown");
    assert!(
        ok,
        "the generated project does not build for the browser. If the words \
         below are `unknown file type: app.lib`, a Windows resource leaked \
         into a non-Windows build and the `CARGO_CFG_TARGET_OS` guard in \
         `APP_BUILD_RS` is gone. If they are `target may not be installed`, \
         run `rustup target add wasm32-unknown-unknown`.\n{text}"
    );
}
