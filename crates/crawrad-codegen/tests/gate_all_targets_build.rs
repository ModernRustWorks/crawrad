//! The gate that **compiles and lints a generated project on all three
//! targets** (slint, makepad, egui) from the full `state_properties` catalogue
//! form.
//!
//! Unit tests assert on the generator's output as text, which cannot catch
//! type mismatches against the generated state struct, language/edition
//! constructs accepted by this crate but rejected by the generated project
//! (issue #87), or Clippy warnings inside generated code (issue #103). This
//! gate generates `state_properties` -- which carries every component with
//! `enabled`, `visible` or `readonly` -- creates the Cargo project the IDE
//! would create (`cargo new` + `cargo add`), and runs both `cargo build` and
//! `cargo clippy --all-targets -- -D warnings` on each target, asserting both
//! exit codes.
//!
//! `#[ignore]` like its neighbours: it calls `cargo` inside `cargo`.
//!
//! ```text
//! cargo test -p crawrad-codegen --test gate_all_targets_build -- --ignored --nocapture
//! ```

mod comum;

use comum::manifesto_intocado;
use crawrad_ir::Document;
use crawrad_registry::Registry;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The `state_properties` form, carrying every component with `enabled`,
/// `visible` or `readonly`.
fn state_properties_form() -> Document {
    let json = include_str!(
        "../../../examples/components/state-properties-makepad/state_properties/src/form_main.crawform"
    );
    let doc = Document::from_json(json).expect("valid state_properties form");
    doc.validate().expect("state_properties form validates");
    doc
}

struct Target {
    name: &'static str,
    generator: Box<dyn crawrad_codegen::Gerador>,
    kind: crawrad_codegen::AlvoGerador,
}

fn targets() -> Vec<Target> {
    [
        crawrad_codegen::AlvoGerador::Slint,
        crawrad_codegen::AlvoGerador::Makepad,
        crawrad_codegen::AlvoGerador::Egui,
    ]
    .into_iter()
    .map(|kind| Target {
        name: kind.alvo_curto(),
        generator: kind.create_generator(),
        kind,
    })
    .collect()
}

/// A `cargo` inside the generated project, without the outer cargo's variables.
fn cargo(dest: &Path, args: &[&str]) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO"))
        .args(args)
        // Pin the Slint style instead of letting it resolve to "native", which
        // reads a file a RESTORED CI cache does not carry. `i-slint-backend-
        // selector`'s build script writes `SLINT_DEFAULT_STYLE.txt` two levels
        // above its `OUT_DIR`, and `i-slint-compiler`'s type loader reads it
        // while the `slint::slint!` macro expands. `Swatinem/rust-cache` keeps
        // the fingerprints that let cargo consider that build script fresh but
        // prunes the file itself, so the macro failed with
        //
        //     couldn't read .../target/debug/build/SLINT_DEFAULT_STYLE.txt
        //
        // Measured on 05/12/2026: the run on `main` that PASSED reported "No
        // cache found", and the next run, which restored that same run's cache,
        // failed here twice. So this was not flaky and not specific to one
        // branch -- a cold cache hid it and every later pull request would
        // have hit it.
        //
        // `fluent` is not an arbitrary pick: it is what `native` resolves to on
        // Windows, where this gate runs, and on a Linux or macOS machine
        // without Qt. In `i-slint-compiler`'s type loader an explicit style
        // short-circuits before the file is ever looked for, so the gate stops
        // depending on build-script output that CI does not preserve. The one
        // thing it no longer exercises is the native-style RESOLUTION, which is
        // Slint's own code reading its own artefact, not ours.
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
    (out.status.code(), text)
}

const GROUP_ROOT: &str = r#"[workspace]
members = ["app"]
resolver = "2"
default-members = ["app"]
"#;

fn project_deps(target: &Target, doc: &Document) -> Vec<crawrad_codegen::Dependencia> {
    crawrad_codegen::dependencias_do_projeto(target.kind, true, false)
        .into_iter()
        .chain(crawrad_codegen::component_dependencies(doc, target.kind))
        .collect()
}

