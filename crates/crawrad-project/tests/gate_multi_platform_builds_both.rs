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

/// Where a test writes its project: one place per test, under the single
/// folder this file owns, reused between runs so the second run is warm.
///
/// **One per test on purpose.** `cargo test` runs the tests of a binary in
/// PARALLEL threads, and the first draft gave both of them the same folder:
/// one wiped the other's project mid-run, and the failure read as if the
/// template had refused to write. Measured by the gate itself the first time
/// the two ran together.
fn scratch(what: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/gate-multi-platform")
        .join(what)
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
    let dir = scratch("both_ways");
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

/// Asks the little server for `path` and gives back (status line, body).
fn fetch(url: &str, path: &str) -> (String, Vec<u8>) {
    use std::io::{Read, Write};

    let host = url
        .trim_start_matches("http://")
        .trim_end_matches('/')
        .to_string();
    let mut stream = std::net::TcpStream::connect(&host).expect("the web server did not answer");
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"
    )
    .expect("the request did not go out");
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).expect("no answer came back");
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("an answer with no headers");
    let head = String::from_utf8_lossy(&raw[..split]).to_string();
    let status = head.lines().next().unwrap_or_default().trim().to_string();
    (status, raw[split + 4..].to_vec())
}

/// **The browser really gets the program** (#182).
///
/// `the_multi_platform_project_builds_for_the_desktop_and_for_the_browser`
/// proves the code links for `wasm32`. This one proves the rest of the
/// promise: that Run's web path packages that project and serves it, so what
/// the owner asked for -- the same codebase opening in a browser tab --
/// happens end to end and not only in a target folder.
///
/// It is a RELEASE build, because that is what `web_run` does, and that is
/// why it is `#[ignore]`d.
#[test]
#[ignore = "release wasm build, then serves it over a socket"]
fn the_web_run_serves_a_multi_platform_project() {
    let dir = scratch("served");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the scratch folder");

    let member = crawrad_project::project_template::create_project_template(
        &dir,
        "to_the_browser",
        "multi_platform_app",
        false,
        crawrad_codegen::AlvoGerador::Makepad,
    )
    .expect("the multi-platform template did not write a project");

    // The browser is one of the two platforms this project declares, so this
    // is an answer it accepts -- and Run then takes the web path.
    crawrad_project::platforms::remember_family(&member, PlatformFamily::Web)
        .expect("the project declares the browser");
    assert!(
        crawrad_project::web_run::is_web_member(&member),
        "a multi-platform project answered `web` does not take the web path"
    );

    let root = member.parent().expect("the workspace around the project");
    let served = crawrad_project::web_run::build_package(root, "to_the_browser")
        .expect("the web packaging failed");

    let server =
        crawrad_project::web_run::WebServer::start(served).expect("the server did not start");
    let url = server.url();

    let (status, body) = fetch(&url, "/");
    assert!(
        status.contains("200"),
        "the page did not come back: {status}"
    );
    let page = String::from_utf8_lossy(&body);
    assert!(
        page.contains("to_the_browser.wasm"),
        "the page served does not point at this project's wasm:\n{page}"
    );

    let (status, wasm) = fetch(&url, "/to_the_browser.wasm");
    assert!(
        status.contains("200"),
        "the wasm did not come back: {status}"
    );
    assert_eq!(
        wasm.get(..4),
        Some(b"\0asm".as_slice()),
        "what was served is not a WebAssembly module ({} bytes)",
        wasm.len()
    );
}
