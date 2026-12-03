//! The gate that ends the class of defect behind issues #42, #46, #48 and #101.
//!
//! Three times a correct fix took the blame for a defect it had already fixed,
//! because the binary under test did not contain it: a stale manifest (#42), a
//! stale generated form (#46), and a committed example whose `.designer.rs` had
//! been written by a generator carrying half the work (#101). Every time the
//! build stayed green and said nothing, because `cargo build` does not
//! regenerate a form -- only the IDE's Run button does.
//!
//! This test regenerates every committed example IN MEMORY and byte-compares
//! it with what is on disk, so a stale example is a failing test instead of
//! something the owner discovers by clicking.

use crate::check::{FileStatus, check_project, registry_with_workspace_components};
use std::path::{Path, PathBuf};

/// Every committed example project: found by locating each `.crawform` under
/// `examples/` and walking up to the directory that holds its `Cargo.toml`.
/// The form lives in `src/`, not beside the manifest, so the search goes from
/// the form outwards rather than from the manifest inwards.
fn committed_example_projects() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the workspace root is two levels above the codegen crate")
        .join("examples");
    let mut forms = Vec::new();
    collect_forms(&root, &mut forms);
    let mut found: Vec<PathBuf> = forms
        .iter()
        .filter_map(|form| project_root_of(form, &root))
        .collect();
    found.sort();
    found.dedup();
    found
}

/// Walks up from a `.crawform` to the nearest ancestor holding a `Cargo.toml`,
/// stopping at `examples/` so the search never escapes into the workspace.
fn project_root_of(form: &Path, boundary: &Path) -> Option<PathBuf> {
    let mut dir = form.parent()?;
    loop {
        if dir.join("Cargo.toml").is_file() {
            return Some(dir.to_path_buf());
        }
        if dir == boundary {
            return None;
        }
        dir = dir.parent()?;
    }
}

fn collect_forms(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            collect_forms(&path, out);
        } else if path.extension().is_some_and(|e| e == "crawform") {
            out.push(path);
        }
    }
}

#[test]
fn every_committed_example_matches_what_the_generator_writes_today() {
    let projects = committed_example_projects();
    // A sweep that reaches nothing passes for the wrong reason, which is the
    // exact failure mode this gate exists to prevent.
    assert!(
        projects.len() >= 7,
        "the sweep found only {} example project(s), so it is not reaching them:\n{projects:#?}",
        projects.len()
    );

    // The SAME resolution the regeneration example uses, from the library:
    // `contacts` and `contacts-edit` carry an installed `Connection` component
    // that `Registry::builtin()` alone does not know.
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the workspace root is two levels above the codegen crate")
        .to_path_buf();
    let reg = registry_with_workspace_components(&workspace);
    let mut stale = Vec::new();
    for project in &projects {
        let check = match check_project(project, &reg) {
            Ok(c) => c,
            Err(e) => {
                stale.push(format!("{}: check failed: {e:?}", project.display()));
                continue;
            }
        };
        for file in &check.files {
            if file.status != FileStatus::Current {
                stale.push(format!(
                    "{} -> {} is {:?}",
                    project.display(),
                    file.path.display(),
                    file.status
                ));
            }
        }
    }

    assert!(
        stale.is_empty(),
        "{} committed example file(s) are NOT what the generator writes today. \
         Regenerate each with:\n\n    cargo run -p crawrad-codegen --example \
         regenerate_project -- <target> <path>\n\n{}",
        stale.len(),
        stale.join("\n")
    );
}
