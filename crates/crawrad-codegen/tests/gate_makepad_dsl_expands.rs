//! The gate that **expands the `live_design!` of a GENERATED application**
//! (issue #180).
//!
//! # The hole this file closes
//!
//! In Makepad 1.0.0 the DSL is a string `rustc` never reads, so an error in it
//! is not a build error: `Cx::apply_error` ends in a `println!`
//! (`makepad-platform-1.0.0/src/live_cx.rs:166`, `log.rs:103`). The widget goes
//! on instancing and returning `Some`, and the screen simply comes out missing
//! something.
//!
//! `crawrad-runtime-makepad/tests/dsl_gate.rs` asks the right question, but it
//! asks it of OUR crate's DSL. Measured while closing #89, nothing asked it of
//! the DSL the generator writes:
//!
//! - `gate_all_targets_build` compiles and lints the generated project — a DSL
//!   error is not a compile error, so it passes;
//! - `gate_fase3` runs the generated app and proves a click arrives — a widget
//!   that never expanded is not clicked;
//! - `gate_desenho_comparado` compares painted shapes, and its three arms are
//!   egui.
//!
//! So a generated application that names a widget which does not exist, or
//! sets a field a shader does not have, compiled clean, linted clean, started,
//! and was missing that widget on screen. That is the class of #89: something
//! absent, and nothing says so.
//!
//! # How it works
//!
//! The generated project is a **binary** crate, so an integration test cannot
//! `use` it. The gate therefore writes `src/dsl_probe.rs` into the generated
//! project and a `#[cfg(test)] mod` line into its `main.rs` — the user's own
//! project never sees either; they exist only inside this gate's scratch copy.
//! The probe then asks the generated app's own `App`, in its own namespace,
//! the two questions `dsl_gate.rs` asks of ours, and they are not the same
//! question:
//!
//! 1. **Expansion.** `App::register_main_module(cx)` then the module's own
//!    `live_design(cx)` — exactly what `app_main!` runs
//!    (`makepad-platform-1.0.0/src/app_main.rs:41` and `:47`) — and then
//!    `LiveRegistry::expand_all_documents(&mut errors)`
//!    (`makepad-live-compiler-1.0.0/src/live_registry.rs:945`), which hands
//!    the errors back **structured** instead of printing them. That is the
//!    whole reason any of this is possible.
//! 2. **Instantiation.** Measured here: a property the widget does not have
//!    expands perfectly clean. Makepad only objects when the value is
//!    APPLIED, and then only to the log. So the probe instances the `App` and
//!    the gate, which already runs it as a child process, **reads that
//!    child's output** for Makepad's error marks.
//!
//! # The gate proves itself, in the same run
//!
//! A gate that cannot see the defect it is named after is worse than none
//! (#124 is full of them). So after the clean run this test **breaks the DSL
//! on purpose, twice** — a widget class that does not exist and a property
//! that does not exist — and asserts the probe turns RED for each, then puts
//! it back. The two take different stages to catch, and the first version of
//! this file had only the first stage: the mutation phase is what said so.
//!
//! # What it does NOT catch
//!
//! The same rule as `dsl_gate.rs`: the gate covers exactly what the probe
//! instances, and nothing judges whether a valid value is the RIGHT value.
//! A colour that is wrong but parses, a `Fill` where `Fit` was meant, a
//! shader that compiles and paints badly — all green here, and all need
//! `gate_desenho_comparado` or an eye.
//!
//! ```text
//! cargo test -p crawrad-codegen --test gate_makepad_dsl_expands -- --ignored --nocapture
//! ```

mod comum;

use std::path::{Path, PathBuf};
use std::process::Command;

use crawrad_ir::Document;
use crawrad_registry::Registry;

/// The `state_properties` form: every component the catalogue has, so the DSL
/// under expansion is the widest one the generator writes.
fn state_properties_form() -> Document {
    let json = include_str!(
        "../../../examples/components/state-properties-makepad/state_properties/src/form_main.crawform"
    );
    let doc = Document::from_json(json).expect("valid state_properties form");
    doc.validate().expect("state_properties form validates");
    doc
}

/// A `cargo` inside the generated project, without the outer cargo's variables.
fn cargo(dest: &Path, args: &[&str]) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO"))
        .args(args)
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

/// The probe the gate writes into the generated project. It is the only code
/// here that runs **inside** the generated crate, which is the point: the
/// namespace it expands in is the user's, not ours.
const PROBE: &str = r#"//! Written by `gate_makepad_dsl_expands`, never by the generator (#180).
//!
//! The question is the one `crawrad-runtime-makepad/tests/dsl_gate.rs` asks of
//! our own crate, asked here of the application the generator wrote: does its
//! `live_design!` expand with no error at all? In Makepad 1.0.0 the answer is
//! otherwise a line of log that nobody reads.

