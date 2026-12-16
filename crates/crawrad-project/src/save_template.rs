//! Engine for saving an existing CrawRAD project as a reusable `cargo-generate` template.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crawrad_ir::{Document, Value};

use crate::cargo_template::SOURCE_FILE;
use crate::installed_templates;
use crate::workspace::MANIFEST;

const CONFIG_FILE: &str = "cargo-generate.toml";
const SKIP_DIRS: [&str; 3] = ["target", ".git", ".project"];

/// A value found in a project that can be turned into a template placeholder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueCandidate {
    pub value: String,
    pub found_in: String,
    pub placeholder: String,
    pub prompt: String,
    pub always: bool,
}

/// Request to save a project directory as an installed template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveRequest {
    pub name: String,
    pub category: String,
    pub description: String,
    /// `(original_value, placeholder_name, prompt)`.
    pub values: Vec<(String, String, String)>,
}

/// Summary of a template saved into the user's template store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveReport {
    pub id: String,
    pub folder: PathBuf,
    pub files: usize,
    pub questions: usize,
}

/// Scans `project_dir` for values worth turning into template placeholders.
///
/// Order:
/// 1. `[package] name` (or first workspace member's package name),
/// 2. distinct root `Form` `title`/`caption` values from `*.crawform`,
/// 3. first `[package] authors` entry (without `<email>`),
/// 4. distinct SQLite filenames from `Connection` node `url` props (`sqlite://...`).
pub fn candidates(project_dir: &Path) -> Vec<ValueCandidate> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    let files = collect_project_files(project_dir).unwrap_or_default();
    let pkg = read_package_meta(project_dir);

    if let Some((name, _)) = &pkg
        && !name.trim().is_empty()
    {
        let count = count_text_files_containing(&files, name);
        seen.insert(name.clone());
        out.push(ValueCandidate {
            value: name.clone(),
            found_in: format!("{count} files"),
            placeholder: "project-name".to_string(),
            prompt: "the project name (always)".to_string(),
            always: true,
        });
    }

    let forms = load_forms(&files);
    let mut title_idx = 0usize;
    for doc in &forms {
        if let Some(title) = form_title(doc)
            && seen.insert(title.clone())
        {
            title_idx += 1;
            let placeholder = numbered_placeholder("window_title", title_idx);
            out.push(ValueCandidate {
                value: title,
                found_in: "form title".to_string(),
                placeholder,
                prompt: "Window title?".to_string(),
                always: false,
            });
        }
    }

    if let Some((_, Some(author))) = pkg
        && !author.trim().is_empty()
        && seen.insert(author.clone())
    {
        out.push(ValueCandidate {
            value: author,
            found_in: "Cargo.toml authors".to_string(),
            placeholder: "authors".to_string(),
            prompt: "Author?".to_string(),
            always: false,
        });
    }

    let mut db_idx = 0usize;
    for doc in &forms {
        for db in sqlite_files(doc) {
            if seen.insert(db.clone()) {
                db_idx += 1;
                let placeholder = numbered_placeholder("database_file", db_idx);
                out.push(ValueCandidate {
                    value: db,
                    found_in: "form connection".to_string(),
                    placeholder,
                    prompt: "SQLite file?".to_string(),
                    always: false,
                });
            }
        }
    }

    out
}

/// Converts a template display name into a lowercase `-`-separated store id.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

