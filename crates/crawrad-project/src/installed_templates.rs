//! Store of user-installed `cargo-generate` templates under `<config_folder>/templates/<id>/`.

use crate::cargo_template::{CargoTemplate, fetch_git};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::cargo_template::SOURCE_FILE;
const DEFAULT_CATEGORY: &str = "Other";
const FALLBACK_ID: &str = "template";

/// Metadata for a single installed template in the user's template store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub source: String,
    pub path: PathBuf,
}

#[derive(Debug, Serialize, Deserialize)]
struct SourceRecord {
    source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    path: Option<String>,
    installed: String,
}

struct IncomingGuard(PathBuf);

impl Drop for IncomingGuard {
    fn drop(&mut self) {
        if self.0.exists() {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

/// Returns the default per-user template store directory (`<config_folder>/templates`).
pub fn default_store() -> Option<PathBuf> {
    Some(crate::workspace::config_folder()?.join("templates"))
}

/// Whether `source` looks like a Git URL rather than a local folder path.
pub fn is_git_source(source: &str) -> bool {
    let trimmed = source.trim();
    ["http://", "https://", "git@", "ssh://", "file://"]
        .iter()
        .any(|prefix| trimmed.starts_with(prefix))
}

/// Lists all valid templates in `store`, sorted by category then name.
///
/// Sub-folders that fail to open as a template are skipped.
pub fn list(store: &Path) -> Vec<Installed> {
    let Ok(entries) = std::fs::read_dir(store) else {
        return Vec::new();
    };

    let mut items = Vec::new();
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_dir() {
            continue;
        }

        let id = entry.file_name().to_string_lossy().into_owned();
        if id.starts_with('.') {
            continue;
        }

        let folder = entry.path();
        let Ok(template) = CargoTemplate::open(&folder) else {
            continue;
        };

        let source = read_source_label(&folder);
        items.push(build_installed(id, &template, source, folder));
    }

    items.sort_by(|a, b| {
        a.category
            .cmp(&b.category)
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.id.cmp(&b.id))
    });
    items
}

/// Installs a template by copying `from` (excluding `.git/` and `target/`) into `store/<id>`.
pub fn install_folder(store: &Path, from: &Path, id: Option<&str>) -> Result<Installed, String> {
    let template = CargoTemplate::open(from)?;
    let resolved_id = match id {
        Some(raw) => sanitize_id(raw),
        None => {
            let folder_name = from
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            sanitize_id(&folder_name)
        }
    };

    let dest = store.join(&resolved_id);
    if dest.exists() {
        return Err(format!(
            "a template named {resolved_id} is already installed: remove it first"
        ));
    }

    std::fs::create_dir_all(store)
        .map_err(|e| format!("Failed to create template store '{}': {e}", store.display()))?;

    if let Err(err) = copy_template_dir(from, &dest) {
        let _ = std::fs::remove_dir_all(&dest);
        return Err(err);
    }

    let from_str = from.to_string_lossy().into_owned();
    let record = SourceRecord {
        source: "folder".to_string(),
        url: None,
        path: Some(from_str.clone()),
        installed: unix_timestamp_string(),
    };
    if let Err(err) = write_source_record(&dest, &record) {
        let _ = std::fs::remove_dir_all(&dest);
        return Err(err);
    }

    let source_label = format!("folder {from_str}");
    Ok(build_installed(resolved_id, &template, source_label, dest))
}

/// Installs a template by cloning `url` into a temporary folder inside `store` and moving it to `store/<id>`.
pub fn install_git(store: &Path, url: &str, id: Option<&str>) -> Result<Installed, String> {
    let resolved_id = match id {
        Some(raw) => sanitize_id(raw),
        None => id_from_git_url(url),
    };

    let dest = store.join(&resolved_id);
    if dest.exists() {
        return Err(format!(
            "a template named {resolved_id} is already installed: remove it first"
        ));
    }

    std::fs::create_dir_all(store)
        .map_err(|e| format!("Failed to create template store '{}': {e}", store.display()))?;

    let incoming = store.join(format!(".incoming-{}", std::process::id()));
    if incoming.exists() {
        let _ = std::fs::remove_dir_all(&incoming);
    }
    let _guard = IncomingGuard(incoming.clone());

    fetch_git(url, &incoming)?;
    let template = CargoTemplate::open(&incoming)?;

    std::fs::rename(&incoming, &dest).map_err(|e| {
        format!(
            "Failed to move cloned template into '{}': {e}",
            dest.display()
        )
    })?;

    let _ = std::fs::remove_dir_all(dest.join(".git"));
    let _ = std::fs::remove_dir_all(dest.join("target"));

    let trimmed_url = url.trim().to_string();
    let record = SourceRecord {
        source: "git".to_string(),
        url: Some(trimmed_url.clone()),
        path: None,
        installed: unix_timestamp_string(),
    };
    if let Err(err) = write_source_record(&dest, &record) {
        let _ = std::fs::remove_dir_all(&dest);
        return Err(err);
    }

    let source_label = format!("git {trimmed_url}");
    Ok(build_installed(resolved_id, &template, source_label, dest))
}

/// Removes the installed template `id` from `store`.
///
/// Refuses empty ids, `.`, ids containing path separators or `..`, and unknown ids.
pub fn remove(store: &Path, id: &str) -> Result<(), String> {
    // A whitelist, the same rule ids are made with: on Windows `C:` passes
    // every blacklist and `store.join("C:")` is NOT inside the store -- it is
    // the drive's current folder, and removing it would empty that.
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(format!("Invalid template id '{id}'."));
    }

