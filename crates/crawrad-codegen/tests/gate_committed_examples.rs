//! Committed examples freshness gate (issue #48).
//!
//! Walks every committed form project under `examples/`, regenerates its
//! `Dono::Gerador` files IN MEMORY, and asserts byte-for-byte equality with
//! what is checked into git.
//!
//! This test is intentionally NOT `#[ignore]`d: it runs in memory without
//! invoking `cargo` and guarantees no committed example can ship a designer or
//! entry point that the current generator would not write.

use std::path::{Path, PathBuf};

use crawrad_codegen::check::{FileStatus, check_project};
use crawrad_package::manifest::{FILE_NAME as MANIFEST_FILE, Manifest};
use crawrad_registry::Registry;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonicalize repo root")
}

fn workspace_registry(repo_root: &Path) -> Registry {
    let mut reg = Registry::builtin();
    let components_dir = repo_root.join("components");
    let Ok(entries) = std::fs::read_dir(&components_dir) else {
        return reg;
    };
    let mut manifests: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path().join(MANIFEST_FILE))
        .filter(|p| p.is_file())
        .collect();
    manifests.sort();
    for path in manifests {
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        let manifest: Manifest = serde_json::from_str(&text)
            .unwrap_or_else(|e| panic!("invalid manifest {}: {e}", path.display()));
        for component in manifest
            .to_components()
            .unwrap_or_else(|e| panic!("cannot convert {}: {e}", path.display()))
        {
            reg.register_external(component)
                .unwrap_or_else(|e| panic!("cannot register {}: {e}", path.display()));
        }
    }
    reg
}

fn discover_example_projects(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name == "target" || name == ".git" {
            continue;
        }
        subdirs.push(path);
    }
    subdirs.sort();

    let has_manifest = dir.join("Cargo.toml").is_file();
    let has_form = dir
        .join("src")
        .read_dir()
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| {
            let p = e.path();
            p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("crawform")
        });

    if has_manifest && has_form {
        out.push(dir.to_path_buf());
    }

    for sub in subdirs {
        discover_example_projects(&sub, out);
    }
}

#[test]
fn all_committed_examples_are_current() {
    let root = repo_root();
    let examples_dir = root.join("examples");
    let mut projects = Vec::new();
    discover_example_projects(&examples_dir, &mut projects);
    projects.sort();

    assert!(
        projects.len() >= 7,
        "expected at least 7 committed form examples under {}, found {}: {projects:?}",
        examples_dir.display(),
        projects.len()
    );

    let reg = workspace_registry(&root);
    let mut failures = Vec::new();

    for project in &projects {
        let rel_project = project
            .strip_prefix(&root)
            .unwrap_or(project)
            .display()
            .to_string()
            .replace('\\', "/");

        let report = check_project(project, &reg)
            .unwrap_or_else(|e| panic!("failed to check example `{rel_project}`: {e}"));

        for file in report.non_current() {
            let rel_file = format!(
                "{rel_project}/{}",
                file.path.display().to_string().replace('\\', "/")
            );
            let status_label = match file.status {
                FileStatus::Stale => "STALE",
                FileStatus::Unstamped => "UNSTAMPED",
                FileStatus::Current => unreachable!(),
            };
            let disk = file
                .disk_stamp
                .as_ref()
                .map(|s| s.label())
                .unwrap_or_else(|| "<none>".to_string());
            let expected = file
                .expected_stamp
                .as_ref()
                .map(|s| s.label())
                .unwrap_or_else(|| "<none>".to_string());
            failures.push(format!(
                "  - {rel_file} [{status_label}] (disk: {disk}; expected: {expected})\n    refresh: cargo run -p crawrad-codegen --example regenerate_project -- {rel_project}"
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "committed example(s) disagree with crawrad-codegen:\n{}",
        failures.join("\n")
    );
}
