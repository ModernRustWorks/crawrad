//! Public template gallery client and `index.toml` parser (#160).

use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use crate::cargo_template::fetch_git;
use crate::installed_templates::{self, Installed};

const INDEX_FILE: &str = "index.toml";
const DEFAULT_CATEGORY: &str = "Other";

/// Default public CrawRAD template gallery repository URL.
pub const GALLERY_URL: &str = "https://github.com/ModernRustWorks/crawrad-templates";

/// Where a gallery entry's template files live.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GallerySource {
    /// A relative subfolder inside the cloned gallery repository.
    Path(String),
    /// An external Git repository, optionally scoped to a relative subfolder.
    Git {
        url: String,
        subfolder: Option<String>,
    },
}

/// One template entry parsed from the gallery's `index.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryEntry {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub source: GallerySource,
}

#[derive(Deserialize)]
struct RawIndex {
    version: Option<toml::Value>,
    #[serde(default)]
    template: Vec<RawEntry>,
}

#[derive(Deserialize)]
struct RawEntry {
    id: Option<String>,
    name: Option<String>,
    category: Option<String>,
    description: Option<String>,
    path: Option<String>,
    git: Option<String>,
    subfolder: Option<String>,
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        if self.0.exists() {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

/// Returns the default per-user gallery cache directory (`<config_folder>/gallery`).
pub fn default_cache() -> Option<PathBuf> {
    Some(crate::workspace::config_folder()?.join("gallery"))
}

/// Parses a gallery `index.toml`, refusing unsupported versions and unsafe entries.
pub fn parse_index(text: &str) -> Result<Vec<GalleryEntry>, String> {
    let raw: RawIndex =
        toml::from_str(text).map_err(|e| format!("Invalid gallery index.toml: {e}"))?;

    match raw.version {
        Some(toml::Value::Integer(1)) => {}
        Some(other) => {
            return Err(format!("Unsupported gallery index version: {other}."));
        }
        None => {
            return Err("Missing gallery index version.".to_string());
        }
    }

    let mut entries = Vec::with_capacity(raw.template.len());
    for (idx, item) in raw.template.into_iter().enumerate() {
        let id = item
            .id
            .ok_or_else(|| format!("Gallery entry #{idx} is missing `id`."))?;
        if !is_safe_id(&id) {
            return Err(format!(
                "Gallery entry '{id}' has an invalid id (expected lowercase ASCII letters, digits, and `-`)."
            ));
        }

        let name = item
            .name
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("Gallery entry '{id}' is missing `name`."))?;

        let category = item
            .category
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| DEFAULT_CATEGORY.to_string());

        let description = item.description.unwrap_or_default();

        let source = match (item.path, item.git) {
            (Some(_), Some(_)) => {
                return Err(format!(
                    "Gallery entry '{id}' cannot specify both `path` and `git`."
                ));
            }
            (None, None) => {
                return Err(format!(
                    "Gallery entry '{id}' must specify either `path` or `git`."
                ));
            }
            (Some(path), None) => {
                validate_relative_subpath(&path, "path", &id)?;
                GallerySource::Path(path)
            }
            (None, Some(url)) => {
                let trimmed = url.trim().to_string();
                if trimmed.is_empty() {
                    return Err(format!("Gallery entry '{id}' has an empty `git` URL."));
                }
                if let Some(sub) = item.subfolder.as_deref() {
                    validate_relative_subpath(sub, "subfolder", &id)?;
                }
                GallerySource::Git {
                    url: trimmed,
                    subfolder: item.subfolder,
                }
            }
        };

        entries.push(GalleryEntry {
            id,
            name,
            category,
            description,
            source,
        });
    }

    Ok(entries)
}

/// Brings `url` into `cache` and parses its `index.toml`. The cache of before is only
/// replaced by one that was read: with no network, or with a broken list, it stays.
pub fn refresh(cache: &Path, url: &str) -> Result<Vec<GalleryEntry>, String> {
    let shown = cache.display();
    let incoming = cache.with_extension(format!("incoming-{}", std::process::id()));
    let _guard = TempDirGuard(incoming.clone());
    if incoming.exists() {
        std::fs::remove_dir_all(&incoming)
            .map_err(|e| format!("Failed to clear '{}': {e}", incoming.display()))?;
    }
    if let Some(parent) = cache.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create '{}': {e}", parent.display()))?;
    }
    fetch_git(url, &incoming)?;
    let entries = read_cached(&incoming)?;
    if cache.exists() {
        std::fs::remove_dir_all(cache)
            .map_err(|e| format!("Failed to clear gallery cache '{shown}': {e}"))?;
    }
    std::fs::rename(&incoming, cache)
        .map_err(|e| format!("Failed to keep the gallery in '{shown}': {e}"))?;
    Ok(entries)
}

/// Reads and parses `cache/index.toml` without touching the network.
pub fn read_cached(cache: &Path) -> Result<Vec<GalleryEntry>, String> {
    let index_path = cache.join(INDEX_FILE);
    let raw = std::fs::read_to_string(&index_path)
        .map_err(|e| format!("Failed to read '{}': {e}", index_path.display()))?;
    parse_index(&raw)
}

/// Installs `entry` into `store`, reading local gallery paths from `cache`.
pub fn install(store: &Path, cache: &Path, entry: &GalleryEntry) -> Result<Installed, String> {
    match &entry.source {
        GallerySource::Path(rel) => {
            validate_relative_subpath(rel, "path", &entry.id)?;
            installed_templates::install_folder(store, &cache.join(rel), Some(&entry.id))
        }
        GallerySource::Git {
            url,
            subfolder: None,
        } => installed_templates::install_git(store, url, Some(&entry.id)),
        GallerySource::Git {
            url,
            subfolder: Some(sub),
        } => {
            validate_relative_subpath(sub, "subfolder", &entry.id)?;
            if store.join(&entry.id).exists() {
                return Err(format!(
                    "a template named {} is already installed: remove it first",
                    entry.id
                ));
            }
            std::fs::create_dir_all(store).map_err(|e| {
                format!("Failed to create template store '{}': {e}", store.display())
            })?;

            let incoming = store.join(format!(".incoming-gallery-{}", std::process::id()));
            if incoming.exists() {
                let _ = std::fs::remove_dir_all(&incoming);
            }
            let _guard = TempDirGuard(incoming.clone());

            fetch_git(url, &incoming)?;
            installed_templates::install_folder(store, &incoming.join(sub), Some(&entry.id))
        }
    }
}

fn is_safe_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn validate_relative_subpath(raw: &str, field: &str, id: &str) -> Result<(), String> {
    if raw.trim().is_empty() {
        return Err(format!("Gallery entry '{id}' has an empty `{field}`."));
    }
    if raw.starts_with('/') || raw.starts_with('\\') {
        return Err(format!(
            "Gallery entry '{id}' `{field}` must be relative, got '{raw}'."
        ));
    }
    let bytes = raw.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(format!(
            "Gallery entry '{id}' `{field}` must not contain a drive prefix, got '{raw}'."
        ));
    }
    if raw.split(['/', '\\']).any(|seg| seg == "..") {
        return Err(format!(
            "Gallery entry '{id}' `{field}` must not contain `..`, got '{raw}'."
        ));
    }
    let path = Path::new(raw);
    if path.is_absolute()
        || path.components().any(|c| {
            matches!(
                c,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err(format!(
            "Gallery entry '{id}' `{field}` is not a safe relative path: '{raw}'."
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "test/gallery/test.rs"]
mod tests;
