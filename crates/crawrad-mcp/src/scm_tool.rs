//! The Source Control tools' catalogue entries (#153).
//!
//! What they DO lives in `crawrad_host::source_control_tool`, through the
//! panel's own model; this crate only says what each one takes. The IDE's
//! test holds the two name lists to each other.

use serde_json::json;

use crate::protocol::ToolDefinition;

/// The paths argument shared by stage, unstage and discard.
fn paths() -> serde_json::Value {
    json!({
        "type": "array",
        "items": { "type": "string" },
        "description": "Files as view.get_source_control lists them: relative to the repository, forward slashes"
    })
}

/// The catalogue entries, in the order the host lists its tools.
pub fn definitions() -> Vec<ToolDefinition> {
    let def = |name: &str, description: &str, input_schema: serde_json::Value| ToolDefinition {
        name: name.to_string(),
        description: description.to_string(),
        input_schema,
    };
    vec![
        def(
            "scm.stage",
            "[Operation: Write] Stages files for the next commit, as the panel's + does (#153). Staging a conflicted file marks it resolved. Answers `said`, `branch`, `changes`, `staged` and `conflicted`",
            json!({ "type": "object", "properties": { "paths": paths() }, "required": ["paths"] }),
        ),
        def(
            "scm.unstage",
            "[Operation: Write] Takes files out of the next commit and keeps their changes on disk (#153)",
            json!({ "type": "object", "properties": { "paths": paths() }, "required": ["paths"] }),
        ),
        def(
            "scm.discard",
            "[Operation: Write] Throws changes away for good: tracked files go back to the commit, new files are deleted (#153). Cannot be undone, so it refuses unless `confirm` is true",
            json!({
                "type": "object",
                "properties": {
                    "paths": paths(),
                    "confirm": { "type": "boolean", "description": "true to mean it: the changes are lost" }
                },
                "required": ["paths", "confirm"]
            }),
        ),
        def(
            "scm.commit",
            "[Operation: Write] Commits what is staged, with the panel's rules and words (#153): nothing staged, an unresolved conflict or no message refuses. `way`: commit (default), amend (the message may be left out to keep the last one), push (commit, then push) or sync (commit, pull, push)",
            json!({
                "type": "object",
                "properties": {
                    "message": { "type": "string", "description": "The commit message" },
                    "way": { "type": "string", "enum": ["commit", "amend", "push", "sync"] }
                }
            }),
        ),
        def(
            "scm.switch",
            "[Operation: Write] Moves to a branch with `git switch`, which refuses to lose work instead of overwriting it (#153). With `create: true`, starts the branch first",
            json!({
                "type": "object",
                "properties": {
                    "branch": { "type": "string", "description": "The branch name" },
                    "create": { "type": "boolean", "description": "Start a new branch here and move to it" }
                },
                "required": ["branch"]
            }),
        ),
        def(
            "scm.share",
            "[Operation: Write] Reaches the remote (#153): pull, push (publishes a branch the remote never saw) or sync (pull, then push). Pull and sync refuse on a branch that is not on the remote yet",
            json!({
                "type": "object",
                "properties": { "way": { "type": "string", "enum": ["pull", "push", "sync"] } },
                "required": ["way"]
            }),
        ),
        def(
            "scm.blame",
            "[Operation: Read] Who last touched each line of a file (#153), as `runs` of lines sharing a commit: `from`, `to` (one-based), `commit` (short hash), `author`, `when` (seconds since the epoch) and `subject`; lines not committed yet carry `uncommitted: true`",
            json!({
                "type": "object",
                "properties": { "path": { "type": "string", "description": "The file, relative to the repository" } },
                "required": ["path"]
            }),
        ),
        def(
            "scm.conflicts",
            "[Operation: Read] The merge conflicts in a file (#153): each `clash` (numbered from 0) with its `start` line, `lines`, `ours` and `theirs` text and labels, and `base` when git kept it",
            json!({
                "type": "object",
                "properties": { "path": { "type": "string", "description": "The file, relative to the repository" } },
                "required": ["path"]
            }),
        ),
        def(
            "scm.resolve",
            "[Operation: Write] Settles conflicts in a file by writing it (#153): `take` ours, theirs or both (ours first), for one `clash` from scm.conflicts or for all of them. Does not stage: scm.stage then marks the file resolved",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "The file, relative to the repository" },
                    "take": { "type": "string", "enum": ["ours", "theirs", "both"] },
                    "clash": { "type": "integer", "description": "The clash number from scm.conflicts; every clash when left out" }
                },
                "required": ["path", "take"]
            }),
        ),
    ]
}

/// The answer envelope, and the audit's word for it. A read is answered as
/// data; a write also says, in its own words, what it did.
pub fn result(
    name: &str,
    answer: Result<serde_json::Value, String>,
) -> (crate::protocol::ToolCallResult, &'static str) {
    use crate::protocol::ToolCallResult;
    match answer {
        Err(why) => (ToolCallResult::error_text("scm-refused", why), "error"),
        Ok(data) if matches!(name, "scm.blame" | "scm.conflicts") => {
            (ToolCallResult::success_read_json(data), "applied")
        }
        Ok(data) => {
            let said = data["said"].as_str().unwrap_or("done").to_string();
            (ToolCallResult::success_json(data, said), "applied")
        }
    }
}
