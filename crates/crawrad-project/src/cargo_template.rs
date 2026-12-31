//! Engine for reading `cargo-generate` compatible templates and generating projects from them.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

const CONFIG_FILE: &str = "cargo-generate.toml";

/// Where an installed template records its origin
/// (`crate::installed_templates`): the store's own file, never the project's.
pub(crate) const SOURCE_FILE: &str = "crawrad-template-source.toml";

/// Kind of input expected for a template placeholder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceholderKind {
    /// Free-form text value.
    Text,
    /// Boolean value (`"true"` or `"false"`).
    Bool,
    /// One value from a fixed list of allowed choices.
    Choice(Vec<String>),
}

/// A single placeholder question defined under `[placeholders.<name>]` in `cargo-generate.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placeholder {
    pub name: String,
    pub prompt: String,
    pub kind: PlaceholderKind,
    pub default: Option<String>,
    pub regex: Option<String>,
}

/// Optional CrawRAD-specific metadata defined under `[crawrad]` in `cargo-generate.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CrawradMeta {
    /// The display name; without it the store folder's id is shown.
    pub name: Option<String>,
    pub category: Option<String>,
    pub description: Option<String>,
    pub icon: Option<String>,
}

/// A loaded `cargo-generate` template directory.
#[derive(Debug, Clone)]
pub struct CargoTemplate {
    folder: PathBuf,
    placeholders: Vec<Placeholder>,
    meta: CrawradMeta,
    ignores: Vec<String>,
    includes: Vec<String>,
}

impl CargoTemplate {
    /// Opens a template folder, parsing `cargo-generate.toml` if present.
    ///
    /// A folder without `cargo-generate.toml` is accepted as a template with no placeholders.
    pub fn open(folder: &Path) -> Result<Self, String> {
        if !folder.exists() {
            return Err(format!(
                "Template folder '{}' does not exist.",
                folder.display()
            ));
        }
        if !folder.is_dir() {
            return Err(format!(
                "Template path '{}' is not a directory.",
                folder.display()
            ));
        }

        let config_path = folder.join(CONFIG_FILE);
        if !config_path.exists() {
            return Ok(Self {
                folder: folder.to_path_buf(),
                placeholders: Vec::new(),
                meta: CrawradMeta::default(),
                ignores: Vec::new(),
                includes: Vec::new(),
            });
        }

        let raw = std::fs::read_to_string(&config_path)
            .map_err(|e| format!("Failed to read '{}': {e}", config_path.display()))?;
        let doc = raw
            .parse::<toml_edit::DocumentMut>()
            .map_err(|e| format!("Invalid '{}': {e}", config_path.display()))?;

        let (ignores, includes) = parse_template_section(&doc);
        let meta = parse_crawrad_meta(&doc);
        let placeholders = parse_placeholders(&doc)?;

        Ok(Self {
            folder: folder.to_path_buf(),
            placeholders,
            meta,
            ignores,
            includes,
        })
    }

    /// Returns the template's placeholders in the order they appear in `cargo-generate.toml`.
    pub fn placeholders(&self) -> &[Placeholder] {
        &self.placeholders
    }

    /// Returns the optional `[crawrad]` metadata.
    pub fn meta(&self) -> &CrawradMeta {
        &self.meta
    }

