//! Regenerate a committed game example project from its `.crawflow`.
//!
//! Writes through [`crawrad_codegen::escrever`] so generator-owned files are
//! refreshed while user-owned files (`src/game/state.rs`, `src/game/<scene>.rs`)
//! are preserved (and only grown via `Adicao` if a new handler appears).
//!
//! ```text
//! cargo run -p crawrad-game --example regenerate_game -- examples/games/pong/pong
//! ```

use std::path::{Path, PathBuf};

use crawrad_codegen::escrever;
use crawrad_game::{Flow, emit};

fn find_crawflow(root: &Path) -> Option<PathBuf> {
    for dir in [root.to_path_buf(), root.join("src")] {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut matches: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("crawflow"))
            .collect();
        matches.sort();
        if let Some(first) = matches.into_iter().next() {
            return Some(first);
        }
    }
    None
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = match args.as_slice() {
        [root] => PathBuf::from(root),
        _ => {
            eprintln!("usage: regenerate_game <path to the game crate holding *.crawflow>");
            std::process::exit(2);
        }
    };

    let flow_path = find_crawflow(&root).unwrap_or_else(|| {
        eprintln!("no *.crawflow file found in {}", root.display());
        std::process::exit(1);
    });
    let json = std::fs::read_to_string(&flow_path).unwrap_or_else(|e| {
        eprintln!("failed to read {}: {e}", flow_path.display());
        std::process::exit(1);
    });
    let flow = Flow::from_json(&json).unwrap_or_else(|e| {
        eprintln!("invalid JSON in {}: {e}", flow_path.display());
        std::process::exit(1);
    });
    let crate_name = root.file_name().and_then(|n| n.to_str()).unwrap_or("game");

    let files = emit(&flow, crate_name).unwrap_or_else(|problems| {
        for p in &problems {
            eprintln!("{p}");
        }
        std::process::exit(1);
    });

    let report = escrever(&root, &files).unwrap_or_else(|e| {
        eprintln!("failed to write {}: {e}", root.display());
        std::process::exit(1);
    });

    println!(
        "regenerated {} (created: {}, rewritten: {}, preserved: {}, grown: {})",
        root.display(),
        report.criados.len(),
        report.reescritos.len(),
        report.preservados.len(),
        report.cresceram.len(),
    );
}
