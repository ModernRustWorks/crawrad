//! Regenerate a committed example project from its `.crawform`.
//!
//! The examples under `examples/<target>/` carry a generated `.designer.rs`
//! in git, and until now there was NO way to refresh one outside the IDE. That
//! gap cost real confidence: merging #91 (the date icon) and #94 (the
//! Pagination buttons) both regenerated `form_main.designer.rs`, the merge
//! kept one of the two, and the example shipped a designer produced by a
//! generator that had only half the work in it. The window looked wrong and
//! the generator was innocent.
//!
//! Only `Dono::Gerador` files are written: anything the user owns
//! (`main.rs`, the hand-written form module) is left exactly as it is.
//!
//! ```text
//! cargo run -p crawrad-codegen --example regenerate_project -- \
//!     slint examples/slint/state_properties/state_properties
//! ```

use crawrad_codegen::targets::egui::GeradorRxp;
use crawrad_codegen::targets::makepad::GeradorMakepad;
use crawrad_codegen::targets::slint::GeradorSlint;
use crawrad_codegen::{Dono, Gerador};
use std::path::{Path, PathBuf};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!(
            "usage: regenerate_project <makepad|egui|slint> <path to the crate holding src/*.crawform>"
        );
        std::process::exit(2);
    }
    let target = args[0].as_str();
    let root = PathBuf::from(&args[1]);

    let generator: Box<dyn Gerador> = match target {
        "makepad" => Box::new(GeradorMakepad),
        "egui" => Box::new(GeradorRxp),
        "slint" => Box::new(GeradorSlint),
        other => {
            eprintln!("unknown target `{other}`");
            std::process::exit(2);
        }
    };

    let form_path = match find_crawform(&root.join("src")) {
        Some(p) => p,
        None => {
            eprintln!("no .crawform under {}/src", root.display());
            std::process::exit(1);
        }
    };

    let doc = crawrad_ir::Document::load(&form_path).unwrap_or_else(|e| {
        eprintln!("cannot read {}: {e:?}", form_path.display());
        std::process::exit(1);
    });

    let crate_name = root
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("app")
        .to_string();

    let files = generator
        .gerar(&doc, &crate_name, &crawrad_registry::Registry::builtin())
        .unwrap_or_else(|e| {
            eprintln!("generation failed: {e:?}");
            std::process::exit(1);
        });

    let mut written = 0usize;
    for a in files {
        if a.dono != Dono::Gerador {
            continue;
        }
        let destination = root.join(&a.caminho);
        if let Some(parent) = destination.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let previous = std::fs::read_to_string(&destination).unwrap_or_default();
        if previous == a.conteudo {
            continue;
        }
        std::fs::write(&destination, &a.conteudo).unwrap_or_else(|e| {
            eprintln!("cannot write {}: {e}", destination.display());
            std::process::exit(1);
        });
        println!("written {}", a.caminho.display());
        written += 1;
    }
    println!("{target}: {written} generator-owned file(s) refreshed");
}

fn find_crawform(dir: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for e in entries.flatten() {
        let p = e.path();
        if p.extension().and_then(|s| s.to_str()) == Some("crawform") {
            return Some(p);
        }
    }
    None
}
