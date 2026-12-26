//! Project resolution, in-memory regeneration, and staleness checking.
//!
//! Single implementation shared by the freshness check ([`check_project`]) and
//! the `regenerate_project` example ([`regenerate_project`]) so the tool that
//! writes generator-owned files and the check that verifies them cannot drift
//! apart.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crawrad_ir::Document;
use crawrad_registry::Registry;

use crate::stamp::Stamp;
use crate::{AlvoGerador, Arquivo, Dono, Erro};

/// Freshness state of one generator-owned file on disk compared against what
/// the current generator emits in memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStatus {
    /// Bytes on disk match the freshly regenerated content exactly.
    Current,
    /// Bytes on disk differ from the freshly regenerated content (either the
    /// generator changed, the file was hand-edited, the `.crawform` moved on,
    /// or the file is missing on disk).
    Stale,
    /// File exists on disk, differs from expected output, and carries no valid
    /// generator stamp header.
    Unstamped,
}

/// Per-file result returned by [`check_project`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileCheck {
    /// Path relative to the project root (e.g. `src/form_main.designer.rs`).
    pub path: PathBuf,
    /// Freshness classification from byte-comparing disk against in-memory regeneration.
    pub status: FileStatus,
    /// Stamp parsed from the file on disk, when a valid header was present.
    pub disk_stamp: Option<Stamp>,
    /// Stamp emitted by the current generator for the current `.crawform`.
    pub expected_stamp: Option<Stamp>,
}

/// Aggregate result for every generator-owned file in a project directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectCheck {
    pub root: PathBuf,
    pub target: AlvoGerador,
    pub files: Vec<FileCheck>,
}

impl ProjectCheck {
    /// Returns `true` when every generator-owned file matches byte-for-byte.
    pub fn is_current(&self) -> bool {
        self.files.iter().all(|f| f.status == FileStatus::Current)
    }

    /// Iterates over every file that is either [`FileStatus::Stale`] or
    /// [`FileStatus::Unstamped`].
    pub fn non_current(&self) -> impl Iterator<Item = &FileCheck> {
        self.files
            .iter()
            .filter(|f| f.status != FileStatus::Current)
    }
}

/// Parses a short target name (`"makepad"`, `"egui"`, `"slint"`).
pub fn target_from_str(name: &str) -> Option<AlvoGerador> {
    match name {
        "makepad" => Some(AlvoGerador::Makepad),
        "egui" => Some(AlvoGerador::Egui),
        "slint" => Some(AlvoGerador::Slint),
        _ => None,
    }
}

/// Infers the generator target from a crate's `Cargo.toml` text.
///
/// Checks CrawRAD runtime crates first (`crawrad-runtime-*`), falling back to
/// toolkit crates (`eframe`/`egui`, `makepad-widgets`, `slint`). Returns `None`
/// if zero or multiple targets are declared.
pub fn detect_target_from_manifest(manifest: &str) -> Option<AlvoGerador> {
    let named = |krate: &str| {
        manifest.lines().any(|line| {
            let trimmed = line.trim_start();
            if trimmed.starts_with('#') {
                return false;
            }
            let name = trimmed.split(['=', '.', ' ']).next();
            name.map(|n| n.trim_matches('"')) == Some(krate)
        })
    };
    let only = |hits: &[(bool, AlvoGerador)]| -> Option<AlvoGerador> {
        let mut found = None;
        for &(hit, target) in hits {
            if hit {
                if found.is_some() {
                    return None;
                }
                found = Some(target);
            }
        }
        found
    };
    only(&[
        (named("crawrad-runtime-egui"), AlvoGerador::Egui),
        (named("crawrad-runtime-makepad"), AlvoGerador::Makepad),
        (named("crawrad-runtime-slint"), AlvoGerador::Slint),
    ])
    .or_else(|| {
        only(&[
            (named("eframe") || named("egui"), AlvoGerador::Egui),
            (named("makepad-widgets"), AlvoGerador::Makepad),
            (named("slint"), AlvoGerador::Slint),
        ])
    })
}

/// Detects the generator target from `<project_root>/Cargo.toml`.
pub fn detect_target(project_root: &Path) -> Result<AlvoGerador, Erro> {
    let manifest_path = project_root.join("Cargo.toml");
    let manifest = std::fs::read_to_string(&manifest_path).map_err(|e| Erro::Io {
        caminho: manifest_path.display().to_string(),
        fonte: e,
    })?;
    detect_target_from_manifest(&manifest).ok_or_else(|| {
        Erro::Message(format!(
            "cannot determine generator target from {}",
            manifest_path.display()
        ))
    })
}

