//! Regenerate a committed example project from its `.crawform`.
//!
//! The examples under `examples/` carry generated `src/main.rs` and
//! `src/*.designer.rs` files in git. This CLI delegates project resolution,
//! target dispatch, and byte-identical skipping to
//! [`crawrad_codegen::check::regenerate_project`] so the refresher and the
//! freshness gate share a single implementation.
//!
//! Only `Dono::Gerador` files are written: anything the user owns
//! (`src/<form>.rs`, `Cargo.toml`) is left untouched.
//!
//! ```text
//! cargo run -p crawrad-codegen --example regenerate_project -- \
//!     slint examples/components/state-properties-slint/state_properties
//!
//! # Target can also be inferred from Cargo.toml:
//! cargo run -p crawrad-codegen --example regenerate_project -- \
//!     examples/components/state-properties-slint/state_properties
//! ```

use crawrad_codegen::check::{
    regenerate_project, registry_with_workspace_components, target_from_str,
};
use std::path::{Path, PathBuf};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (target, root) = match args.as_slice() {
        [root] => (None, PathBuf::from(root)),
        [target_name, root] => {
            let Some(target) = target_from_str(target_name) else {
                eprintln!("unknown target `{target_name}`");
                std::process::exit(2);
            };
            (Some(target), PathBuf::from(root))
        }
        _ => {
            eprintln!(
                "usage: regenerate_project [makepad|egui|slint] <path to the crate holding src/*.crawform>"
            );
            std::process::exit(2);
        }
    };

    let registry = registry_with_workspace_components(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .as_path(),
    );
    let (resolved_target, written) =
        regenerate_project(&root, target, &registry).unwrap_or_else(|e| {
            eprintln!("regeneration failed: {e}");
            std::process::exit(1);
        });

    for path in &written {
        println!("written {}", path.display());
    }
    println!(
        "{}: {} generator-owned file(s) refreshed",
        resolved_target.alvo_curto(),
        written.len()
    );
}