/// Saves `project_dir` as a `cargo-generate` template under `store/<id>/` without
/// modifying `project_dir`.
///
/// Any pre-existing `{{` or `{%` sequences in UTF-8 source files are wrapped in
/// `{% raw %}...{% endraw %}` so they survive template generation intact.
pub fn save_as_template(
    project_dir: &Path,
    store: &Path,
    req: &SaveRequest,
) -> Result<SaveReport, String> {
    let trimmed_name = req.name.trim();
    if trimmed_name.is_empty() {
        return Err("Name is required.".to_string());
    }
    let id = slug(trimmed_name);
    if id.is_empty() {
        return Err("Name is required.".to_string());
    }
    if installed_templates::list(store).iter().any(|t| t.id == id) {
        return Err(format!(
            "A template named \"{trimmed_name}\" is already installed."
        ));
    }

    let dest = store.join(&id);
    if dest.exists() {
        return Err(format!(
            "A template named \"{trimmed_name}\" is already installed."
        ));
    }

    let mut replacements: Vec<(&str, &str)> = req
        .values
        .iter()
        .filter(|(val, ph, _)| !val.is_empty() && !ph.is_empty())
        .map(|(val, ph, _)| (val.as_str(), ph.as_str()))
        .collect();
    replacements.sort_by_key(|r| std::cmp::Reverse(r.0.len()));

    let files = collect_project_files(project_dir)?;
    std::fs::create_dir_all(&dest)
        .map_err(|e| format!("Failed to create template folder '{}': {e}", dest.display()))?;

    let write_res = (|| -> Result<SaveReport, String> {
        let mut copied = 0usize;
        for (abs_path, rel_path) in files {
            let rendered_rel = templatize_rel_path(&rel_path, &replacements);
            let target = dest.join(rendered_rel);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    format!("Failed to create directory '{}': {e}", parent.display())
                })?;
            }
            let bytes = std::fs::read(&abs_path)
                .map_err(|e| format!("Failed to read '{}': {e}", abs_path.display()))?;
            match std::str::from_utf8(&bytes) {
                Ok(text) => {
                    let anchored;
                    let text = match abs_path.parent() {
                        Some(dir) if abs_path.file_name().is_some_and(|n| n == MANIFEST) => {
                            anchored = anchor_outside_paths(text, dir, project_dir);
                            anchored.as_str()
                        }
                        _ => text,
                    };
                    let out = templatize_text(text, &replacements, true);
                    std::fs::write(&target, out.as_bytes())
                        .map_err(|e| format!("Failed to write '{}': {e}", target.display()))?;
                }
                Err(_) => {
                    std::fs::write(&target, &bytes)
                        .map_err(|e| format!("Failed to write '{}': {e}", target.display()))?;
                }
            }
            copied += 1;
        }

        let (manifest_toml, questions) = build_cargo_generate_toml(req);
        std::fs::write(dest.join(CONFIG_FILE), manifest_toml)
            .map_err(|e| format!("Failed to write '{CONFIG_FILE}': {e}"))?;

        Ok(SaveReport {
            id: id.clone(),
            folder: dest.clone(),
            files: copied,
            questions,
        })
    })();

    if write_res.is_err() {
        let _ = std::fs::remove_dir_all(&dest);
    }
    write_res
}

fn numbered_placeholder(base: &str, idx: usize) -> String {
    if idx <= 1 {
        base.to_string()
    } else {
        format!("{base}_{idx}")
    }
}

fn read_package_meta(project_dir: &Path) -> Option<(String, Option<String>)> {
    let root_manifest = project_dir.join(MANIFEST);
    let raw = std::fs::read_to_string(&root_manifest).ok()?;
    let doc = raw.parse::<toml_edit::DocumentMut>().ok()?;

    if let Some(pkg) = parse_pkg_table(&doc) {
        return Some(pkg);
    }

    if let Some(first_member) = crate::workspace::members(project_dir).into_iter().next() {
        let member_raw = std::fs::read_to_string(first_member.join(MANIFEST)).ok()?;
        let member_doc = member_raw.parse::<toml_edit::DocumentMut>().ok()?;
        return parse_pkg_table(&member_doc);
    }

    None
}

fn parse_pkg_table(doc: &toml_edit::DocumentMut) -> Option<(String, Option<String>)> {
    let pkg = doc.get("package")?.as_table_like()?;
    let name = pkg.get("name")?.as_str()?.trim().to_string();
    if name.is_empty() {
        return None;
    }
    let author = pkg
        .get("authors")
        .and_then(|a| a.as_array())
        .and_then(|arr| arr.iter().next())
        .and_then(|v| v.as_str())
        .map(strip_email)
        .filter(|s| !s.is_empty());
    Some((name, author))
}