/// The draft is whole when the group root is ours and the member already has
/// every dependency the IDE would add; anything less is rebuilt from scratch.
fn draft_intact(group: &Path, dest: &Path, deps: &[crawrad_codegen::Dependencia]) -> bool {
    if !manifesto_intocado(group, GROUP_ROOT) || !dest.join("src").is_dir() {
        return false;
    }
    std::fs::read_to_string(dest.join("Cargo.toml"))
        .is_ok_and(|manifest| deps.iter().all(|dep| manifest.contains(dep.nome())))
}

/// The `cargo new` and the `cargo add`s the IDE runs: the target's crates,
/// then the ones THIS form's components need.
fn prepare(dest: &Path, target: &Target, doc: &Document) {
    let group = dest.parent().expect("the member has a group");
    let deps = project_deps(target, doc);
    if draft_intact(group, dest, &deps) {
        return;
    }
    if dest.exists() {
        std::fs::remove_dir_all(dest).expect("remove the half draft");
    }
    std::fs::create_dir_all(group).expect("create the group root");
    std::fs::write(group.join("Cargo.toml"), GROUP_ROOT).expect("the group root");

    let name = dest.file_name().and_then(|n| n.to_str()).expect("the name");
    let (code, text) = cargo(
        group,
        &[
            "new",
            "--bin",
            "--vcs",
            "none",
            "--name",
            "gate_all_targets_build",
            name,
        ],
    );
    assert_eq!(code, Some(0), "`cargo new` failed (exit {code:?}):\n{text}");

    for dep in deps {
        let args = dep.args_cargo_add();
        let mut cmd = vec!["add"];
        cmd.extend(args.iter().map(String::as_str));
        let (code, text) = cargo(dest, &cmd);
        assert_eq!(
            code,
            Some(0),
            "`cargo add` of `{}` failed (exit {code:?}):\n{text}",
            dep.nome()
        );
    }
}

fn clean_src(dest: &Path) {
    for entry in std::fs::read_dir(dest.join("src")).expect("read src") {
        let path = entry.expect("an entry").path();
        if path
            .extension()
            .is_some_and(|ext| ext == "rs" || ext == "slint")
        {
            std::fs::remove_file(&path).expect("remove the old file");
        }
    }
}

/// **The gate.** The `state_properties` form generates, compiles via
/// `cargo build`, and passes `cargo clippy --all-targets -- -D warnings` on
/// all three targets (slint, makepad, egui).
#[test]
#[ignore = "builds and lints real projects on all three targets; run with --ignored"]
fn state_properties_form_compiles_on_all_three_targets() {
    let reg = Registry::builtin();
    let doc = state_properties_form();
    let mut failures = Vec::new();
    for target in targets() {
        let dest: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "../../target/gate-all-targets-build-{}/app",
            target.name
        ));
        prepare(&dest, &target, &doc);
        clean_src(&dest);

        let files = target
            .generator
            .gerar(&doc, "gate_all_targets_build", &reg)
            .unwrap_or_else(|err| panic!("[{}] code generation failed: {err}", target.name));
        crawrad_codegen::escrever(&dest, &files).expect("write the generated project");

        let (build_code, build_text) = cargo(&dest, &["build"]);
        let build_ok = build_code == Some(0);
        println!(
            "{} [build]: exit={build_code:?} ({})",
            target.name,
            if build_ok { "ok" } else { "FAILED" }
        );
        if !build_ok {
            failures.push(format!(
                "=== {} build (exit {build_code:?}) ===\n{build_text}",
                target.name
            ));
            continue;
        }

        // `-D warnings` after `--` applies only to the generated crate, not to
        // its dependencies (issue #103).
        let (clippy_code, clippy_text) =
            cargo(&dest, &["clippy", "--all-targets", "--", "-D", "warnings"]);
        let clippy_ok = clippy_code == Some(0);
        println!(
            "{} [clippy]: exit={clippy_code:?} ({})",
            target.name,
            if clippy_ok { "ok" } else { "FAILED" }
        );
        if !clippy_ok {
            failures.push(format!(
                "=== {} clippy (exit {clippy_code:?}) ===\n{clippy_text}",
                target.name
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "the generated state_properties project failed `cargo build` or `cargo clippy --all-targets -- -D warnings`:\n\n{}",
        failures.join("\n")
    );
}
