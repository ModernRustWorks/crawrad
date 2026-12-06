//! **Every house widget the Makepad target names is one the runtime declares.**
//!
//! # The silence this closes
//!
//! A Makepad `live_design!` error does not stop anything. The document fails to
//! expand, a line goes to the log, and the application **runs** — with the
//! widget simply absent from the screen. There is no panic, no red, no missing
//! symbol at link time, because the name is a string inside a DSL and not a
//! Rust path.
//!
//! So a generated application that asks for `<CrawradIconChevronUpp>` compiles
//! clean, passes every gate the project owns, starts, and shows a SpinEdit with
//! no arrows. That is the same defect as #89 one level up: something that is
//! missing, and nothing says so.
//!
//! # What it compares
//!
//! The **emitted** text — one form holding every class in the catalogue, in the
//! Makepad target — against the `pub <Name> =` declarations in the live DSL of
//! `crawrad-runtime-makepad`. Those declarations are what
//! `crawrad_runtime_makepad::live_design` registers, and the generated
//! application calls exactly that (`form_main.designer.rs`, next to
//! `makepad_widgets::live_design`), so the two sides of this comparison are the
//! two sides of the real contract.
//!
//! Reading the sibling crate's files from a test is the same thing
//! `tests/gate_all_targets_build.rs` does with `examples/`, and it is what lets
//! a cheap test stand in for a gate that would have to compile and run a
//! generated application.
//!
//! # What it does NOT check
//!
//! **Upstream's names.** `<Button>`, `<View>`, `<TextInput>` and the rest come
//! from `makepad-widgets`, and a typo there is caught by the DSL gate of the
//! runtime crate (`crawrad-runtime-makepad/tests/dsl_gate.rs`), which expands a
//! document for real. Only names beginning with `Crawrad` are ours, and only
//! ours are judged here.
//!
//! It also does not check that a declared widget *draws* anything — that is the
//! business of the runtime's own gates. This one answers one question: does the
//! name exist at all.

use crate::Gerador;
use crawrad_ir::{Document, Rect};
use crawrad_registry::Registry;

/// The prefix that marks a widget as this house's own.
const HOUSE: &str = "Crawrad";

/// A form with one of every class in the catalogue, so the widget referenced by
/// the class added tomorrow is swept tomorrow with no edit here.
fn every_class() -> Document {
    let r = Registry::builtin();
    let mut d = Document::new("form_main", "Form");
    {
        let root = d.node_mut("form_main").expect("the brand new root");
        root.set_rect(Rect::new(0.0, 0.0, 640.0, 420.0));
        root.set_name("form_main");
        root.set_text("Form1");
    }
    let mut y = 8.0;
    for desc in r.all() {
        if desc.class == "Form" {
            continue;
        }
        let id = r.suggest_id(desc.class, |i| d.node(i).is_some());
        let (w, h) = desc.default_size;
        let n = r
            .instantiate(desc.class, id, Rect::new(8.0, y, w, h))
            .expect("the catalogue instantiates what it lists");
        d.add_child("form_main", n).expect("it goes on the form");
        y += h + 4.0;
    }
    d.validate().expect("valid");
    d
}

/// Every `<Name>` the text references, house names only.
fn referenced(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find('<') {
        rest = &rest[at + 1..];
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if name.starts_with(HOUSE) && rest[name.len()..].starts_with('>') && !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

/// Every `pub <Name> =` the runtime crate declares in its live DSL.
fn declared_by_the_runtime() -> Vec<String> {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("crawrad-runtime-makepad")
        .join("src");
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    let mut stack = vec![src.clone()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("the runtime crate's src is readable") {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                files.push(path);
            }
        }
    }
    assert!(
        files.len() > 20,
        "only {} source file(s) found under {} -- the path is wrong and this \
         test would pass by finding nothing",
        files.len(),
        src.display()
    );
    let mut out: Vec<String> = Vec::new();
    for path in files {
        let text = std::fs::read_to_string(&path).expect("a source file");
        for line in text.lines() {
            let t = line.trim_start();
            let Some(after) = t.strip_prefix("pub ") else {
                continue;
            };
            let name: String = after
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if !name.starts_with(HOUSE) {
                continue;
            }
            // `pub Name = ...` is a live declaration; `pub Name(` or
            // `pub Name:` is Rust. The `=` is what registers it.
            if after[name.len()..].trim_start().starts_with('=') && !out.contains(&name) {
                out.push(name);
            }
        }
    }
    out
}

/// **The gate.** A name the generator writes is a name the runtime registers.
#[test]
fn every_house_widget_the_makepad_target_names_is_declared_by_the_runtime() {
    let doc = every_class();
    let reg = Registry::builtin();
    let declared = declared_by_the_runtime();

    let mut referenced_names: Vec<String> = Vec::new();
    for file in crate::GeradorMakepad
        .gerar(&doc, "app", &reg)
        .expect("generating")
    {
        for name in referenced(&file.conteudo) {
            if !referenced_names.contains(&name) {
                referenced_names.push(name);
            }
        }
    }

    assert!(
        referenced_names.len() >= 10,
        "only {} house widget(s) referenced by the whole catalogue -- a sweep \
         over nothing passes silently",
        referenced_names.len()
    );

    let missing: Vec<&String> = referenced_names
        .iter()
        .filter(|n| !declared.contains(n))
        .collect();
    assert!(
        missing.is_empty(),
        "the Makepad target names {} house widget(s) that \
         `crawrad-runtime-makepad` does not declare: {missing:?}\n\n\
         Makepad does not fail on this. The document would not expand, the \
         application would still run, and the widget would simply not be on \
         screen -- which is why a test has to say it.\n\n\
         Declared today ({}): {declared:?}",
        missing.len(),
        declared.len()
    );
}

/// The two readers, so a mistake in them cannot make the gate above
/// permissive by accident.
#[test]
fn the_readers_find_what_they_claim_to_find() {
    let refs = referenced(
        "a = <CrawradIconClose> { b = <Button> {} c = <CrawradComboBox> {} } d = <Crawrad",
    );
    assert_eq!(refs, vec!["CrawradIconClose", "CrawradComboBox"]);
    assert!(
        referenced("<CrawradThing> <CrawradThing>").len() == 1,
        "a name referenced twice is one name"
    );

    let declared = declared_by_the_runtime();
    for want in [
        "CrawradIcon",
        "CrawradIconChevronUp",
        "CrawradIconChevronDown",
        "CrawradIconClose",
        "CrawradIconCalendar",
        "CrawradIconClock",
    ] {
        assert!(
            declared.iter().any(|d| d == want),
            "{want} is declared in `icon.rs` and the reader must see it"
        );
    }
}
