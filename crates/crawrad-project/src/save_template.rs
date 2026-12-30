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

/// The SQLite files the forms of `folder` open and that are inside it, as the forms name
/// them, with `/` between the folders.
pub(crate) fn database_files(folder: &Path) -> Vec<String> {
    let files = collect_project_files(folder).unwrap_or_default();
    let mut found: Vec<String> = load_forms(&files)
        .iter()
        .flat_map(sqlite_files)
        .map(|name| name.replace('\\', "/"))
        .filter(|name| {
            let inside = |part| matches!(part, std::path::Component::Normal(_));
            Path::new(name).components().all(inside) && folder.join(name).is_file()
        })
        .collect();
    found.sort();
    found.dedup();
    found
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

/// A single timestamped status line shown in the Save template dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveLine {
    /// Local wall-clock time formatted as `HH:MM:SS`.
    pub at: String,
    /// Short uppercase verb such as `CHECK` or `SAVE`.
    pub verb: &'static str,
    /// Human-readable message body.
    pub text: String,
    /// Whether this line reports a check refusal or error.
    pub error: bool,
}

/// One candidate row in [`SaveDialog`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveRow {
    /// Scanned or user-added value candidate.
    pub candidate: ValueCandidate,
    /// Whether this value is turned into a template placeholder.
    pub ticked: bool,
    /// Editable placeholder name (ignored for `always` rows).
    pub placeholder: String,
    /// Editable question prompt (ignored for `always` rows).
    pub prompt: String,
}

/// Pure state model for the "Save project as template" dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveDialog {
    /// Template display name.
    pub name: String,
    /// Template category (existing or new).
    pub category: String,
    /// Short template description.
    pub description: String,
    /// Candidate value rows, project-name row first when found.
    pub rows: Vec<SaveRow>,
    /// Text currently typed in the "Another value" input.
    pub extra: String,
    /// Status and check log lines shown in the MESSAGES strip.
    pub messages: Vec<SaveLine>,
    /// True after a template has been saved successfully.
    pub saved: bool,
    /// Root directory of the project being saved.
    pub project_dir: PathBuf,
    /// Target template store directory.
    pub store: PathBuf,
}

impl SaveDialog {
    /// Builds a [`SaveDialog`] by scanning `project_dir` for placeholder candidates.
    pub fn open(project_dir: &Path, store: &Path) -> Self {
        let found = candidates(project_dir);
        let default_name = found
            .iter()
            .find(|c| c.always)
            .map(|c| c.value.clone())
            .or_else(|| {
                project_dir
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
            })
            .unwrap_or_default();
        let rows = found
            .into_iter()
            .map(|candidate| {
                let ticked = candidate.always;
                let placeholder = candidate.placeholder.clone();
                let prompt = candidate.prompt.clone();
                SaveRow {
                    candidate,
                    ticked,
                    placeholder,
                    prompt,
                }
            })
            .collect();
        Self {
            name: default_name,
            category: String::new(),
            description: String::new(),
            rows,
            extra: String::new(),
            messages: Vec::new(),
            saved: false,
            project_dir: project_dir.to_path_buf(),
            store: store.to_path_buf(),
        }
    }

