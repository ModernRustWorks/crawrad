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
    let alvo = args[0].as_str();
    let raiz = PathBuf::from(&args[1]);

    let gerador: Box<dyn Gerador> = match alvo {
        "makepad" => Box::new(GeradorMakepad),
        "egui" => Box::new(GeradorRxp),
        "slint" => Box::new(GeradorSlint),
        outro => {
            eprintln!("unknown target `{outro}`");
            std::process::exit(2);
        }
    };

    let forma = match achar_crawform(&raiz.join("src")) {
        Some(p) => p,
        None => {
            eprintln!("no .crawform under {}/src", raiz.display());
            std::process::exit(1);
        }
    };

    let doc = crawrad_ir::Document::load(&forma).unwrap_or_else(|e| {
        eprintln!("cannot read {}: {e:?}", forma.display());
        std::process::exit(1);
    });

    let nome = raiz
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("app")
        .to_string();

    let arquivos = gerador
        .gerar(&doc, &nome, &crawrad_registry::Registry::builtin())
        .unwrap_or_else(|e| {
            eprintln!("generation failed: {e:?}");
            std::process::exit(1);
        });

    let mut escritos = 0usize;
    for a in arquivos {
        if a.dono != Dono::Gerador {
            continue;
        }
        let destino = raiz.join(&a.caminho);
        if let Some(pai) = destino.parent() {
            let _ = std::fs::create_dir_all(pai);
        }
        let anterior = std::fs::read_to_string(&destino).unwrap_or_default();
        if anterior == a.conteudo {
            continue;
        }
        std::fs::write(&destino, &a.conteudo).unwrap_or_else(|e| {
            eprintln!("cannot write {}: {e}", destino.display());
            std::process::exit(1);
        });
        println!("written {}", a.caminho.display());
        escritos += 1;
    }
    println!("{alvo}: {escritos} generator-owned file(s) refreshed");
}

fn achar_crawform(dir: &Path) -> Option<PathBuf> {
    let entradas = std::fs::read_dir(dir).ok()?;
    for e in entradas.flatten() {
        let p = e.path();
        if p.extension().and_then(|s| s.to_str()) == Some("crawform") {
            return Some(p);
        }
    }
    None
}
