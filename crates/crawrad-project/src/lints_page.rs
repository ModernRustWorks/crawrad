//! **The Lints page of Project Options** (#167): the `[lints]` table of the
//! project's `Cargo.toml`, as the page shows and changes it.
//!
//! Nothing reaches the disk until OK -- [`LintsPage::save`] -- which is how
//! every other page of the dialog behaves, and a Cancel leaves the manifest
//! as it was. The counts beside each lint come from the last build's
//! findings, so a person sees which settings the code actually trips.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::diagnostics_model::{Diagnostic, by_lint};
use crate::lint_profiles::PROFILES;
use crate::lints::{Level, Lints};

/// One row: `(tool::name, level index, times the last build found it)`.
pub type Row = (String, usize, Option<usize>);

/// What the page draws: the note, the rows, and whether it may change.
pub type Parts = (String, Vec<Row>, bool);

/// The levels in the page's order: the buttons' index.
pub const LEVELS: [Level; 4] = [Level::Allow, Level::Warn, Level::Deny, Level::Forbid];

/// The page's state between opening the dialog and OK.
#[derive(Debug, Clone)]
pub struct LintsPage {
    manifest: PathBuf,
    lints: Result<Lints, String>,
    counts: BTreeMap<String, usize>,
    changed: bool,
    /// Why the last change was refused, shown over the list until the next.
    refused: Option<String>,
}

impl LintsPage {
    /// Reads `<project>/Cargo.toml`, and counts the last build's findings.
    pub fn open(project: &Path, last_build: Option<&[Diagnostic]>) -> LintsPage {
        let manifest = project.join("Cargo.toml");
        let lints = std::fs::read_to_string(&manifest)
            .map_err(|e| format!("Cargo.toml could not be read: {e}"))
            .and_then(|text| Lints::of_manifest(&text));
        let counts = last_build
            .map(by_lint)
            .unwrap_or_default()
            .into_iter()
            .map(|(tool, name, n)| (format!("{tool}::{name}"), n))
            .collect();
        LintsPage {
            manifest,
            lints,
            counts,
            changed: false,
            refused: None,
        }
    }

    /// Whether the page may change anything: a manifest that inherits its
    /// lints from the workspace is changed in the workspace's manifest.
    pub fn editable(&self) -> bool {
        self.lints
            .as_ref()
            .is_ok_and(|lints| !lints.inherits_the_workspace())
    }

    /// The line over the list: why the last change was refused, else what
    /// the page edits, or why it cannot.
    pub fn note(&self) -> String {
        if let Some(why) = &self.refused {
            return why.clone();
        }
        match &self.lints {
            Err(why) => why.clone(),
            Ok(lints) if lints.inherits_the_workspace() => {
                "This package takes its lints from the workspace ([lints] workspace = true): \
                 change them in the workspace's Cargo.toml."
                    .to_string()
            }
            Ok(_) => "Written to the [lints] table of Cargo.toml, so cargo and CI obey \
                      the same settings. Counts are from the last build."
                .to_string(),
        }
    }

    /// The rows: `(tool::name, level index, times found)`.
    pub fn rows(&self) -> Vec<Row> {
        let Ok(lints) = &self.lints else {
            return Vec::new();
        };
        lints
            .listed()
            .into_iter()
            .map(|lint| {
                let key = format!("{}::{}", lint.tool, lint.name);
                let level = LEVELS.iter().position(|l| *l == lint.level).unwrap_or(1);
                let found = self.counts.get(&key).copied();
                (key, level, found)
            })
            .collect()
    }

    /// Sets row `row` to the level at `level` in [`LEVELS`].
    ///
    /// # Errors
    ///
    /// As [`Lints::set`]: the manifest inherits the workspace's lints.
    pub fn level(&mut self, row: usize, level: usize) -> Result<(), String> {
        let (Some((key, ..)), Some(level)) = (self.rows().get(row).cloned(), LEVELS.get(level))
        else {
            return Ok(());
        };
        let (tool, name) = split(&key);
        self.lints_mut()?.set(tool, name, *level, None)?;
        self.changed = true;
        Ok(())
    }

    /// Takes row `row`'s lint out of the table.
    ///
    /// # Errors
    ///
    /// The manifest could not be read, so there is no table to change.
    pub fn remove(&mut self, row: usize) -> Result<(), String> {
        let Some((key, ..)) = self.rows().get(row).cloned() else {
            return Ok(());
        };
        let (tool, name) = split(&key);
        self.changed |= self.lints_mut()?.remove(tool, name);
        Ok(())
    }

    /// Takes the outcome of a change -- a refusal is kept for the note -- and
    /// answers what the page draws now.
    pub fn answer(&mut self, done: Result<(), String>) -> Parts {
        self.refused = done.err();
        self.parts()
    }

    /// Everything the page draws: the note, the rows, and whether it may be
    /// changed -- in the shape the view takes.
    pub fn parts(&self) -> Parts {
        (self.note(), self.rows(), self.editable())
    }

    /// Adds a lint typed as `tool::name`, or a bare name for rustc's own
    /// (`missing_docs` is `rust::missing_docs`), at `warn`.
    ///
    /// # Errors
    ///
    /// The name is not one a manifest takes, or the table cannot be changed.
    pub fn add(&mut self, typed: &str) -> Result<(), String> {
        let typed = typed.trim().replace('-', "_");
        let (tool, name) = match typed.split_once("::") {
            Some((tool, name)) => (tool.to_string(), name.to_string()),
            None => ("rust".to_string(), typed.clone()),
        };
        let word =
            |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !word(&tool) || !word(&name) {
            return Err(format!(
                "`{typed}` is not a lint name: write it as clippy::name, or a rustc lint's bare name"
            ));
        }
        self.lints_mut()?.set(&tool, &name, Level::Warn, None)?;
        self.changed = true;
        Ok(())
    }

    /// Applies the profile at `index` in [`PROFILES`], merging its lints into
    /// the table without removing existing ones.
    ///
    /// # Errors
    ///
    /// As [`Lints::set`]: the manifest inherits the workspace's lints.
    pub fn profile(&mut self, index: usize) -> Result<(), String> {
        let Some(profile) = PROFILES.get(index) else {
            return Ok(());
        };
        for &(tool, name, level, priority) in profile.lints {
            // Only a group carries its priority; a single lint's own priority,
            // if the person set one, is left as it was.
            let priority = (priority != 0).then_some(priority);
            self.lints_mut()?.set(tool, name, level, priority)?;
            self.changed = true;
        }
        Ok(())
    }

    /// Writes the manifest back when the page changed it. Answers whether it
    /// wrote.
    ///
    /// # Errors
    ///
    /// The file could not be written.
    pub fn save(&self) -> Result<bool, String> {
        let (true, Ok(lints)) = (self.changed, &self.lints) else {
            return Ok(false);
        };
        crawrad_os::safe_file::write(&self.manifest, lints.written())
            .map_err(|e| format!("Cargo.toml could not be written: {e}"))?;
        Ok(true)
    }

    fn lints_mut(&mut self) -> Result<&mut Lints, String> {
        self.lints.as_mut().map_err(|why| why.clone())
    }
}

fn split(key: &str) -> (&str, &str) {
    key.split_once("::").unwrap_or(("rust", key))
}

#[cfg(test)]
#[path = "test/lints_page/test.rs"]
mod tests;