/// Reads `[package] name` from `<project_root>/Cargo.toml`, falling back to the
/// directory name and finally `"app"`.
pub fn package_name(project_root: &Path) -> String {
    if let Ok(manifest) = std::fs::read_to_string(project_root.join("Cargo.toml")) {
        let mut in_package = false;
        for line in manifest.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('[') {
                in_package = trimmed == "[package]";
                continue;
            }
            if in_package
                && let Some(rest) = trimmed.strip_prefix("name")
                && let Some(rest) = rest.trim_start().strip_prefix('=')
            {
                let value = rest.trim().trim_matches('"');
                if !value.is_empty() {
                    return value.to_string();
                }
            }
        }
    }
    project_root
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("app")
        .to_string()
}

/// Lists every `*.crawform` file under `<project_root>/src/`, sorted by path.
pub fn find_forms(project_root: &Path) -> Result<Vec<PathBuf>, Erro> {
    let src = project_root.join("src");
    let entries = std::fs::read_dir(&src).map_err(|e| Erro::Io {
        caminho: src.display().to_string(),
        fonte: e,
    })?;
    let mut forms: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("crawform"))
        .collect();
    forms.sort();
    if forms.is_empty() {
        return Err(Erro::Message(format!(
            "no .crawform under {}",
            src.display()
        )));
    }
    Ok(forms)
}

/// Resolves a project directory and regenerates every `Dono::Gerador` file IN
/// MEMORY without touching disk.
pub fn generate_owned_files(
    project_root: &Path,
    target: Option<AlvoGerador>,
    reg: &Registry,
) -> Result<(AlvoGerador, Vec<Arquivo>), Erro> {
    let target = match target {
        Some(t) => t,
        None => detect_target(project_root)?,
    };
    // Its languages are read by the IDE, not here: written from here, the
    // project would come out without any
    let locales = std::fs::read_dir(project_root.join("locales"));
    let is_language = |e: std::fs::DirEntry| {
        e.path()
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("toml"))
    };
    if locales.is_ok_and(|mut d| d.any(|e| e.is_ok_and(is_language))) {
        return Err(Erro::Message(format!(
            "{} has languages: generate it from the IDE (`project.generate`)",
            project_root.display()
        )));
    }
    let crate_name = package_name(project_root);
    let form_paths = find_forms(project_root)?;

    let mut docs_by_name: BTreeMap<String, Document> = BTreeMap::new();
    let mut ordered_names: Vec<String> = Vec::with_capacity(form_paths.len());
    for path in &form_paths {
        let doc = Document::load(path)
            .map_err(|e| Erro::Message(format!("cannot read {}: {e:?}", path.display())))?;
        let root_name = doc.node(&doc.root).ok_or(Erro::SemRaiz)?.name().to_string();
        ordered_names.push(root_name.clone());
        docs_by_name.insert(root_name, doc);
    }

    let project_forms = crate::ProjectForms::resolve_in(project_root, &ordered_names[0]);
    let entry_form = project_forms.main.clone();
    let main_doc = docs_by_name.get(&entry_form);

    let generator = target.create_generator();
    let has_icon = target == AlvoGerador::Egui && project_root.join("icon.png").is_file();
    let mut owned: Vec<Arquivo> = Vec::new();

    for name in &ordered_names {
        let doc = &docs_by_name[name];
        let is_base = docs_by_name
            .values()
            .any(|other| other.inherits() == Some(name.as_str()));
        let bases = collect_bases(doc, &docs_by_name);

        let files = generator.generate_for_project(
            doc,
            &crate::ProjectGeneration {
                crate_name: &crate_name,
                registry: reg,
                bases: &bases,
                is_base,
                project_forms: &project_forms,
                main_doc,
            },
        )?;
        for mut file in files {
            if file.dono != Dono::Gerador {
                continue;
            }
            if file.caminho == Path::new("src/main.rs") {
                if name != &entry_form {
                    continue;
                }
                if has_icon {
                    file.conteudo = crate::targets::egui::with_window_icon(&file.conteudo);
                }
            } else if file.caminho == Path::new("src/lib.rs") && name != &entry_form {
                continue;
            }
            owned.push(file);
        }
    }

    owned.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    Ok((target, owned))
}