    /// Validates `answers` against the template placeholders and fills missing defaults.
    pub fn check_answers(
        &self,
        answers: &BTreeMap<String, String>,
    ) -> Result<BTreeMap<String, String>, String> {
        let mut resolved = answers.clone();

        for placeholder in &self.placeholders {
            let value = match answers.get(&placeholder.name) {
                Some(v) => v.clone(),
                None => match &placeholder.default {
                    Some(default) => {
                        resolved.insert(placeholder.name.clone(), default.clone());
                        default.clone()
                    }
                    None => {
                        return Err(format!(
                            "Missing answer for placeholder '{}'.",
                            placeholder.name
                        ));
                    }
                },
            };

            match &placeholder.kind {
                PlaceholderKind::Bool => {
                    if value != "true" && value != "false" {
                        return Err(format!(
                            "Placeholder '{}' expects 'true' or 'false', got '{value}'.",
                            placeholder.name
                        ));
                    }
                }
                PlaceholderKind::Choice(choices) => {
                    if !choices.iter().any(|c| c == &value) {
                        return Err(format!(
                            "Placeholder '{}' expects one of [{}], got '{value}'.",
                            placeholder.name,
                            choices.join(", ")
                        ));
                    }
                }
                PlaceholderKind::Text => {}
            }

            if let Some(pattern) = &placeholder.regex {
                let re = regex::Regex::new(pattern).map_err(|e| {
                    format!(
                        "Invalid regex '{pattern}' for placeholder '{}': {e}",
                        placeholder.name
                    )
                })?;
                if !re.is_match(&value) {
                    return Err(format!(
                        "Placeholder '{}' value '{value}' does not match pattern '{pattern}'.",
                        placeholder.name
                    ));
                }
            }
        }

        Ok(resolved)
    }

    /// Returns the sorted relative paths that would be generated, without writing to disk.
    pub fn preview(
        &self,
        project_name: &str,
        answers: &BTreeMap<String, String>,
    ) -> Result<Vec<PathBuf>, String> {
        let checked = self.check_answers(answers)?;
        let parser = build_liquid_parser()?;
        let globals = self.build_globals(project_name, &checked);
        let entries = self.collect_planned_files(&parser, &globals)?;
        Ok(entries.into_iter().map(|(_, rel)| rel).collect())
    }

    /// Renders the template into `dest`, returning the written relative paths.
    ///
    /// Refuses if `dest` already exists and is non-empty.
    pub fn generate(
        &self,
        dest: &Path,
        project_name: &str,
        answers: &BTreeMap<String, String>,
    ) -> Result<Vec<PathBuf>, String> {
        ensure_empty_or_absent(dest)?;

        let checked = self.check_answers(answers)?;
        let parser = build_liquid_parser()?;
        let globals = self.build_globals(project_name, &checked);
        let entries = self.collect_planned_files(&parser, &globals)?;

        std::fs::create_dir_all(dest)
            .map_err(|e| format!("Failed to create destination '{}': {e}", dest.display()))?;

        let mut written = Vec::with_capacity(entries.len());
        for (src, rel) in entries {
            let target = dest.join(&rel);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    format!("Failed to create directory '{}': {e}", parent.display())
                })?;
            }

            let bytes = std::fs::read(&src)
                .map_err(|e| format!("Failed to read template file '{}': {e}", src.display()))?;

            match std::str::from_utf8(&bytes) {
                Ok(text) => {
                    let rendered = render_liquid(&parser, &globals, text, &src)?;
                    std::fs::write(&target, rendered.as_bytes())
                        .map_err(|e| format!("Failed to write file '{}': {e}", target.display()))?;
                }
                Err(_) => {
                    std::fs::write(&target, &bytes).map_err(|e| {
                        format!("Failed to write binary file '{}': {e}", target.display())
                    })?;
                }
            }

            written.push(rel);
        }

        Ok(written)
    }

    fn build_globals(
        &self,
        project_name: &str,
        checked: &BTreeMap<String, String>,
    ) -> liquid::Object {
        let mut globals = liquid::Object::new();

        for (key, value) in checked {
            let is_bool = self
                .placeholders
                .iter()
                .find(|p| &p.name == key)
                .is_some_and(|p| matches!(p.kind, PlaceholderKind::Bool));

            if is_bool {
                let flag = value == "true";
                globals.insert(key.clone().into(), liquid::model::Value::scalar(flag));
            } else {
                globals.insert(
                    key.clone().into(),
                    liquid::model::Value::scalar(value.clone()),
                );
            }
        }

        let crate_name = to_snake_case(project_name);
        let os_arch = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);

        globals.insert(
            "project-name".into(),
            liquid::model::Value::scalar(project_name.to_string()),
        );
        globals.insert(
            "crate_name".into(),
            liquid::model::Value::scalar(crate_name),
        );
        // cargo-generate's built-in `authors` is empty here, unless the
        // template asks it as a question: then the answer stands (#303).
        if !globals.contains_key("authors") {
            globals.insert(
                "authors".into(),
                liquid::model::Value::scalar(String::new()),
            );
        }
        globals.insert("crate_type".into(), liquid::model::Value::scalar("bin"));
        globals.insert("os-arch".into(), liquid::model::Value::scalar(os_arch));

        globals
    }

    fn collect_planned_files(
        &self,
        parser: &liquid::Parser,
        globals: &liquid::Object,
    ) -> Result<Vec<(PathBuf, PathBuf)>, String> {
        let mut raw_files = Vec::new();
        walk_template_dir(&self.folder, &self.folder, &mut raw_files)?;

        let mut planned = Vec::new();
        for (abs_path, rel_path) in raw_files {
            if self.is_excluded(&rel_path) {
                continue;
            }
            let rendered_rel = render_relative_path(parser, globals, &rel_path)?;
            planned.push((abs_path, rendered_rel));
        }

        planned.sort_by(|a, b| a.1.cmp(&b.1));
        Ok(planned)
    }

    fn is_excluded(&self, rel_path: &Path) -> bool {
        let normalized = normalize_rel_path(rel_path);
        if normalized == CONFIG_FILE || normalized == SOURCE_FILE {
            return true;
        }
        if self
            .ignores
            .iter()
            .any(|pat| glob_matches(pat, &normalized))
        {
            return true;
        }
        if !self.includes.is_empty()
            && !self
                .includes
                .iter()
                .any(|pat| glob_matches(pat, &normalized))
        {
            return true;
        }
        false
    }
}

