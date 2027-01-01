//! **Writes a dependency in a `Cargo.toml` without asking Cargo.**
//!
//! `cargo add` resolves every dependency of the project to add one line. Once the crates
//! of CrawRAD are pinned to the public repository, that means downloading the repository,
//! and generating the code happens in the window of the IDE: it stopped until the download
//! ended. The line is known here, so it is written here, and what has to be downloaded is
//! downloaded by the build, which shows its progress.

use std::path::Path;

use crawrad_codegen::Dependencia;
use crawrad_codegen::dependencies::manifest_path;
use toml_edit::{Array, DocumentMut, InlineTable, Item, TableLike, Value};

use crate::workspace::MANIFEST;

/// Writes `dep` in the manifest of the folder `member`, or leaves the file alone when it
/// is already there with the features it needs.
///
/// # Errors
///
/// When the manifest cannot be read or written, or is not valid TOML.
pub fn add(member: &Path, dep: &Dependencia) -> Result<(), String> {
    let file = member.join(MANIFEST);
    let shown = file.display();
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{shown}: {e}"))?;
    let Some(new) = with_dependency(&text, member, dep)? else {
        return Ok(());
    };
    crawrad_os::safe_file::write(&file, new).map_err(|e| format!("{shown}: {e}"))
}

/// The manifest `text` of the folder `member` with `dep` in it; `None` when nothing changes.
///
/// A line already there keeps what the user wrote: only a feature that is missing is added,
/// and a `path` that no longer leads to the crate is corrected.
///
/// # Errors
///
/// When `text` is not valid TOML, or its `dependencies` is not a table.
pub fn with_dependency(
    text: &str,
    member: &Path,
    dep: &Dependencia,
) -> Result<Option<String>, String> {
    let mut doc = text
        .parse::<DocumentMut>()
        .map_err(|e| format!("{MANIFEST} is not valid: {}", e.message()))?;
    let all = doc
        .entry("dependencies")
        .or_insert_with(toml_edit::table)
        .as_table_like_mut()
        .ok_or_else(|| format!("`dependencies` of {MANIFEST} is not a table"))?;
    let changed = match all.get_mut(dep.nome()) {
        Some(written) => complete(written, member, dep),
        None => {
            all.insert(dep.nome(), new_line(member, dep));
            true
        }
    };
    Ok(changed.then(|| doc.to_string()))
}

fn new_line(member: &Path, dep: &Dependencia) -> Item {
    match dep {
        Dependencia::Registro { versao, .. } => toml_edit::value(versao.as_str()),
        Dependencia::Caminho { path, features, .. } => {
            let mut line = InlineTable::new();
            line.insert("path", path_from(member, path).into());
            if !features.is_empty() {
                line.insert("features", features.iter().collect::<Array>().into());
            }
            toml_edit::value(line)
        }
    }
}

/// Adds to a line already there what `dep` needs of it. Says whether it changed.
fn complete(written: &mut Item, member: &Path, dep: &Dependencia) -> bool {
    let Dependencia::Caminho { path, features, .. } = dep else {
        return false;
    };
    // `name = "1.0"` has no place for features.
    if let Some(version) = written.as_str().filter(|_| !features.is_empty()) {
        let mut line = InlineTable::new();
        line.insert("version", version.into());
        *written = toml_edit::value(line);
    }
    let Some(line) = written.as_table_like_mut() else {
        return false;
    };
    let moved = correct_path(line, member, path);
    add_features(line, features) || moved
}

fn correct_path(line: &mut dyn TableLike, member: &Path, path: &Path) -> bool {
    let wanted = path_from(member, path);
    let leads_there = |written: &str| {
        written == wanted
            || std::fs::canonicalize(member.join(written))
                .is_ok_and(|to| std::fs::canonicalize(path).is_ok_and(|from| from == to))
    };
    match line.get("path").and_then(Item::as_str) {
        Some(written) if !leads_there(written) => {
            line.insert("path", toml_edit::value(wanted));
            true
        }
        _ => false,
    }
}

fn add_features(line: &mut dyn TableLike, wanted: &[String]) -> bool {
    let mut on = line
        .get("features")
        .and_then(Item::as_array)
        .cloned()
        .unwrap_or_default();
    let before = on.len();
    for feature in wanted {
        if !on.iter().any(|o| o.as_str() == Some(feature)) {
            on.push(feature.as_str());
        }
    }
    let changed = on.len() > before;
    if changed {
        line.insert("features", Item::Value(Value::Array(on)));
    }
    changed
}

fn path_from(member: &Path, to: &Path) -> String {
    let path = manifest_path(member, to);
    path.to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
#[path = "test/manifest_dependency/test.rs"]
mod tests;