use makepad_widgets::*;

#[test]
fn the_live_design_of_this_application_expands_without_error() {
    let mut cx = Cx::new(Box::new(|_, _| {}));

    // Exactly the two lines `app_main!` runs at startup, in its order
    // (makepad-platform-1.0.0/src/app_main.rs:41 and :47). Calling
    // `live_register` by hand instead registers `makepad_widgets` twice and
    // panics with `cant register same file twice`; leaving the module's own
    // `live_design` out registers no file at all, and the probe then expands
    // AIR -- it went green over a widget class that does not exist, and only
    // this gate's mutation phase said so.
    <crate::form_main_designer::App as LiveNew>::register_main_module(&mut cx);
    crate::form_main_designer::live_design(&mut cx);

    let mut errors = Vec::new();
    let registry = cx.live_registry.clone();
    let mut registry = registry.borrow_mut();
    registry.expand_all_documents(&mut errors);
    let report: Vec<String> = errors
        .drain(..)
        .map(|error| registry.live_error_to_live_file_error(error).to_string())
        .collect();
    assert!(
        report.is_empty(),
        "the generated live_design! did not expand clean -- on screen this is \
         a widget that simply is not there:\n{}",
        report.join("\n")
    );
    drop(registry);

    // ---- stage 2: instantiation -------------------------------------------
    //
    // Expansion does NOT see a property that the widget does not declare:
    // measured here on 06/12/2026, a `widthh:` expanded perfectly clean.
    // Makepad only complains when the value is APPLIED, and then only to the
    // log (`Cx::apply_error`, live_cx.rs:190). The gate reads this process's
    // output for those marks, which is why the probe prints instead of
    // asserting.
    //
    // The fonts come first: without them any `text_style` panics headless at
    // `draw_text.rs:599`.
    cx.live_scan_dependencies();
    cx.native_load_dependencies();
    let app = <crate::form_main_designer::App as LiveNew>::new_main(&mut cx);
    assert!(
        app.is_some(),
        "the generated App was not found in the expanded DSL"
    );

    // A face is chosen while the application runs, so its files have to be
    // loaded even though no control names them.
    use crawrad_runtime_makepad::faces::{Face, over};
    for face in [Face::Regular, Face::Bold, Face::Italic, Face::BoldItalic] {
        assert!(!over(&mut cx, face).is_empty(), "{face:?} is not loaded");
    }

    println!("<<<CRAWRAD-GENERATED-DSL-OK>>>");
}
"#;

/// The line that makes the probe part of the binary crate under `cargo test`.
const PROBE_MOD: &str = "\n#[cfg(test)]\n#[path = \"dsl_probe.rs\"]\nmod dsl_probe;\n";

/// The mark the probe prints when it got all the way through.
const MARK_OK: &str = "<<<CRAWRAD-GENERATED-DSL-OK>>>";

/// Every textual mark Makepad uses to report a DSL error, copied from
/// `crawrad-runtime-makepad/tests/dsl_gate.rs` — the same log lines, read from
/// a different child. The level (`Error`/`Log`) does not appear in the text
/// (`makepad-platform-1.0.0/src/log.rs:103`), so the marks are the first words
/// of the message.
const ERROR_MARKS: &[&str] = &[
    "Apply error:",
    "Apply without file",
    "- Error ",
    "Cannot find main file id",
    "Could not load resource",
];

/// Collects from the text every line that carries a Makepad error mark.
fn collect_errors(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| ERROR_MARKS.iter().any(|mark| line.contains(mark)))
        .map(|line| line.trim().to_string())
        .collect()
}

fn project_deps(doc: &Document) -> Vec<crawrad_codegen::Dependencia> {
    let kind = crawrad_codegen::AlvoGerador::Makepad;
    crawrad_codegen::dependencias_do_projeto(kind, true, false)
        .into_iter()
        .chain(crawrad_codegen::component_dependencies(doc, kind))
        .collect()
}

/// The draft is whole when the group root is ours and the member already has
/// every dependency the IDE would add; anything less is rebuilt from scratch.
fn draft_intact(group: &Path, dest: &Path, deps: &[crawrad_codegen::Dependencia]) -> bool {
    if !comum::manifesto_intocado(group, GROUP_ROOT) || !dest.join("src").is_dir() {
        return false;
    }
    std::fs::read_to_string(dest.join("Cargo.toml"))
        .is_ok_and(|manifest| deps.iter().all(|dep| manifest.contains(dep.nome())))
}

