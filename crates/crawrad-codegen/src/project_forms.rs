//! Project-wide form discovery and main-form resolution.
//!
//! Code generation runs for one document at a time, while `src/main.rs` (and
//! `src/lib.rs` for Mobile targets) belongs to the whole crate and must
//! declare every form in `src/*.crawform` while opening only the main one.

use std::path::Path;

use crate::{Erro, identificador};

/// Goes over the declaration of a module only the generator writes: `cargo fmt`
/// leaves it as it is, and so finds nothing to say about a project of the IDE.
pub const GENERATED_MODULE: &str = "#[rustfmt::skip]\n";

/// The forms belonging to a project and which one `main()` opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectForms {
    /// Base names of `src/*.crawform` (sorted, `main` first), always including
    /// the document being generated.
    pub forms: Vec<String>,
    /// Base name of the form opened by `main()`.
    pub main: String,
}

impl ProjectForms {
    /// The `mod` declarations of every form, main first: the user's module and
    /// its generated designer beside it.
    pub fn module_declarations(&self) -> String {
        self.forms
            .iter()
            .map(|form| {
                format!(
                    "mod {form};\n{GENERATED_MODULE}#[path = \"{form}{}\"]\npub mod {form}_designer;\n",
                    crate::SUFIXO_GERADO
                )
            })
            .collect()
    }

    /// Single-form project where `form_name` is both the only form and the main form.
    pub fn single(form_name: impl Into<String>) -> Self {
        let name = form_name.into();
        Self {
            forms: vec![name.clone()],
            main: name,
        }
    }

    /// Resolves all forms in `project_root/src/*.crawform` (always including
    /// `current_form`) and chooses `main` in priority order:
    ///
    /// 1. `[package.metadata.crawrad] main_form` in `Cargo.toml`, if that form exists.
    /// 2. `form_main`, if it exists.
    /// 3. The form opened by the existing `src/main.rs`, if that form exists.
    /// 4. The only or first form in alphabetical order.
    pub fn resolve_in(project_root: &Path, current_form: &str) -> Self {
        let mut forms = collect_src_forms(project_root);
        if !forms.iter().any(|f| f == current_form) {
            forms.push(current_form.to_string());
        }
        forms.sort();
        forms.dedup();

        let manifest_main = std::fs::read_to_string(project_root.join("Cargo.toml"))
            .ok()
            .and_then(|text| main_form_from_manifest(&text))
            .filter(|name| forms.iter().any(|f| f == name));

        let conventional_main =
            manifest_main.or_else(|| forms.iter().find(|f| f.as_str() == "form_main").cloned());

        let main = conventional_main
            .or_else(|| {
                std::fs::read_to_string(project_root.join("src/main.rs"))
                    .ok()
                    .and_then(|text| main_form_from_main_rs(&text))
                    .filter(|name| forms.iter().any(|f| f == name))
            })
            .unwrap_or_else(|| forms[0].clone());

        if let Some(pos) = forms.iter().position(|f| f == &main) {
            let entry = forms.remove(pos);
            forms.insert(0, entry);
        }

        Self { forms, main }
    }
}

fn collect_src_forms(project_root: &Path) -> Vec<String> {
    let src = project_root.join("src");
    let Ok(entries) = std::fs::read_dir(&src) else {
        return Vec::new();
    };
    let mut forms = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_crawform = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("crawform"));
        if !is_crawform {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if let Ok(valid) = identificador(stem) {
            forms.push(valid);
        }
    }
    forms
}

/// Reads `[package.metadata.crawrad] main_form` from `Cargo.toml` text.
pub(crate) fn main_form_from_manifest(manifest: &str) -> Option<String> {
    let mut in_crawrad = false;
    for line in manifest.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') {
            in_crawrad = trimmed
                .split('#')
                .next()
                .is_some_and(|h| h.trim() == "[package.metadata.crawrad]");
            continue;
        }
        if in_crawrad
            && let Some(rest) = trimmed.strip_prefix("main_form")
            && let Some(rest) = rest.trim_start().strip_prefix('=')
        {
            let rest = rest.split('#').next().unwrap_or(rest).trim();
            let value = rest.trim_matches('"');
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

/// Extracts the form base name opened by an existing `src/main.rs`.
pub(crate) fn main_form_from_main_rs(main_rs: &str) -> Option<String> {
    for line in main_rs.lines() {
        let trimmed = line.trim();
        if let Some(pos) = trimmed.find("_designer::app_main()") {
            let prefix = &trimmed[..pos];
            let ident = prefix
                .rsplit(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .next()
                .unwrap_or("");
            if !ident.is_empty() {
                return Some(ident.to_string());
            }
        }
        if let Some(rest) = trimmed.strip_prefix("use ")
            && let Some(pos) = rest.find("_designer::")
        {
            let ident = rest[..pos].trim();
            if !ident.is_empty() && ident.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return Some(ident.to_string());
            }
        }
    }
    None
}

/// Updates `[package.metadata.crawrad] main_form` in `project_root/Cargo.toml`
/// from `old_form` to `new_form` when it currently names `old_form`.
///
/// Returns `Ok(true)` if `Cargo.toml` was updated, `Ok(false)` if `Cargo.toml`
/// was absent or `main_form` did not match `old_form`.
pub fn update_manifest_main_form(
    project_root: &Path,
    old_form: &str,
    new_form: &str,
) -> Result<bool, Erro> {
    if old_form == new_form || old_form.is_empty() || new_form.is_empty() {
        return Ok(false);
    }
    let manifest_path = project_root.join("Cargo.toml");
    let content = match std::fs::read_to_string(&manifest_path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => {
            return Err(Erro::Io {
                caminho: manifest_path.display().to_string(),
                fonte: e,
            });
        }
    };

    let mut in_crawrad = false;
    let mut changed = false;
    let mut out = String::with_capacity(content.len());
    for line in content.split_inclusive('\n') {
        let trimmed = line.trim();
        if !trimmed.is_empty() && !trimmed.starts_with('#') && trimmed.starts_with('[') {
            in_crawrad = trimmed
                .split('#')
                .next()
                .is_some_and(|h| h.trim() == "[package.metadata.crawrad]");
            out.push_str(line);
            continue;
        }
        if in_crawrad
            && let Some(eq_pos) = line.find('=')
            && line[..eq_pos].trim() == "main_form"
        {
            let after_eq = &line[eq_pos + 1..];
            let trimmed_val = after_eq.trim_start();
            if let Some(rest) = trimmed_val.strip_prefix('"')
                && let Some(end_quote) = rest.find('"')
                && &rest[..end_quote] == old_form
            {
                let quote_start = eq_pos + 1 + (after_eq.len() - trimmed_val.len()) + 1;
                let quote_end = quote_start + end_quote;
                out.push_str(&line[..quote_start]);
                out.push_str(new_form);
                out.push_str(&line[quote_end..]);
                changed = true;
                continue;
            }
        }
        out.push_str(line);
    }

    if changed {
        crate::gravar(&manifest_path, &out)?;
    }
    Ok(changed)
}