/// Clones a git template repository with `--depth 1` into `into`.
///
/// Refuses URLs starting with `-` to prevent option injection.
pub fn fetch_git(url: &str, into: &Path) -> Result<PathBuf, String> {
    fetch_git_at(url, None, into)
}

/// [`fetch_git`] of a branch or a tag, and of the newest state with none.
pub fn fetch_git_at(url: &str, at: Option<&str>, into: &Path) -> Result<PathBuf, String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("Git URL must not be empty.".to_string());
    }
    if trimmed.starts_with('-') {
        return Err(format!("Refusing git URL starting with '-': '{url}'."));
    }

    let output = crawrad_os::process::no_console("git")
        .arg("clone")
        .arg("--depth")
        .arg("1")
        .args(at.map(|name| format!("--branch={name}")))
        .arg("--")
        .arg(trimmed)
        .arg(into)
        .output()
        .map_err(|e| format!("Failed to run git clone: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("git clone failed ({}): {stderr}", output.status));
    }

    Ok(into.to_path_buf())
}

fn parse_template_section(doc: &toml_edit::DocumentMut) -> (Vec<String>, Vec<String>) {
    let Some(table) = doc.get("template").and_then(|item| item.as_table_like()) else {
        return (Vec::new(), Vec::new());
    };

    let mut ignores = read_string_array(table.get("ignore"));
    ignores.extend(read_string_array(table.get("exclude")));
    let includes = read_string_array(table.get("include"));
    (ignores, includes)
}

fn parse_crawrad_meta(doc: &toml_edit::DocumentMut) -> CrawradMeta {
    let Some(table) = doc.get("crawrad").and_then(|item| item.as_table_like()) else {
        return CrawradMeta::default();
    };

    CrawradMeta {
        name: table.get("name").and_then(|v| v.as_str()).map(String::from),
        category: table
            .get("category")
            .and_then(|v| v.as_str())
            .map(String::from),
        description: table
            .get("description")
            .and_then(|v| v.as_str())
            .map(String::from),
        icon: table.get("icon").and_then(|v| v.as_str()).map(String::from),
    }
}