/// The `cargo new` and the `cargo add`s the IDE runs.
fn prepare(dest: &Path, doc: &Document) {
    let group = dest.parent().expect("the member has a group");
    let deps = project_deps(doc);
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
            "gate_makepad_dsl_expands",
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
        if path.extension().is_some_and(|ext| ext == "rs") {
            std::fs::remove_file(&path).expect("remove the old file");
        }
    }
}

/// Writes the generated project, then the probe beside it.
fn generate_with_probe(dest: &Path, doc: &Document, reg: &Registry) {
    clean_src(dest);
    let files = crawrad_codegen::AlvoGerador::Makepad
        .create_generator()
        .gerar(doc, "gate_makepad_dsl_expands", reg)
        .unwrap_or_else(|err| panic!("code generation failed: {err}"));
    crawrad_codegen::escrever(dest, &files).expect("write the generated project");

    let src = dest.join("src");
    std::fs::write(src.join("dsl_probe.rs"), PROBE).expect("write the probe");
    let main = src.join("main.rs");
    let mut text = std::fs::read_to_string(&main).expect("the generated main.rs");
    assert!(
        !text.contains("mod dsl_probe"),
        "the generator must never emit the gate's probe"
    );
    text.push_str(PROBE_MOD);
    std::fs::write(&main, text).expect("teach main.rs about the probe");
}

/// Runs the probe inside the generated project.
fn run_probe(dest: &Path) -> (bool, String) {
    let (code, text) = cargo(
        dest,
        &[
            "test",
            "--bin",
            "gate_makepad_dsl_expands",
            "--",
            "--exact",
            "dsl_probe::the_live_design_of_this_application_expands_without_error",
            "--nocapture",
        ],
    );
    // The exit code alone is not the verdict: a property Makepad does not
    // know is a LINE OF LOG and the test still passes. The marks are what
    // make stage 2 bite.
    let errors = collect_errors(&text);
    let ok = code == Some(0) && errors.is_empty() && text.contains(MARK_OK);
    if !errors.is_empty() {
        return (
            false,
            format!("{}\n--- makepad said:\n{}", text, errors.join("\n")),
        );
    }
    (ok, text)
}

/// **The gate.** The generated application's own `live_design!` expands with
/// no error -- and the same run proves the probe can still see one.
#[test]
#[ignore = "builds a real generated project and runs cargo inside cargo; run with --ignored"]
fn the_generated_application_expands_its_own_live_design() {
    let reg = Registry::builtin();
    let doc = state_properties_form();
    let dest: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/gate-makepad-dsl/app");
    prepare(&dest, &doc);
    generate_with_probe(&dest, &doc, &reg);

    // ---- phase 1: the DSL the generator writes today -----------------------
    let (ok, text) = run_probe(&dest);
    assert!(
        ok,
        "the generated application's live_design! did not expand clean:\n{text}"
    );
    println!("[clean] the generated DSL expanded with no error");

    // ---- phase 2: the gate proves it can still see a defect -----------------
    //
    // One letter in one widget name. This is the realistic mistake — it is
    // exactly what #89 was: a name that is not there, and a screen missing a
    // piece with nothing said.
    let designer = dest.join("src/form_main.designer.rs");
    let good = std::fs::read_to_string(&designer).expect("the generated designer file");

    // Two mutations, because they take two DIFFERENT stages to catch, and a
    // gate that only had the first would have let the commoner mistake pass.
    for (what, from, to, stage) in [
        (
            "a widget class that does not exist",
            "<View> {",
            "<Viewww> {",
            "expansion",
        ),
        (
            "a property the widget does not declare",
            "width: Fit, height: Fit",
            "widthh: Fit, height: Fit",
            "instantiation",
        ),
    ] {
        let broken = good.replacen(from, to, 1);
        assert_ne!(
            broken, good,
            "the generated DSL has no `{from}` in it: this mutation needs a new target"
        );
        std::fs::write(&designer, &broken).expect("break the DSL on purpose");
        let (still_ok, mutated_text) = run_probe(&dest);
        std::fs::write(&designer, &good).expect("put the DSL back");
        assert!(
            !still_ok,
            "**the gate has stopped measuring**: {what} went through clean at \
             the {stage} stage. Everything this file claims to protect is \
             unprotected.\n{mutated_text}"
        );
        println!("[mutation/{stage}] {what} turns the probe red, as it must");
    }
}
