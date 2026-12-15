//! Reads SARIF 2.1.0 logs from external analyzers into [`Finding`]s (#274).

use std::path::Path;

use serde_json::Value;

use crate::lint::Finding;

/// Parses a SARIF 2.1.0 JSON log produced by `analyzer` into [`Finding`]s.
///
/// File URIs under `root` are turned into crate-relative paths with forward
/// slashes; URIs outside `root` are kept as given. Results with `level = "none"`
/// are skipped.
///
/// # Errors
///
/// Returns an error naming `analyzer` if `text` is not valid JSON or has no
/// `runs` array.
pub fn findings_from_sarif(
    text: &str,
    analyzer: &str,
    root: &Path,
) -> Result<Vec<Finding>, String> {
    let doc: Value = serde_json::from_str(text)
        .map_err(|e| format!("analyzer `{analyzer}`: invalid SARIF JSON: {e}"))?;

    let runs = doc
        .get("runs")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("analyzer `{analyzer}`: SARIF has no `runs` array"))?;

    let mut findings = Vec::new();
    for run in runs {
        let Some(results) = run.get("results").and_then(Value::as_array) else {
            continue;
        };

        for result in results {
            let level = match result.get("level").and_then(Value::as_str) {
                Some("none") => continue,
                Some("error") => "error",
                Some("note") => "note",
                Some("warning") | None | Some(_) => "warning",
            };

            let rule = result
                .get("ruleId")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .or_else(|| {
                    result
                        .get("rule")
                        .and_then(|r| r.get("id"))
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                })
                .unwrap_or("finding");

            let message = result
                .get("message")
                .and_then(|m| {
                    m.get("text")
                        .and_then(Value::as_str)
                        .or_else(|| m.get("markdown").and_then(Value::as_str))
                })
                .unwrap_or_default()
                .to_string();

            let (file, line) = first_physical_location(result, root);

            findings.push(Finding {
                file,
                line,
                level: level.to_string(),
                lint: format!("{analyzer}::{rule}"),
                message,
            });
        }
    }

    Ok(findings)
}

fn first_physical_location(result: &Value, root: &Path) -> (String, usize) {
    let Some(phys) = result
        .get("locations")
        .and_then(Value::as_array)
        .and_then(|locs| locs.first())
        .and_then(|loc| loc.get("physicalLocation"))
    else {
        return (String::new(), 0);
    };

    let uri = phys
        .get("artifactLocation")
        .and_then(|a| a.get("uri"))
        .and_then(Value::as_str)
        .unwrap_or_default();

    let line = phys
        .get("region")
        .and_then(|r| r.get("startLine"))
        .and_then(Value::as_u64)
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(0);

    (normalize_uri(uri, root), line)
}

fn normalize_uri(uri: &str, root: &Path) -> String {
    if uri.is_empty() {
        return String::new();
    }

    if let Some(raw_path) = strip_file_uri_scheme(uri) {
        let decoded = percent_decode(raw_path);
        let candidate = strip_leading_slash_before_drive(&decoded);
        if let Ok(rel) = Path::new(candidate).strip_prefix(root) {
            return rel.to_string_lossy().replace('\\', "/");
        }
        return uri.to_string();
    }

    let path = Path::new(uri);
    if path.is_absolute() {
        return match path.strip_prefix(root) {
            Ok(rel) => rel.to_string_lossy().replace('\\', "/"),
            Err(_) => uri.to_string(),
        };
    }

    uri.strip_prefix("./").unwrap_or(uri).replace('\\', "/")
}

fn strip_file_uri_scheme(uri: &str) -> Option<&str> {
    if let Some(rest) = uri.strip_prefix("file://localhost/") {
        return Some(uri.get("file://localhost".len()..).unwrap_or(rest));
    }
    uri.strip_prefix("file://")
}

fn strip_leading_slash_before_drive(path: &str) -> &str {
    let bytes = path.as_bytes();
    if bytes.len() >= 3 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':' {
        &path[1..]
    } else {
        path
    }
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
#[path = "test/sarif/test.rs"]
mod tests;