fn collect_bases(doc: &Document, docs_by_name: &BTreeMap<String, Document>) -> Vec<Document> {
    let mut bases: Vec<Document> = Vec::new();
    let mut next = doc.inherits().map(str::to_string);
    while let Some(name) = next {
        let seen = name == doc.root || bases.iter().any(|b| b.root == name);
        if seen {
            break;
        }
        let Some(base) = docs_by_name.get(&name) else {
            break;
        };
        next = base.inherits().map(str::to_string);
        bases.push(base.clone());
    }
    bases
}

/// Regenerates every generator-owned file of `project_root` IN MEMORY and
/// byte-compares it with the file on disk.
///
/// The target is inferred from `<project_root>/Cargo.toml`.
pub fn check_project(project_root: &Path, reg: &Registry) -> Result<ProjectCheck, Erro> {
    check_project_for(project_root, None, reg)
}

/// Same as [`check_project`], allowing an explicit target override.
pub fn check_project_for(
    project_root: &Path,
    target: Option<AlvoGerador>,
    reg: &Registry,
) -> Result<ProjectCheck, Erro> {
    let (resolved_target, owned) = generate_owned_files(project_root, target, reg)?;
    let mut results = Vec::with_capacity(owned.len());

    for expected in owned {
        let expected_stamp = Stamp::parse_header(&expected.conteudo);
        let disk_path = project_root.join(&expected.caminho);
        let (status, disk_stamp) = match std::fs::read(&disk_path) {
            Ok(disk_bytes) => {
                let disk_stamp = std::str::from_utf8(&disk_bytes)
                    .ok()
                    .and_then(Stamp::parse_header);
                if disk_bytes == expected.conteudo.as_bytes() {
                    (FileStatus::Current, disk_stamp)
                } else if disk_stamp.is_none() {
                    (FileStatus::Unstamped, None)
                } else {
                    (FileStatus::Stale, disk_stamp)
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (FileStatus::Stale, None),
            Err(e) => {
                return Err(Erro::Io {
                    caminho: disk_path.display().to_string(),
                    fonte: e,
                });
            }
        };

        results.push(FileCheck {
            path: expected.caminho,
            status,
            disk_stamp,
            expected_stamp,
        });
    }

    Ok(ProjectCheck {
        root: project_root.to_path_buf(),
        target: resolved_target,
        files: results,
    })
}

/// Regenerates every generator-owned file of `project_root`, writing only files
/// whose bytes changed. User-owned files are never touched.
pub fn regenerate_project(
    project_root: &Path,
    target: Option<AlvoGerador>,
    reg: &Registry,
) -> Result<(AlvoGerador, Vec<PathBuf>), Erro> {
    let (resolved_target, owned) = generate_owned_files(project_root, target, reg)?;
    let mut written = Vec::new();

    for file in owned {
        let destination = project_root.join(&file.caminho);
        if let Ok(previous) = std::fs::read(&destination)
            && previous == file.conteudo.as_bytes()
        {
            continue;
        }
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent).map_err(|e| Erro::Io {
                caminho: parent.display().to_string(),
                fonte: e,
            })?;
        }
        std::fs::write(&destination, file.conteudo.as_bytes()).map_err(|e| Erro::Io {
            caminho: destination.display().to_string(),
            fonte: e,
        })?;
        written.push(file.caminho);
    }

    Ok((resolved_target, written))
}

/// Builds the registry the IDE resolves a project against: [`Registry::builtin`]
/// plus every component manifest found under the workspace `components/`
/// folder.
///
/// This lives in the library, not in a caller, because both the regeneration
/// example and the committed-example gate must resolve a project the SAME way.
/// When they resolved it differently, examples using an installed component
/// (`contacts`, `contacts-edit`, whose form carries a `Connection`) failed with
/// `UnknownClass` and looked like a broken gate rather than a missing registry.
pub fn registry_with_workspace_components(workspace_root: &Path) -> Registry {
    let mut reg = Registry::builtin();
    let Ok(entries) = std::fs::read_dir(workspace_root.join("components")) else {
        return reg;
    };
    let mut manifests: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path().join(crawrad_package::manifest::FILE_NAME))
        .filter(|p| p.is_file())
        .collect();
    manifests.sort();
    for path in manifests {
        if let Ok(text) = std::fs::read_to_string(&path)
            && let Ok(manifest) = serde_json::from_str::<crawrad_package::manifest::Manifest>(&text)
            && let Ok(components) = manifest.to_components()
        {
            for component in components {
                let _ = reg.register_external(component);
            }
        }
    }
    reg
}

#[cfg(test)]
#[path = "test/check/test.rs"]
mod tests;

#[cfg(test)]
#[path = "test/committed_examples/test.rs"]
mod committed_examples_tests;
