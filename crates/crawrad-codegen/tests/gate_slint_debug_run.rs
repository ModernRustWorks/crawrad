//! Startup gate for generated Slint applications in DEBUG mode.
//!
//! Generates the `state_properties` form for the Slint target, builds it in
//! debug mode, and launches the resulting executable briefly to verify it does
//! not crash on startup (for example with a Windows main-thread stack overflow
//! during Slint component construction, issue #80).
//!
//! `#[ignore]` like the other cargo-in-cargo gates:
//!
//! ```text
//! cargo test -p crawrad-codegen --test gate_slint_debug_run -- --ignored --nocapture
//! ```

mod comum;

use comum::manifesto_intocado;
use crawrad_codegen::Gerador as _;
use crawrad_codegen::targets::slint::SlintGenerator;
use crawrad_ir::Document;
use crawrad_registry::Registry;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const GROUP_ROOT: &str = r#"[workspace]
members = ["app"]
resolver = "2"
default-members = ["app"]
"#;

const CRATE_NAME: &str = "gate_slint_debug_run";

/// Runs `cargo` inside the generated project without outer cargo variables.
fn cargo(dest: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO"))
        .args(args)
        // Pin the style, exactly as `gate_all_targets_build.rs` does, and for
        // the same measured reason: letting it resolve to "native" makes the
        // `slint::slint!` macro read `SLINT_DEFAULT_STYLE.txt`, which a
        // RESTORED `Swatinem/rust-cache` does not carry while still keeping the
        // fingerprints that stop the build script re-writing it.
        //
        // These are the only two gates that build a Slint project, and each has
        // its own `cargo` helper, so the pair has to be kept in step. Fixing
        // one and not the other just moves the red: that is how this twin was
        // found, in the CI run of the change that fixed the first.
        .env("SLINT_STYLE", "fluent")
        .env_remove("CARGO_TARGET_DIR")
        .envs(comum::gate_target_env(dest))
        .env_remove("RUSTFLAGS")
        .current_dir(dest)
        .output()
        .expect("run cargo inside the generated project");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

fn draft_intact(group: &Path, dest: &Path) -> bool {
    if !manifesto_intocado(group, GROUP_ROOT) || !dest.join("src").is_dir() {
        return false;
    }
    std::fs::read_to_string(dest.join("Cargo.toml"))
        .is_ok_and(|m| m.contains("slint") && m.contains("crawrad-runtime-slint"))
}

fn prepare(dest: &Path, doc: &Document) {
    let group = dest.parent().expect("the member has a group");
    if draft_intact(group, dest) {
        return;
    }
    if dest.exists() {
        std::fs::remove_dir_all(dest).expect("remove the half draft");
    }
    std::fs::create_dir_all(group).expect("create the group root");
    std::fs::write(group.join("Cargo.toml"), GROUP_ROOT).expect("write the group root");

    let name = dest.file_name().and_then(|n| n.to_str()).expect("the name");
    let (ok, text) = cargo(
        group,
        &["new", "--bin", "--vcs", "none", "--name", CRATE_NAME, name],
    );
    assert!(ok, "`cargo new` failed:\n{text}");

    let deps =
        crawrad_codegen::dependencias_do_projeto(crawrad_codegen::AlvoGerador::Slint, true, false)
            .into_iter()
            .chain(crawrad_codegen::component_dependencies(
                doc,
                crawrad_codegen::AlvoGerador::Slint,
            ));
    for dep in deps {
        let args = dep.args_cargo_add();
        let mut cmd = vec!["add"];
        cmd.extend(args.iter().map(String::as_str));
        let (ok, text) = cargo(dest, &cmd);
        assert!(ok, "`cargo add` of `{}` failed:\n{text}", dep.nome());
    }
}

fn clean_src(dest: &Path) {
    for entry in std::fs::read_dir(dest.join("src")).expect("read src") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|x| x == "rs") {
            std::fs::remove_file(&path).expect("remove old source file");
        }
    }
}

fn state_properties_doc() -> Document {
    let form_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/components/state-properties-makepad/state_properties/src/form_main.crawform");
    Document::load(&form_path).expect("load state_properties form_main.crawform")
}

fn binary_path(group: &Path, profile: &str) -> PathBuf {
    let exe_name = format!("{CRATE_NAME}{}", std::env::consts::EXE_SUFFIX);
    comum::gate_target(group)
        .unwrap_or_else(|| group.join("target"))
        .join(profile)
        .join(exe_name)
}

fn drain_pipe(mut reader: impl std::io::Read + Send + 'static) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut buf = String::new();
        let _ = reader.read_to_string(&mut buf);
        buf
    })
}

#[test]
#[ignore = "builds and launches a real Slint project in debug; run with --ignored"]
fn generated_slint_state_properties_starts_in_debug_without_stack_overflow() {
    let reg = Registry::builtin();
    let doc = state_properties_doc();

    let dest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/gate-slint-debug-run/app");
    let group = dest.parent().expect("group root");
    prepare(&dest, &doc);
    clean_src(&dest);

    let files = SlintGenerator
        .gerar(&doc, CRATE_NAME, &reg)
        .expect("generate slint project");
    crawrad_codegen::escrever(&dest, &files).expect("write generated slint project");

    let (ok, build_output) = cargo(&dest, &["build"]);
    assert!(ok, "debug `cargo build` failed:\n{build_output}");

    let bin = binary_path(group, "debug");
    assert!(bin.is_file(), "expected debug binary at {}", bin.display());

    let mut child = Command::new(&bin)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn generated debug binary");

    let stdout_handle = drain_pipe(child.stdout.take().expect("piped stdout"));
    let stderr_handle = drain_pipe(child.stderr.take().expect("piped stderr"));

    // Wait long enough for Slint construction and first frame, and longer than
    // Windows Error Reporting's crash-teardown delay (~3s on stack overflow).
    let startup_window = Duration::from_secs(5);
    let started = Instant::now();
    let mut early_status = None;
    while started.elapsed() < startup_window {
        if let Some(status) = child.try_wait().expect("poll child process") {
            early_status = Some(status);
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }

    if early_status.is_none() {
        let _ = child.kill();
    }
    let _ = child.wait();

    let stdout = stdout_handle.join().expect("join stdout reader");
    let stderr = stderr_handle.join().expect("join stderr reader");

    if let Some(status) = early_status {
        let code_hex = status
            .code()
            .map(|c| format!("{c} (0x{:08X})", c as u32))
            .unwrap_or_else(|| "none (terminated by signal)".to_string());
        panic!(
            "generated Slint debug binary exited early after {:?}\nexit code: {code_hex}\nstdout:\n{stdout}\nstderr:\n{stderr}",
            started.elapsed()
        );
    }

    assert!(
        !stderr.contains("overflowed its stack") && !stderr.contains("panicked"),
        "generated Slint debug binary reported a crash on stderr before termination:\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
}
