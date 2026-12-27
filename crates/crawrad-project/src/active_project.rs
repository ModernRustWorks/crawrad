//! Pure logic for the active workspace project, title formatting, and selector rows.

use std::path::{Path, PathBuf};

use crawrad_note::note;

use crate::workspace::{MANIFEST, package_name_from_manifest, workspace_list};

#[note("active-project-is-workspace")]
pub fn is_workspace(root: &Path) -> bool {
    let Ok(manifest) = std::fs::read_to_string(root.join(MANIFEST)) else {
        return false;
    };
    manifest.contains("[workspace]") && !workspace_list(&manifest, "members").is_empty()
}

#[note("active-project-active-member-folder")]
pub fn active_member_folder(root: &Path) -> Option<PathBuf> {
    if !root.exists() {
        return None;
    }
    if is_workspace(root) {
        let manifest = std::fs::read_to_string(root.join(MANIFEST)).unwrap_or_default();
        let defaults = workspace_list(&manifest, "default-members");
        if let Some(first_def) = defaults.into_iter().next() {
            let folder = root.join(&first_def);
            if folder.join(MANIFEST).is_file() {
                return Some(folder);
            }
        }
        // With none said, one that runs: the first may be a library
        let members = crate::workspace::members(root);
        let runs = |folder: &&PathBuf| folder.join("src/main.rs").is_file();
        members.iter().find(runs).or(members.first()).cloned()
    } else if root.join(MANIFEST).is_file() {
        Some(root.to_path_buf())
    } else {
        None
    }
}

#[note("active-project-project-name")]
pub fn project_name(folder: &Path) -> String {
    let manifest_path = folder.join(MANIFEST);
    if let Ok(manifest) = std::fs::read_to_string(&manifest_path)
        && let Some(name) = package_name_from_manifest(&manifest)
    {
        return name;
    }
    folder
        .file_name()
        .and_then(|f| f.to_str())
        .unwrap_or("app")
        .to_string()
}

#[note("active-project-active-project-name")]
pub fn active_project_name(root: &Path) -> Option<String> {
    active_member_folder(root).map(|f| project_name(&f))
}

#[note("active-project-window-title")]
pub fn window_title(project: Option<&str>, form_file: Option<&str>) -> String {
    match (project, form_file) {
        (Some(p), Some(f)) => format!("CrawRAD — {p} · {f}"),
        (Some(p), None) => format!("CrawRAD — {p} · no form"),
        (None, Some(f)) => format!("CrawRAD — {f}"),
        (None, None) => "CrawRAD — no form".to_string(),
    }
}

#[note("active-project-status-project-text")]
pub fn status_project_text(project: Option<&str>) -> String {
    match project {
        Some(p) => format!("Project: {p}"),
        None => String::new(),
    }
}

/// The name of the project in `member`, the one Run works on.
fn name_of(member: Option<&Path>) -> Option<String> {
    let project = member.filter(|folder| folder.join(MANIFEST).is_file());
    project.map(project_name)
}

/// The window's title for the project in `member` and the file in front:
/// its name and the file's own name.
pub fn window_title_of(
    member: Option<&std::path::Path>,
    active_file: Option<&std::path::Path>,
) -> String {
    let file = active_file
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str());
    window_title(name_of(member).as_deref(), file)
}

/// The widest a letter of the top bar's title is taken to be, in design units.
const TITLE_LETTER: f64 = 7.0;

/// What of `title` fits in `room` design units: all of it, or without the
/// IDE's own name, or cut with `…`. Nothing where not even a word would fit,
/// and all of it while the bar was not drawn (`room` 0).
pub fn title_in(title: &str, room: f64) -> String {
    let fits = (room / TITLE_LETTER) as usize;
    let own = title.split_once(" — ").map_or(title, |(_, own)| own);
    if room <= 0.0 || title.chars().count() <= fits {
        title.to_string()
    } else if own.chars().count() <= fits || fits >= 8 {
        crate::workspace::shorten_end(own, fits)
    } else {
        String::new()
    }
}

/// The status bar's project cell: the name of the project in `member`, or nothing
/// without one.
pub fn status_project_text_of(member: Option<&std::path::Path>) -> String {
    status_project_text(name_of(member).as_deref())
}

#[cfg(test)]
#[path = "test/active_project/test.rs"]
mod tests;