fn parse_placeholders(doc: &toml_edit::DocumentMut) -> Result<Vec<Placeholder>, String> {
    let Some(table) = doc
        .get("placeholders")
        .and_then(|item| item.as_table_like())
    else {
        return Ok(Vec::new());
    };

    let mut result = Vec::new();
    for (name, item) in table.iter() {
        let entry = item
            .as_table_like()
            .ok_or_else(|| format!("Placeholder '{name}' must be a table."))?;

        let prompt = entry
            .get("prompt")
            .and_then(|v| v.as_str())
            .unwrap_or(name)
            .to_string();

        let choices = entry
            .get("choices")
            .map(|_| read_string_array(entry.get("choices")));
        let type_str = entry.get("type").and_then(|v| v.as_str());

        let kind = match choices {
            Some(list) => PlaceholderKind::Choice(list),
            None => match type_str {
                Some("bool") => PlaceholderKind::Bool,
                Some("string") | None => PlaceholderKind::Text,
                Some(other) => {
                    return Err(format!(
                        "Placeholder '{name}' has unsupported type '{other}'."
                    ));
                }
            },
        };

        let default = entry.get("default").and_then(toml_item_to_string);
        let regex = entry
            .get("regex")
            .and_then(|v| v.as_str())
            .map(String::from);

        result.push(Placeholder {
            name: name.to_string(),
            prompt,
            kind,
            default,
            regex,
        });
    }

    Ok(result)
}

fn read_string_array(item: Option<&toml_edit::Item>) -> Vec<String> {
    let Some(array) = item.and_then(|i| i.as_array()) else {
        return Vec::new();
    };
    array
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect()
}

fn toml_item_to_string(item: &toml_edit::Item) -> Option<String> {
    if let Some(s) = item.as_str() {
        return Some(s.to_string());
    }
    if let Some(b) = item.as_bool() {
        return Some(b.to_string());
    }
    if let Some(i) = item.as_integer() {
        return Some(i.to_string());
    }
    if let Some(f) = item.as_float() {
        return Some(f.to_string());
    }
    None
}

fn ensure_empty_or_absent(dest: &Path) -> Result<(), String> {
    if !dest.exists() {
        return Ok(());
    }
    if !dest.is_dir() {
        return Err(format!(
            "Destination '{}' exists and is not a directory.",
            dest.display()
        ));
    }
    let mut entries = std::fs::read_dir(dest)
        .map_err(|e| format!("Failed to read destination '{}': {e}", dest.display()))?;
    if entries.next().is_some() {
        return Err(format!(
            "Destination '{}' already exists and is not empty.",
            dest.display()
        ));
    }
    Ok(())
}

fn build_liquid_parser() -> Result<liquid::Parser, String> {
    liquid::ParserBuilder::with_stdlib()
        .build()
        .map_err(|e| format!("Failed to initialize Liquid parser: {e}"))
}

fn render_liquid(
    parser: &liquid::Parser,
    globals: &liquid::Object,
    source: &str,
    context_path: &Path,
) -> Result<String, String> {
    let template = parser.parse(source).map_err(|e| {
        format!(
            "Failed to parse Liquid template '{}': {e}",
            context_path.display()
        )
    })?;
    template.render(globals).map_err(|e| {
        format!(
            "Failed to render Liquid template '{}': {e}",
            context_path.display()
        )
    })
}

fn render_relative_path(
    parser: &liquid::Parser,
    globals: &liquid::Object,
    rel_path: &Path,
) -> Result<PathBuf, String> {
    let components: Vec<_> = rel_path.components().collect();
    let last_idx = components.len().saturating_sub(1);
    let mut out = PathBuf::new();

    for (idx, comp) in components.into_iter().enumerate() {
        let Component::Normal(os_name) = comp else {
            continue;
        };
        let raw_name = os_name.to_string_lossy();
        let mut rendered = if raw_name.contains("{{") || raw_name.contains("{%") {
            render_liquid(parser, globals, &raw_name, rel_path)?
        } else {
            raw_name.into_owned()
        };

        if idx == last_idx
            && let Some(stripped) = rendered.strip_suffix(".liquid")
        {
            rendered = stripped.to_string();
        }

        if rendered.is_empty()
            || rendered == "."
            || rendered == ".."
            || rendered.contains(['/', '\\'])
        {
            return Err(format!(
                "Rendered path component '{rendered}' from '{}' is invalid.",
                rel_path.display()
            ));
        }

        out.push(rendered);
    }

    Ok(out)
}

