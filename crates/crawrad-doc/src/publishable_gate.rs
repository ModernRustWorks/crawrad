//! Some crates of this workspace are meant for the world, and the rest are not.
//!
//! The owner's rule on #169 is a sentence — "not to be published without the
//! owner's order" — and a sentence does not stop `cargo publish`. This gate
//! makes the rule mechanical: every crate carries an explicit decision, and the
//! ones that are publishable are provably publishable.
//!
//! The second half is the part that was measured rather than guessed. A crate
//! cannot be published while it depends on a path dependency that is not itself
//! on crates.io, and the error arrives only when the publish is attempted:
//!
//! ```text
//! error: failed to prepare local package for uploading
//! Caused by: no matching package named `crawrad-note-format` found
//! ```
//!
//! That is fine for those published in order: the format, the macro, the
//! command. It stops being fine the moment somebody adds a
//! dependency on an IDE crate to one of them -- and nothing today would say so
//! until the day the publish is ordered.
//!
//! **Of `components/`, PortaDB and FluentSQL are public and the rest is not.**
//! They know nothing of CrawRAD, and serve a program made without it (#299).
//! A generated project reaches the others by local path --
//! `component_crate_path` writes `../components/datagrid` --, so nothing
//! consumes datagrid or gauge from crates.io.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The crates that may go to crates.io. Everything else says `publish = false`.
pub const PUBLIC: [&str; 16] = [
    "crawrad",
    "crawrad-note",
    "crawrad-note-format",
    "fluentsql",
    "fluentsql-macros",
    "fluentsql-portadb",
    "portadb",
    "portadb-core",
    "portadb-derive",
    "portadb-firebird",
    "portadb-memory",
    "portadb-mssql",
    "portadb-mysql",
    "portadb-postgres",
    "portadb-rusqlite",
    "portadb-sqlite",
];

/// What the gate needs from one crate's manifest.
#[derive(Debug, Default, Clone)]
pub struct Package {
    pub publish_denied: bool,
    pub has_publish_key: bool,
    pub missing_fields: Vec<String>,
    pub readme_missing: bool,
    /// Path dependencies: the name, and whether that entry carries a `version`.
    pub path_deps: Vec<(String, bool)>,
}

/// The fields crates.io shows, and a crate without them reads as abandoned.
const WANTED: [&str; 6] = [
    "description",
    "license",
    "repository",
    "keywords",
    "categories",
    "readme",
];

/// Reads every workspace crate's manifest.
pub fn packages(root: &Path) -> BTreeMap<String, Package> {
    let mut out = BTreeMap::new();
    for dir in ["crates", "components"] {
        let Ok(entries) = std::fs::read_dir(root.join(dir)) else {
            continue;
        };
        for entry in entries.flatten() {
            let folder = entry.path();
            let manifest: PathBuf = folder.join("Cargo.toml");
            let Ok(text) = std::fs::read_to_string(&manifest) else {
                continue;
            };
            let Ok(doc) = text.parse::<toml::Table>() else {
                continue;
            };
            let Some(package) = doc.get("package").and_then(|p| p.as_table()) else {
                continue;
            };
            let Some(name) = package.get("name").and_then(|n| n.as_str()) else {
                continue;
            };
            let publish = package.get("publish");
            let mut found = Package {
                has_publish_key: publish.is_some(),
                publish_denied: matches!(publish, Some(toml::Value::Boolean(false))),
                ..Package::default()
            };
            for field in WANTED {
                if !package.contains_key(field) {
                    found.missing_fields.push(field.to_string());
                }
            }
            if let Some(readme) = package.get("readme").and_then(|r| r.as_str())
                && !folder.join(readme).is_file()
            {
                found.readme_missing = true;
            }
            if let Some(deps) = doc.get("dependencies").and_then(|d| d.as_table()) {
                for (dep, value) in deps {
                    let table = value.as_table();
                    let is_path = table.is_some_and(|t| t.contains_key("path"))
                        || table.is_some_and(|t| {
                            t.get("workspace") == Some(&toml::Value::Boolean(true))
                        });
                    if is_path {
                        let has_version = table.is_some_and(|t| t.contains_key("version"))
                            || workspace_pins(root, dep);
                        found.path_deps.push((dep.clone(), has_version));
                    }
                }
            }
            out.insert(name.to_string(), found);
        }
    }
    out
}

/// Whether the workspace's own dependency table pins a version for this crate,
/// which is what a `workspace = true` entry inherits.
fn workspace_pins(root: &Path, dep: &str) -> bool {
    let Ok(text) = std::fs::read_to_string(root.join("Cargo.toml")) else {
        return false;
    };
    let Ok(doc) = text.parse::<toml::Table>() else {
        return false;
    };
    doc.get("workspace")
        .and_then(|w| w.as_table())
        .and_then(|w| w.get("dependencies"))
        .and_then(|d| d.as_table())
        .and_then(|d| d.get(dep))
        .and_then(|d| d.as_table())
        .is_some_and(|t| t.contains_key("version"))
}

/// Every reason a crate fails the gate, in the sentence a person needs.
pub fn violations(packages: &BTreeMap<String, Package>) -> Vec<String> {
    let mut bad = Vec::new();
    for (name, package) in packages {
        let public = PUBLIC.contains(&name.as_str());
        if !public && !package.publish_denied {
            bad.push(format!(
                "{name} is not one of the {} public crates, so its manifest must say \
                 `publish = false` — otherwise a workspace-wide publish would send it to crates.io",
                PUBLIC.len()
            ));
            continue;
        }
        if !public {
            continue;
        }
        if package.has_publish_key {
            bad.push(format!(
                "{name} is a public crate, so it must NOT carry a `publish` key"
            ));
        }
        if !package.missing_fields.is_empty() {
            bad.push(format!(
                "{name} goes to crates.io without {}",
                package.missing_fields.join(", ")
            ));
        }
        if package.readme_missing {
            bad.push(format!("{name} names a readme that is not a file"));
        }
        for (dep, has_version) in &package.path_deps {
            if !PUBLIC.contains(&dep.as_str()) {
                bad.push(format!(
                    "{name} is published but depends on {dep}, which is not published — \
                     `cargo publish` refuses with \"no matching package named `{dep}`\""
                ));
            } else if !has_version {
                bad.push(format!(
                    "{name} depends on {dep} by path with no version, so a published \
                     copy would have no way to find it"
                ));
            }
        }
    }
    bad
}

#[cfg(test)]
#[path = "test/publishable_gate/test.rs"]
mod tests;