fn strip_email(author: &str) -> String {
    author.split('<').next().unwrap_or("").trim().to_string()
}

fn collect_project_files(project_dir: &Path) -> Result<Vec<(PathBuf, PathBuf)>, String> {
    let mut out = Vec::new();
    walk_dir(project_dir, project_dir, &mut out)?;
    out.sort_by(|a, b| a.1.cmp(&b.1));
    Ok(out)
}

fn walk_dir(root: &Path, dir: &Path, out: &mut Vec<(PathBuf, PathBuf)>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|e| format!("Failed to read directory '{}': {e}", dir.display()))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("Failed to read directory entry: {e}"))?;
        let file_type = entry
            .file_type()
            .map_err(|e| format!("Failed to inspect '{}': {e}", entry.path().display()))?;
        if file_type.is_symlink() {
            continue;
        }
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();

        if file_type.is_dir() {
            if SKIP_DIRS.contains(&name_str.as_ref()) {
                continue;
            }
            walk_dir(root, &path, out)?;
        } else if file_type.is_file() {
            if name_str == SOURCE_FILE {
                continue;
            }
            let rel = path
                .strip_prefix(root)
                .map_err(|e| format!("Failed to compute relative path: {e}"))?
                .to_path_buf();
            out.push((path, rel));
        }
    }
    Ok(())
}

fn count_text_files_containing(files: &[(PathBuf, PathBuf)], needle: &str) -> usize {
    files
        .iter()
        .filter(|(abs, _)| {
            std::fs::read(abs)
                .ok()
                .and_then(|b| String::from_utf8(b).ok())
                .is_some_and(|text| text.contains(needle))
        })
        .count()
}

fn load_forms(files: &[(PathBuf, PathBuf)]) -> Vec<Document> {
    files
        .iter()
        .filter(|(abs, _)| crate::form_file::is_form(abs))
        .filter_map(|(abs, _)| Document::load(abs).ok())
        .collect()
}

