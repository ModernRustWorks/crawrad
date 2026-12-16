//! Discovering database connections from the active form and user-added URLs.

use std::path::Path;

use crawrad_ir::{Document, Value};

use crate::connect::SavedConnection;

/// Where a connection entry came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionOrigin {
    /// Defined by a `Connection` node in the form document.
    Form,
    /// Saved in `<project>/.crawrad/connections.json`.
    Saved,
    /// Added manually by the user in the Data Explorer.
    Added,
}

/// A database connection shown in the Data Explorer tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionEntry {
    /// Display name (the node's `name` prop or id for form nodes; the URL for added ones).
    pub name: String,
    /// Normalized connection URL (relative SQLite paths resolved against `project_dir`).
    pub url: String,
    /// Whether the connection came from the form or was added by hand.
    pub origin: ConnectionOrigin,
}

/// Resolves relative `sqlite://` / `sqlite:` file URLs against `project_dir`.
pub fn make_url_absolute(url: &str, project_dir: Option<&Path>) -> String {
    let trimmed = url.trim();
    let relative = trimmed
        .strip_prefix("sqlite://")
        .or_else(|| trimmed.strip_prefix("sqlite:"))
        .filter(|rest| !rest.is_empty() && *rest != ":memory:" && !rest.starts_with("file:"))
        .filter(|rest| Path::new(rest).is_relative());
    match (relative, project_dir) {
        (Some(rest), Some(dir)) => format!(
            "sqlite://{}",
            dir.join(rest).to_string_lossy().replace('\\', "/")
        ),
        _ => trimmed.to_string(),
    }
}

/// Collects connections from `doc`'s `Connection` nodes, `saved` project
/// connections, and user-`added` URLs, deduplicating by normalized URL.
pub fn connections(
    doc: &Document,
    project_dir: Option<&Path>,
    added: &[String],
    saved: &[SavedConnection],
) -> Vec<ConnectionEntry> {
    let mut entries = Vec::new();
    let str_prop =
        |props: &std::collections::BTreeMap<String, Value>, key: &str| -> Option<String> {
            match props.get(key) {
                Some(Value::Str(s)) => {
                    let trimmed = s.trim();
                    (!trimmed.is_empty()).then(|| trimmed.to_string())
                }
                _ => None,
            }
        };

    for node in doc.nodes.values() {
        if node.class != "Connection" {
            continue;
        }
        let Some(raw_url) = str_prop(&node.props, "url") else {
            continue;
        };
        let name = str_prop(&node.props, "name").unwrap_or_else(|| node.id.clone());
        let url = make_url_absolute(&raw_url, project_dir);
        entries.push(ConnectionEntry {
            name,
            url,
            origin: ConnectionOrigin::Form,
        });
    }

    for entry in saved {
        let trimmed_url = entry.url.trim();
        if trimmed_url.is_empty() {
            continue;
        }
        let url = make_url_absolute(trimmed_url, project_dir);
        if entries.iter().any(|e| e.url == url) {
            continue;
        }
        let name = entry.name.trim();
        let display = if name.is_empty() {
            trimmed_url.to_string()
        } else {
            name.to_string()
        };
        entries.push(ConnectionEntry {
            name: display,
            url,
            origin: ConnectionOrigin::Saved,
        });
    }

    for raw in added {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let url = make_url_absolute(trimmed, project_dir);
        if entries.iter().any(|e| e.url == url) {
            continue;
        }
        entries.push(ConnectionEntry {
            name: trimmed.to_string(),
            url,
            origin: ConnectionOrigin::Added,
        });
    }

    entries
}