    let target = store.join(id);
    if !target.exists() || !target.is_dir() {
        return Err(format!("Template '{id}' is not installed."));
    }

    std::fs::remove_dir_all(&target)
        .map_err(|e| format!("Failed to remove template '{id}': {e}"))?;
    Ok(())
}

/// Counts installed templates per category, sorted alphabetically by category name.
pub fn categories(list: &[Installed]) -> Vec<(String, usize)> {
    let mut counts = BTreeMap::new();
    for item in list {
        *counts.entry(item.category.clone()).or_insert(0) += 1;
    }
    counts.into_iter().collect()
}

fn build_installed(
    id: String,
    template: &CargoTemplate,
    source: String,
    path: PathBuf,
) -> Installed {
    let meta = template.meta();
    let name = meta
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map_or_else(|| display_name_from_id(&id), String::from);
    let category = meta
        .category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_CATEGORY)
        .to_string();
    let description = meta.description.clone().unwrap_or_default();

    Installed {
        id,
        name,
        category,
        description,
        source,
        path,
    }
}

fn display_name_from_id(id: &str) -> String {
    let replaced = id.replace(['-', '_'], " ");
    let mut chars = replaced.chars();
    match chars.next() {
        Some(first) => {
            let mut out = first.to_uppercase().to_string();
            out.push_str(chars.as_str());
            out
        }
        None => String::new(),
    }
}

fn sanitize_id(raw: &str) -> String {
    let sanitized: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    if sanitized.is_empty() {
        FALLBACK_ID.to_string()
    } else {
        sanitized
    }
}

fn id_from_git_url(url: &str) -> String {
    let trimmed = url.trim().trim_end_matches(['/', '\\']);
    let last = trimmed.rsplit(['/', '\\', ':']).next().unwrap_or("");
    let without_git = last.strip_suffix(".git").unwrap_or(last);
    sanitize_id(without_git)
}

fn copy_template_dir(src: &Path, dst: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dst)
        .map_err(|e| format!("Failed to create directory '{}': {e}", dst.display()))?;

    let entries = std::fs::read_dir(src)
        .map_err(|e| format!("Failed to read directory '{}': {e}", src.display()))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("Failed to read directory entry: {e}"))?;
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy();
        let file_type = entry
            .file_type()
            .map_err(|e| format!("Failed to inspect '{}': {e}", entry.path().display()))?;

        if file_type.is_dir() {
            if name == ".git" || name == "target" {
                continue;
            }
            copy_template_dir(&entry.path(), &dst.join(&file_name))?;
        } else if file_type.is_file() {
            if name == SOURCE_FILE {
                continue;
            }
            std::fs::copy(entry.path(), dst.join(&file_name)).map_err(|e| {
                format!(
                    "Failed to copy '{}' to '{}': {e}",
                    entry.path().display(),
                    dst.join(&file_name).display()
                )
            })?;
        }
    }

    Ok(())
}

fn write_source_record(dir: &Path, record: &SourceRecord) -> Result<(), String> {
    let serialized = toml::to_string(record)
        .map_err(|e| format!("Failed to serialize template source metadata: {e}"))?;
    let path = dir.join(SOURCE_FILE);
    std::fs::write(&path, serialized)
        .map_err(|e| format!("Failed to write '{}': {e}", path.display()))
}

fn read_source_label(dir: &Path) -> String {
    let path = dir.join(SOURCE_FILE);
    let Ok(raw) = std::fs::read_to_string(path) else {
        return String::new();
    };
    let Ok(record) = toml::from_str::<SourceRecord>(&raw) else {
        return String::new();
    };
    match record.source.as_str() {
        "git" => record.url.map(|u| format!("git {u}")).unwrap_or_default(),
        "folder" => record
            .path
            .map(|p| format!("folder {p}"))
            .unwrap_or_default(),
        _ => String::new(),
    }
}

fn unix_timestamp_string() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .to_string()
}

#[cfg(test)]
#[path = "test/installed_templates/test.rs"]
mod tests;