fn form_title(doc: &Document) -> Option<String> {
    let root = doc.node(&doc.root)?;
    // The designer writes a form's caption as `text`; `title`/`caption` are
    // accepted for hand-written forms.
    for key in ["text", "title", "caption"] {
        if let Some(Value::Str(s)) = root.props.get(key) {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

fn sqlite_files(doc: &Document) -> Vec<String> {
    let mut out = Vec::new();
    // Non-visual components are nodes too, though not under the root's
    // children: read every node. The url is `sqlite:x.db` or `sqlite://x.db`.
    for node in doc.nodes.values() {
        if node.class.eq_ignore_ascii_case("Connection")
            && let Some(Value::Str(url)) = node.props.get("url")
            && let Some(rest) = url
                .strip_prefix("sqlite://")
                .or_else(|| url.strip_prefix("sqlite:"))
        {
            let trimmed = rest.trim();
            if !trimmed.is_empty() && trimmed != ":memory:" {
                out.push(trimmed.to_string());
            }
        }
    }
    out
}

fn templatize_rel_path(rel: &Path, replacements: &[(&str, &str)]) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in rel.components() {
        if let std::path::Component::Normal(seg) = comp {
            let s = seg.to_string_lossy();
            out.push(templatize_text(&s, replacements, false));
        }
    }
    out
}

fn templatize_text(text: &str, replacements: &[(&str, &str)], escape_liquid: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pos = 0usize;
    while pos < text.len() {
        let rest = &text[pos..];
        if let Some((val, ph)) = replacements.iter().find(|(val, _)| rest.starts_with(val)) {
            out.push_str("{{");
            out.push_str(ph);
            out.push_str("}}");
            pos += val.len();
            continue;
        }
        if escape_liquid && (rest.starts_with("{{") || rest.starts_with("{%")) {
            out.push_str("{% raw %}");
            out.push_str(&rest[..2]);
            out.push_str("{% endraw %}");
            pos += 2;
            continue;
        }
        if let Some(ch) = rest.chars().next() {
            out.push(ch);
            pos += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn build_cargo_generate_toml(req: &SaveRequest) -> (String, usize) {
    let mut doc = toml_edit::DocumentMut::new();

    let mut tpl_tbl = toml_edit::Table::new();
    tpl_tbl["ignore"] = toml_edit::value(toml_edit::Array::new());
    doc["template"] = toml_edit::Item::Table(tpl_tbl);

    let mut crawrad_tbl = toml_edit::Table::new();
    crawrad_tbl["name"] = toml_edit::value(req.name.trim());
    crawrad_tbl["category"] = toml_edit::value(req.category.as_str());
    crawrad_tbl["description"] = toml_edit::value(req.description.as_str());
    doc["crawrad"] = toml_edit::Item::Table(crawrad_tbl);

    let mut placeholders_tbl = toml_edit::Table::new();
    let mut questions = 0usize;
    for (orig, ph, prompt) in &req.values {
        if ph == "project-name" || ph.is_empty() {
            continue;
        }
        let mut p = toml_edit::Table::new();
        p["type"] = toml_edit::value("string");
        p["prompt"] = toml_edit::value(prompt.as_str());
        p["default"] = toml_edit::value(orig.as_str());
        placeholders_tbl[ph.as_str()] = toml_edit::Item::Table(p);
        questions += 1;
    }
    if !placeholders_tbl.is_empty() {
        doc["placeholders"] = toml_edit::Item::Table(placeholders_tbl);
    }

    (doc.to_string(), questions)
}

#[cfg(test)]
#[path = "test/save_template/test.rs"]
mod tests;

/// Makes absolute every relative dependency `path` of a `Cargo.toml` that
/// points outside `project_dir`: the template is created in another folder,
/// where the relative path would no longer lead to the crate. Paths inside the
/// project stay relative, as they travel with it.
pub(crate) fn anchor_outside_paths(text: &str, manifest_dir: &Path, project_dir: &Path) -> String {
    let Ok(mut doc) = text.parse::<toml_edit::DocumentMut>() else {
        return text.to_string();
    };
    let project = lexical_normalize(project_dir);
    let mut changed = false;
    anchor_item(
        doc.as_item_mut(),
        false,
        manifest_dir,
        &project,
        &mut changed,
    );
    if changed {
        doc.to_string()
    } else {
        text.to_string()
    }
}

fn anchor_item(
    item: &mut toml_edit::Item,
    in_deps: bool,
    manifest_dir: &Path,
    project: &Path,
    changed: &mut bool,
) {
    if let Some(table) = item.as_table_like_mut() {
        if in_deps
            && let Some(path_item) = table.get_mut("path")
            && let Some(raw) = path_item.as_str()
        {
            let given = Path::new(raw);
            if given.is_relative() {
                let resolved = lexical_normalize(&manifest_dir.join(given));
                if !resolved.starts_with(project) {
                    let shown = resolved.to_string_lossy().replace('\\', "/");
                    if let Some(value) = path_item.as_value_mut() {
                        let decor = value.decor().clone();
                        *value = toml_edit::Value::from(shown);
                        *value.decor_mut() = decor;
                        *changed = true;
                    }
                }
            }
        }
        for (key, child) in table.iter_mut() {
            let deps = in_deps || key.contains("dependencies") || key.get() == "patch";
            anchor_item(child, deps, manifest_dir, project, changed);
        }
    } else if let Some(array) = item.as_array_of_tables_mut() {
        for table in array.iter_mut() {
            for (key, child) in table.iter_mut() {
                let deps = in_deps || key.contains("dependencies");
                anchor_item(child, deps, manifest_dir, project, changed);
            }
        }
    }
}

/// `a/b/../c` → `a/c`, without touching the disk.
fn lexical_normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}