    /// Updates the template display name.
    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }

    /// Updates the template category.
    pub fn set_category(&mut self, category: String) {
        self.category = category;
    }

    /// Updates the template description.
    pub fn set_description(&mut self, description: String) {
        self.description = description;
    }

    /// Updates the extra-value input text.
    pub fn set_extra(&mut self, extra: String) {
        self.extra = extra;
    }

    /// Toggles row `index` if it is not locked (`always`).
    pub fn set_ticked(&mut self, index: usize, ticked: bool) {
        if let Some(row) = self.rows.get_mut(index)
            && !row.candidate.always
        {
            row.ticked = ticked;
        }
    }

    /// Updates the placeholder name of row `index` if it is not locked (`always`).
    pub fn set_placeholder(&mut self, index: usize, placeholder: String) {
        if let Some(row) = self.rows.get_mut(index)
            && !row.candidate.always
        {
            row.placeholder = placeholder;
        }
    }

    /// Updates the question prompt of row `index` if it is not locked (`always`).
    pub fn set_prompt(&mut self, index: usize, prompt: String) {
        if let Some(row) = self.rows.get_mut(index)
            && !row.candidate.always
        {
            row.prompt = prompt;
        }
    }

    /// Appends `self.extra` as a ticked custom row, or logs a `CHECK` error when empty or duplicate.
    pub fn add_value(&mut self) -> bool {
        let trimmed = self.extra.trim().to_string();
        if trimmed.is_empty() {
            self.push_line("CHECK", "Enter a value to turn into a question.", true);
            return false;
        }
        if self.rows.iter().any(|r| r.candidate.value == trimmed) {
            self.push_line("CHECK", format!("\"{trimmed}\" is already listed."), true);
            return false;
        }
        let mut n = 1usize;
        while self
            .rows
            .iter()
            .any(|r| r.placeholder == format!("value_{n}"))
        {
            n += 1;
        }
        let placeholder = format!("value_{n}");
        let prompt = format!("{trimmed}?");
        self.rows.push(SaveRow {
            candidate: ValueCandidate {
                value: trimmed,
                found_in: "custom".to_string(),
                placeholder: placeholder.clone(),
                prompt: prompt.clone(),
                always: false,
            },
            ticked: true,
            placeholder,
            prompt,
        });
        self.extra.clear();
        true
    }

    /// Formats the destination folder preview `<store>/<id>/`.
    /// The dialog as plain values for the widget, which knows no
    /// `crawrad-project` type: see [`SaveDialogTuple`].
    pub fn parts(&self) -> SaveDialogTuple {
        let rows = self.rows.iter().map(|r| {
            let c = &r.candidate;
            let (ph, q) = (r.placeholder.clone(), r.prompt.clone());
            (
                c.value.clone(),
                c.found_in.clone(),
                ph,
                q,
                r.ticked,
                c.always,
            )
        });
        let lines = self.messages.iter();
        let messages = lines.map(|l| (l.at.clone(), l.verb.to_string(), l.text.clone(), l.error));
        let (name, category) = (self.name.clone(), self.category.clone());
        let (description, extra) = (self.description.clone(), self.extra.clone());
        let destination = self.destination_display();
        let (rows, messages) = (rows.collect(), messages.collect());
        (
            name,
            category,
            description,
            extra,
            destination,
            rows,
            messages,
            self.saved,
        )
    }

    pub fn destination_display(&self) -> String {
        let id = slug(self.name.trim());
        let id_part = if id.is_empty() { "<name>" } else { &id };
        format!("{}/{id_part}/", self.store.display())
    }

    /// Builds a [`SaveRequest`] containing the project-name row and all ticked rows.
    pub fn request(&self) -> SaveRequest {
        let values = self
            .rows
            .iter()
            .filter(|r| r.candidate.always || r.ticked)
            .map(|r| {
                (
                    r.candidate.value.clone(),
                    r.placeholder.clone(),
                    r.prompt.clone(),
                )
            })
            .collect();
        SaveRequest {
            name: self.name.clone(),
            category: self.category.clone(),
            description: self.description.clone(),
            values,
        }
    }

    /// Saves the project as a template and logs either `SAVE` or `CHECK` in `messages`.
    pub fn save(&mut self) -> Result<SaveReport, String> {
        let req = self.request();
        match save_as_template(&self.project_dir, &self.store, &req) {
            Ok(report) => {
                self.saved = true;
                self.push_line(
                    "SAVE",
                    format!(
                        "{} · {} · {}",
                        count(report.files, "file"),
                        count(report.questions, "question"),
                        report.id
                    ),
                    false,
                );
                Ok(report)
            }
            Err(err) => {
                self.push_line("CHECK", err.clone(), true);
                Err(err)
            }
        }
    }

    fn push_line(&mut self, verb: &'static str, text: impl Into<String>, error: bool) {
        self.messages.push(SaveLine {
            at: crawrad_os::clock::local_hh_mm_ss(),
            verb,
            text: text.into(),
            error,
        });
    }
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

/// [`SaveDialog::parts`]: name, category, description, extra value,
/// destination, rows `(value, found_in, placeholder, prompt, ticked, always)`,
/// messages `(at, verb, text, error)`, saved.
pub type SaveDialogTuple = (
    String,
    String,
    String,
    String,
    String,
    Vec<(String, String, String, String, bool, bool)>,
    Vec<(String, String, String, bool)>,
    bool,
);

/// `1 file`, `2 files`.
fn count(n: usize, noun: &str) -> String {
    if n == 1 {
        format!("1 {noun}")
    } else {
        format!("{n} {noun}s")
    }
}
