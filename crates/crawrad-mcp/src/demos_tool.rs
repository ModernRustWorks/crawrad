//! The catalogue entries of the finished programs of `crawrad-demos` (#610).
//!
//! What they do lives in `crawrad_host::demos_tool`.

use serde_json::{Value, json};

use crate::protocol::{ToolCallResult, ToolDefinition};

/// The catalogue entries, in the order the host lists its tools.
pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition::new(
            "demos.list",
            "[Operation: Read] Lists the finished programs to open and learn from (#610): each with `id`, `name`, `group`, `summary`, `about`, `shows`, `runs_on`, `source` (its page) and `picture` (a file on this computer). Reads the ones already here; brings them over the network when there are none or `refresh` is true. `newest` is true when this version has none of its own yet",
            json!({
                "type": "object",
                "properties": {
                    "refresh": {
                        "type": "boolean",
                        "description": "When true, brings the list again over the network"
                    }
                }
            }),
        ),
        ToolDefinition::new(
            "demos.copy",
            "[Operation: Write] Copies a demo to `folder` as a project of the user (#610). Refuses a folder that already has something. Writes the project only; call project.open to open it in the IDE",
            json!({
                "type": "object",
                "properties": {
                    "id": { "type": "string", "description": "The id of a demo of demos.list" },
                    "folder": {
                        "type": "string",
                        "description": "The whole path of the folder of the new project"
                    }
                },
                "required": ["id", "folder"]
            }),
        ),
    ]
}

/// The answer envelope and the audit's word for it.
pub fn result(name: &str, answer: Result<Value, String>) -> (ToolCallResult, &'static str) {
    ToolCallResult::of_answer("demos-refused", name == "demos.list", answer)
}
