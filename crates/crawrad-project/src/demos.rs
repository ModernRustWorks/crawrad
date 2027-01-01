//! The finished programs of `crawrad-demos` (#610): the list of this version of CrawRAD,
//! and a copy of one of them as a project of the person.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use serde::Deserialize;

use crate::cargo_template::fetch_git_at;
use crate::gallery::{TempDirGuard, validate_relative_subpath};

/// The public repository of the demos.
pub const DEMOS_URL: &str = "https://github.com/ModernRustWorks/crawrad-demos";
const INDEX_FILE: &str = "demos.toml";

/// One program of the list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Demo {
    pub id: String,
    pub name: String,
    pub group: String,
    /// One line, under the picture.
    pub summary: String,
    /// What it is, in a few lines.
    pub about: String,
    #[serde(default)]
    pub shows: Vec<String>,
    #[serde(default)]
    pub runs_on: Vec<String>,
    /// The folder of the project, counted from the list.
    pub folder: String,
    pub picture: String,
}

/// What the network brought.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brought {
    pub demos: Vec<Demo>,
    /// This version has no demos of its own yet: these are the newest ones.
    pub newest: bool,
}

#[derive(Deserialize)]
struct Index {
    version: i64,
    #[serde(default)]
    demo: Vec<Demo>,
}

/// The tag of the demos of `version`: `1.0.3` uses the ones of `v1.0`.
pub fn tag(version: &str) -> String {
    let parts: Vec<&str> = version.split(['.', '-']).take(2).collect();
    format!("v{}", parts.join("."))
}

/// Where the demos of `tag` are kept on this computer.
pub fn default_cache(tag: &str) -> Option<PathBuf> {
    Some(crate::workspace::config_folder()?.join("demos").join(tag))
}

/// Reads the list, refusing one this version does not know and any path out of it.
pub fn parse(text: &str) -> Result<Vec<Demo>, String> {
    let index: Index =
        toml::from_str(text).map_err(|e| format!("The list of demos cannot be read: {e}"))?;
    if index.version != 1 {
        let version = index.version;
        return Err(format!(
            "The list of demos is of version {version}, which needs a newer CrawRAD."
        ));
    }
    for (at, demo) in index.demo.iter().enumerate() {
        for (field, path) in [("folder", &demo.folder), ("picture", &demo.picture)] {
            validate_relative_subpath(path, field, &demo.id)?;
        }
        if index.demo[..at].iter().any(|other| other.id == demo.id) {
            return Err(format!("The list of demos has '{}' twice.", demo.id));
        }
    }
    Ok(index.demo)
}

/// Where the source of `demo` is read, in the browser.
pub fn source(demo: &Demo) -> String {
    format!("{DEMOS_URL}/tree/main/{}", demo.folder)
}

/// The list brought last time, with no network.
pub fn saved(cache: &Path) -> Result<Vec<Demo>, String> {
    let index = cache.join(INDEX_FILE);
    let text = std::fs::read_to_string(&index)
        .map_err(|e| format!("Failed to read '{}': {e}", index.display()))?;
    parse(&text)
}

/// Brings the demos of `tag` from `url` into `cache`. What was there is only replaced by a
/// list that was read.
pub fn bring(cache: &Path, url: &str, tag: &str) -> Result<Brought, String> {
    // The screen and an agent can ask at the same time: each fetch has a folder of its own.
    static FETCHES: AtomicU32 = AtomicU32::new(0);
    let fetch = FETCHES.fetch_add(1, Ordering::Relaxed);
    let incoming = cache.with_extension(format!("incoming-{}-{fetch}", std::process::id()));
    let _guard = TempDirGuard(incoming.clone());
    clear(&incoming)?;
    if let Some(parent) = cache.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create '{}': {e}", parent.display()))?;
    }
    let newest = fetch_git_at(url, Some(tag), &incoming).is_err();
    if newest {
        clear(&incoming)?;
        fetch_git_at(url, None, &incoming)?;
    }
    let demos = saved(&incoming)?;
    clear(cache)?;
    std::fs::rename(&incoming, cache)
        .map_err(|e| format!("Failed to keep the demos in '{}': {e}", cache.display()))?;
    Ok(Brought { demos, newest })
}

/// Copies `demo` to `into`, a folder that does not exist or is empty. A copy that stops in
/// the middle leaves nothing.
pub fn copy(cache: &Path, demo: &Demo, into: &Path) -> Result<PathBuf, String> {
    validate_relative_subpath(&demo.folder, "folder", &demo.id)?;
    let shown = into.display();
    let from = cache.join(&demo.folder);
    if !from.join("Cargo.toml").is_file() {
        return Err(format!(
            "'{}' did not come with the list of demos.",
            demo.name
        ));
    }
    let taken = std::fs::read_dir(into).map(|mut inside| inside.next().is_some());
    if into.exists() && taken.unwrap_or(true) {
        return Err(format!(
            "'{shown}' already has something: choose another folder."
        ));
    }
    let parent = into.parent().filter(|p| !p.as_os_str().is_empty());
    let (Some(parent), Some(name)) = (parent, into.file_name()) else {
        return Err(format!("'{shown}' is not a folder a project can go in."));
    };
    std::fs::create_dir_all(parent)
        .map_err(|e| format!("Failed to create '{}': {e}", parent.display()))?;
    let part = format!(
        ".{}.incoming-{}",
        name.to_string_lossy(),
        std::process::id()
    );
    let part = parent.join(part);
    let _guard = TempDirGuard(part.clone());
    clear(&part)?;
    copy_files(&from, &part).map_err(|e| format!("Failed to copy to '{shown}': {e}"))?;
    if into.exists() {
        std::fs::remove_dir(into).map_err(|e| format!("Failed to use '{shown}': {e}"))?;
    }
    std::fs::rename(&part, into).map_err(|e| format!("Failed to create '{shown}': {e}"))?;
    Ok(into.to_path_buf())
}

fn clear(folder: &Path) -> Result<(), String> {
    if !folder.exists() {
        return Ok(());
    }
    std::fs::remove_dir_all(folder)
        .map_err(|e| format!("Failed to clear '{}': {e}", folder.display()))
}

/// Everything but what a build left and what points out of the folder.
fn copy_files(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let (entry, kind) = entry.and_then(|e| e.file_type().map(|kind| (e, kind)))?;
        let at = to.join(entry.file_name());
        if kind.is_dir() && entry.file_name() != "target" {
            copy_files(&entry.path(), &at)?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), at)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "test/demos/test.rs"]
mod tests;
