//! MCP tool adapters for `skills.list` and `skills.read`.

use std::path::Path;

use serde_json::{Value, json};

use crate::protocol::ToolCallResult;
use crate::run_tool::Answer;
use crate::skills::{SkillCatalogue, SkillQuery, UNTRUSTED_CONTENT_NOTICE};

/// Returns true when `name` refers to one of the skills catalogue tools.
///
/// Canonical names follow the IDE's `family.verb` convention (`skills.list`,
/// `skills.read`); underscore aliases (`skills_list`, `skill_read`) are also
/// accepted during dispatch.
pub fn is_skills_tool(name: &str) -> bool {
    matches!(
        name,
        "skills.list" | "skills.read" | "skills_list" | "skill_read"
    )
}

/// Handles `skills.list`: returns metadata only (`name`, `description`, `path`,
/// `origin`), plus any reported collisions or rejected entries. Never returns bodies.
pub fn skills_list(catalogue: &SkillCatalogue) -> Answer {
    let listing = catalogue.list();
    let skills: Vec<Value> = listing
        .skills
        .iter()
        .map(|s| {
            json!({
                "name": s.name,
                "description": s.description,
                "path": s.path,
                "origin": {
                    "kind": s.origin.kind,
                    "id": s.origin.id,
                    "version": s.origin.version,
                    "root": s.origin.root,
                    "label": s.origin.label(),
                }
            })
        })
        .collect();

    let collisions: Vec<Value> = listing
        .collisions
        .iter()
        .map(|c| {
            json!({
                "name": c.name,
                "entries": c.entries.iter().map(|e| {
                    json!({
                        "path": e.path,
                        "origin": {
                            "kind": e.origin.kind,
                            "id": e.origin.id,
                            "version": e.origin.version,
                            "root": e.origin.root,
                            "label": e.origin.label(),
                        }
                    })
                }).collect::<Vec<_>>()
            })
        })
        .collect();

    let rejected: Vec<Value> = listing
        .rejected
        .iter()
        .map(|r| {
            json!({
                "path": r.path,
                "code": r.code,
                "reason": r.reason,
                "origin": {
                    "kind": r.origin.kind,
                    "id": r.origin.id,
                    "version": r.origin.version,
                    "root": r.origin.root,
                    "label": r.origin.label(),
                }
            })
        })
        .collect();

    let data = json!({
        "skills": skills,
        "collisions": collisions,
        "rejected": rejected,
        "count": listing.skills.len(),
    });
    (ToolCallResult::success_read_json(data), "applied")
}

/// Handles `skills.read`: returns one verified skill's `SKILL.md` (or a supporting
/// file resolved against the skill root), tagged with origin, digest, and explicit
/// untrusted-data framing in the MCP payload.
pub fn skill_read(catalogue: &SkillCatalogue, args: &Value) -> Answer {
    let query = SkillQuery {
        name: args.get("name").and_then(Value::as_str),
        path: args.get("path").and_then(Value::as_str),
        origin: args.get("origin").and_then(Value::as_str),
        file: args.get("file").and_then(Value::as_str),
        expected_sha256: args.get("expected_sha256").and_then(Value::as_str),
    };

    match catalogue.read(&query) {
        Ok(loaded) => {
            let mut payload = json!({
                "trust": "untrusted-data",
                "notice": UNTRUSTED_CONTENT_NOTICE,
                "name": loaded.name,
                "description": loaded.description,
                "origin": {
                    "kind": loaded.origin.kind,
                    "id": loaded.origin.id,
                    "version": loaded.origin.version,
                    "root": loaded.origin.root,
                    "label": loaded.origin.label(),
                },
                "file": loaded.file,
                "path": loaded.path,
                "resolved_path": loaded.resolved_path,
                "sha256": loaded.sha256,
                "size": loaded.size,
                "skill_digest": loaded.skill_digest,
                "integrity": loaded.integrity,
                "is_supporting_file": loaded.is_supporting_file,
                "activated": loaded.activated,
                "files": loaded.files,
                "body": loaded.body,
            });
            if !loaded.declared_allowed_tools_ignored.is_empty()
                && let Some(obj) = payload.as_object_mut()
            {
                obj.insert(
                    "declared_allowed_tools_ignored".to_string(),
                    json!(loaded.declared_allowed_tools_ignored),
                );
            }
            (ToolCallResult::success_read_json(payload), "applied")
        }
        Err(err) => (
            ToolCallResult::error_text(err.code(), err.to_string()),
            "error",
        ),
    }
}

/// Dispatches skills tools using the server-owned skill catalogue.
///
/// The `_workspace_root` parameter is kept for caller compatibility and
/// intentionally ignored so the MCP serves only its own skill.
pub fn dispatch(name: &str, _workspace_root: Option<&Path>, args: &Value) -> Option<Answer> {
    if !is_skills_tool(name) {
        return None;
    }
    let catalogue = SkillCatalogue::server_owned();
    match name {
        "skills.list" | "skills_list" => Some(skills_list(&catalogue)),
        "skills.read" | "skill_read" => Some(skill_read(&catalogue, args)),
        _ => None,
    }
}

#[cfg(test)]
#[path = "test/skills_tool/test.rs"]
mod tests;
