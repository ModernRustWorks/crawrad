//! Takes a snapshot of the form's database schema through `crawrad-dbprobe`
//! and writes it into the project as `portadb-schema.json`.

use std::path::{Path, PathBuf};

use crawrad_ir::{Document, Value};
use portadb_core::schema_snapshot::{SNAPSHOT_FILE, SchemaSnapshot};

/// Returns the single database `url` declared by the form's `Connection` nodes.
///
/// # Errors
///
/// Returns an error if the form has no `Connection` with a non-empty `url`,
/// or if it has `Connection` nodes pointing to different URLs.
pub fn connection_url(doc: &Document) -> Result<String, String> {
    let mut urls: Vec<String> = Vec::new();
    for node in doc.nodes.values().filter(|n| n.class == "Connection") {
        if let Some(Value::Str(raw)) = node.props.get("url") {
            let trimmed = raw.trim();
            if !trimmed.is_empty() && !urls.iter().any(|u| u == trimmed) {
                urls.push(trimmed.to_string());
            }
        }
    }
    match urls.as_slice() {
        [] => Err("the form has no Connection with a url".to_string()),
        [only] => Ok(only.clone()),
        many => Err(format!(
            "the form has more than one database: {}",
            many.join(", ")
        )),
    }
}

/// Parses `probe_answer` as a [`SchemaSnapshot`] and writes it to `member/portadb-schema.json`.
///
/// # Errors
///
/// Returns the probe's own `error` message, a JSON parse error, or an I/O error.
pub fn write(member: &Path, probe_answer: &str) -> Result<(PathBuf, usize), String> {
    if let Ok(json) = serde_json::from_str::<serde_json::Value>(probe_answer.trim())
        && let Some(err) = json.get("error").and_then(|e| e.as_str())
    {
        return Err(err.to_string());
    }
    let snapshot = SchemaSnapshot::from_json(probe_answer)?;
    let path = member.join(SNAPSHOT_FILE);
    crawrad_os::safe_file::write(&path, snapshot.to_json())
        .map_err(|e| format!("could not write {}: {e}", path.display()))?;
    Ok((path, snapshot.tables.len()))
}

/// Refreshes `portadb-schema.json` in `member` from the form's database via `exe`
/// and formats the status-bar message.
pub fn refresh(doc: &Document, member: &Path, exe: &Path) -> String {
    let attempt = || -> Result<(PathBuf, usize), String> {
        let url = connection_url(doc)?;
        let url = crate::dataset_columns::make_url_absolute(&url, Some(member));
        let answer = crate::dataset_columns::run_probe(exe, &["--url", &url, "--snapshot"])?;
        write(member, &answer)
    };
    match attempt() {
        Ok((path, count)) => {
            let noun = if count == 1 { "table" } else { "tables" };
            format!(
                "schema snapshot: {count} {noun} written to {}",
                path.display()
            )
        }
        Err(err) => format!("schema snapshot: {err}"),
    }
}

#[cfg(test)]
#[path = "test/schema_snapshot/test.rs"]
mod tests;