fn walk_template_dir(
    root: &Path,
    dir: &Path,
    out: &mut Vec<(PathBuf, PathBuf)>,
) -> Result<(), String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|e| format!("Failed to read directory '{}': {e}", dir.display()))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("Failed to read directory entry: {e}"))?;
        let path = entry.path();
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy();

        let file_type = entry
            .file_type()
            .map_err(|e| format!("Failed to inspect '{}': {e}", path.display()))?;

        if file_type.is_dir() {
            if name == ".git" || name == "target" {
                continue;
            }
            walk_template_dir(root, &path, out)?;
        } else if file_type.is_file() {
            let rel = path
                .strip_prefix(root)
                .map_err(|e| format!("Failed to compute relative path: {e}"))?
                .to_path_buf();
            out.push((path, rel));
        }
    }

    Ok(())
}

fn normalize_rel_path(path: &Path) -> String {
    path.components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn to_snake_case(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut prev_was_sep_or_lower = false;

    for ch in name.chars() {
        if ch == '-' || ch == ' ' {
            if !out.ends_with('_') {
                out.push('_');
            }
            prev_was_sep_or_lower = false;
        } else if ch.is_uppercase() {
            if prev_was_sep_or_lower && !out.ends_with('_') {
                out.push('_');
            }
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
            prev_was_sep_or_lower = false;
        } else {
            out.push(ch);
            prev_was_sep_or_lower = ch != '_';
        }
    }

    out
}

fn glob_matches(pattern: &str, path: &str) -> bool {
    let cleaned = pattern
        .trim()
        .trim_start_matches("./")
        .trim_start_matches('/');
    if cleaned.is_empty() {
        return false;
    }

    let normalized_pattern = if cleaned.ends_with('/') {
        format!("{cleaned}**")
    } else {
        cleaned.to_string()
    };

    if normalized_pattern.contains('/') {
        segment_match(
            &normalized_pattern.split('/').collect::<Vec<_>>(),
            &path.split('/').collect::<Vec<_>>(),
        )
    } else {
        let pat_parts = [normalized_pattern.as_str()];
        let path_parts: Vec<&str> = path.split('/').collect();
        if segment_match(&pat_parts, &path_parts) {
            return true;
        }
        path_parts
            .last()
            .is_some_and(|file_name| wildcard_match(&normalized_pattern, file_name))
    }
}

fn segment_match(pattern: &[&str], path: &[&str]) -> bool {
    match (pattern.first(), path.first()) {
        (None, None) => true,
        (Some(&"**"), _) => {
            if segment_match(&pattern[1..], path) {
                return true;
            }
            !path.is_empty() && segment_match(pattern, &path[1..])
        }
        (Some(pat), Some(seg)) => {
            wildcard_match(pat, seg) && segment_match(&pattern[1..], &path[1..])
        }
        (Some(_), None) | (None, Some(_)) => false,
    }
}

fn wildcard_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let mut dp = vec![vec![false; t.len() + 1]; p.len() + 1];
    dp[0][0] = true;

    for i in 1..=p.len() {
        if p[i - 1] == '*' {
            dp[i][0] = dp[i - 1][0];
        }
    }

    for i in 1..=p.len() {
        for j in 1..=t.len() {
            dp[i][j] = match p[i - 1] {
                '*' => dp[i - 1][j] || dp[i][j - 1],
                '?' => dp[i - 1][j - 1],
                c => dp[i - 1][j - 1] && c == t[j - 1],
            };
        }
    }

    dp[p.len()][t.len()]
}

#[cfg(test)]
#[path = "test/cargo_template/test.rs"]
mod tests;
