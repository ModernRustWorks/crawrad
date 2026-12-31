//! Project locales persistence in `locales/<code>.toml`.

use std::path::{Path, PathBuf};

/// Directory name under project directory where locale files are stored.
pub const LOCALES_DIR: &str = "locales";

/// The project whose `locales/` the IDE works on: `member`, the project of what is
/// open, else the active one of `group`. It is the folder the generator reads.
///
/// CrawRAD used to keep the translations beside the group's `Cargo.toml`, where no
/// app got them. A group with a single project gives them to it here.
pub fn project_of(member: Option<PathBuf>, group: Option<PathBuf>) -> Option<PathBuf> {
    let Some(group) = group else { return member };
    let Some(member) = member.or_else(|| crate::active_project::active_member_folder(&group))
    else {
        return Some(group);
    };
    let (old, new) = (group.join(LOCALES_DIR), member.join(LOCALES_DIR));
    if old != new
        && old.is_dir()
        && !new.exists()
        && crate::workspace::members(&group).as_slice() == [member.clone()]
    {
        // Left where it was, the folder is only not found, as before.
        let _ = std::fs::rename(&old, &new);
    }
    Some(member)
}

/// Returns the sorted language codes of existing `locales/<code>.toml` files.
pub fn list_locales(project_dir: &Path) -> Vec<String> {
    let dir = project_dir.join(LOCALES_DIR);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut codes = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file()
            && path.extension().is_some_and(|ext| ext == "toml")
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
        {
            codes.push(stem.to_string());
        }
    }
    codes.sort();
    codes
}

/// The languages a project is translated to: [`list_locales`] without English,
/// which is the source.
pub fn translated(project_dir: Option<&Path>) -> Vec<String> {
    let mut codes = project_dir.map(list_locales).unwrap_or_default();
    codes.retain(|code| code != "en");
    codes
}

/// Reads a locale file `locales/<code>.toml` into `(key, text, from)` tuples.
///
/// Missing file returns an empty list. Malformed entries are skipped.
pub fn read_locale(project_dir: &Path, code: &str) -> Vec<(String, String, String)> {
    let path = project_dir.join(LOCALES_DIR).join(format!("{code}.toml"));
    let Ok(content) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };
    let Ok(table) = toml::from_str::<toml::Table>(&content) else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    for (key, val) in &table {
        let Some(item) = val.as_table() else {
            continue;
        };
        let Some(text) = item.get("text").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(from) = item.get("from").and_then(|v| v.as_str()) else {
            continue;
        };
        entries.push((key.clone(), text.to_string(), from.to_string()));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries
}

/// A TOML basic string, on one line: a line break in a text is written `\n`.
fn quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The entries of a locale file that is about to be rewritten. What
/// [`read_locale`] leaves out would be lost, so a file with it is refused.
fn read_to_rewrite(
    project_dir: &Path,
    code: &str,
) -> Result<Vec<(String, String, String)>, String> {
    let path = project_dir.join(LOCALES_DIR).join(format!("{code}.toml"));
    if !path.exists() {
        return Ok(Vec::new());
    }
    let refused = |why: String| {
        format!(
            "{} is not as CrawRAD writes it, and was left as it is: {why}",
            path.display()
        )
    };
    let content = std::fs::read_to_string(&path).map_err(|e| refused(e.to_string()))?;
    let table: toml::Table = toml::from_str(&content).map_err(|e| refused(e.to_string()))?;
    let entries = read_locale(project_dir, code);
    let known = |key: &String| entries.iter().any(|(k, _, _)| k == key);
    match table.keys().find(|key| !known(key)) {
        Some(key) => Err(refused(format!("`{key}` has no `text` and `from`"))),
        None => Ok(entries),
    }
}

/// Writes locale entries to `locales/<code>.toml`, creating the directory if missing.
///
/// Entries are written sorted by key, one entry per line.
pub fn write_locale(
    project_dir: &Path,
    code: &str,
    entries: &[(String, String, String)],
) -> Result<(), String> {
    let dir = project_dir.join(LOCALES_DIR);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("cannot create directory {}: {e}", dir.display()))?;
    let path = dir.join(format!("{code}.toml"));

    let mut sorted_entries = entries.to_vec();
    sorted_entries.sort_by(|a, b| a.0.cmp(&b.0));
    sorted_entries.dedup_by(|a, b| a.0 == b.0);

    let mut content = String::new();
    for (key, text, from) in &sorted_entries {
        content.push_str(&format!(
            "{} = {{ text = {}, from = {} }}\n",
            quoted(key),
            quoted(text),
            quoted(from),
        ));
    }
    crawrad_os::safe_file::write(&path, content)
        .map_err(|e| format!("cannot write file {}: {e}", path.display()))?;
    Ok(())
}

/// Removes `locales/<code>.toml` if it exists.
pub fn remove_locale(project_dir: &Path, code: &str) -> Result<(), String> {
    let path = project_dir.join(LOCALES_DIR).join(format!("{code}.toml"));
    if path.exists() {
        std::fs::remove_file(&path)
            .map_err(|e| format!("cannot remove file {}: {e}", path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "test/locales/test.rs"]
mod tests;

/// A locale file: its code and its `(key, text, from)` entries.
pub type LocaleEntries = (String, Vec<(String, String, String)>);

/// Every locale of the project and the texts of its code, which the project's
/// Translations show together.
pub fn read_texts(project_dir: &Path) -> (Vec<LocaleEntries>, Vec<(String, String)>) {
    (read_all(project_dir), crate::code_texts::read(project_dir))
}

/// Every locale of the project, in [`list_locales`] order, with its entries.
pub fn read_all(project_dir: &Path) -> Vec<LocaleEntries> {
    list_locales(project_dir)
        .into_iter()
        .map(|code| {
            let entries = read_locale(project_dir, &code);
            (code, entries)
        })
        .collect()
}

/// Sets one translation (`from` = the English it translates) and rewrites the file.
///
/// # Errors
/// When the file cannot be written, or has something this would lose: it is
/// left as it is.
pub fn set_entry(
    project_dir: &Path,
    code: &str,
    key: &str,
    text: &str,
    from: &str,
) -> Result<(), String> {
    let mut entries = read_to_rewrite(project_dir, code)?;
    entries.retain(|(k, _, _)| k != key);
    entries.push((key.to_string(), text.to_string(), from.to_string()));
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    write_locale(project_dir, code, &entries)
}
