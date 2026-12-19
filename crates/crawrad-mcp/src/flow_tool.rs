//! The `.crawflow` diagram editing tools' catalogue entries (#161).
//!
//! What they do lives in `crawrad_host::flow_tool`; this crate only says
//! what each one takes and how its answer is enveloped.

use crawrad_note::note;
use serde_json::json;

use crate::protocol::ToolDefinition;

/// Returns the MCP tool definitions for `flow.*` operations in catalogue order.
#[note("flow-tool-definitions")]
pub fn definitions() -> Vec<ToolDefinition> {
    let def = ToolDefinition::new;
    vec![
        def(
            "flow.add_scene",
            "[Operation: Write] Appends an empty scene to the open flow; optional `name` (UpperCamelCase, defaults to Scene2, Scene3, ...)",
            json!({
                "type": "object",
                "properties": {
                    "name": {
                        "type": "string",
                        "description": "Optional UpperCamelCase name for the new scene"
                    }
                }
            }),
        ),
        def(
            "flow.rename_scene",
            "[Operation: Write] Renames `scene` to `name` (UpperCamelCase) in the open flow, updating start and transitions",
            json!({
                "type": "object",
                "properties": {
                    "scene": {
                        "type": "string",
                        "description": "Current scene name"
                    },
                    "name": {
                        "type": "string",
                        "description": "New UpperCamelCase scene name"
                    }
                },
                "required": ["scene", "name"]
            }),
        ),
        def(
            "flow.remove_scene",
            "[Operation: Write] Removes `scene` and all transitions touching it from the open flow; refuses the start scene",
            json!({
                "type": "object",
                "properties": {
                    "scene": {
                        "type": "string",
                        "description": "Scene name to remove"
                    }
                },
                "required": ["scene"]
            }),
        ),
        def(
            "flow.set_start",
            "[Operation: Write] Sets `scene` as the initial start scene of the open flow",
            json!({
                "type": "object",
                "properties": {
                    "scene": {
                        "type": "string",
                        "description": "Scene name to make the start scene"
                    }
                },
                "required": ["scene"]
            }),
        ),
        def(
            "flow.add_transition",
            "[Operation: Write] Adds a transition from `from` to `to` with `trigger` ({\"Key\":\"Space\"}, {\"Timer\":2.5}, or {\"Condition\":\"handler_name\"})",
            json!({
                "type": "object",
                "properties": {
                    "from": {
                        "type": "string",
                        "description": "Source scene name"
                    },
                    "to": {
                        "type": "string",
                        "description": "Destination scene name"
                    },
                    "trigger": {
                        "type": "object",
                        "description": "Trigger object: {\"Key\":\"Space\"}, {\"Timer\":2.5}, or {\"Condition\":\"handler_name\"}"
                    }
                },
                "required": ["from", "to", "trigger"]
            }),
        ),
        def(
            "flow.remove_transition",
            "[Operation: Write] Removes the transition at 0-based `index` from the open flow",
            json!({
                "type": "object",
                "properties": {
                    "index": {
                        "type": "integer",
                        "minimum": 0,
                        "description": "0-based transition index"
                    }
                },
                "required": ["index"]
            }),
        ),
        def(
            "flow.move_scene",
            "[Operation: Write] Moves `scene` to canvas coordinates (`x`, `y`) in the open flow",
            json!({
                "type": "object",
                "properties": {
                    "scene": {
                        "type": "string",
                        "description": "Scene name to move"
                    },
                    "x": {
                        "type": "number",
                        "description": "Canvas X coordinate"
                    },
                    "y": {
                        "type": "number",
                        "description": "Canvas Y coordinate"
                    }
                },
                "required": ["scene", "x", "y"]
            }),
        ),
        def(
            "flow.undo",
            "[Operation: Write] Undoes the last edit to the open flow and writes the file",
            json!({ "type": "object", "properties": {} }),
        ),
        def(
            "flow.redo",
            "[Operation: Write] Redoes the last undone edit to the open flow and writes the file",
            json!({ "type": "object", "properties": {} }),
        ),
        def(
            "flow.set_trigger",
            "[Operation: Write] Replaces the trigger on transition at 0-based `index` ({\"Key\":\"Space\"}, {\"Timer\":2.5}, or {\"Condition\":\"handler_name\"})",
            json!({
                "type": "object",
                "properties": {
                    "index": {
                        "type": "integer",
                        "minimum": 0,
                        "description": "0-based transition index"
                    },
                    "trigger": {
                        "type": "object",
                        "description": "Trigger object: {\"Key\":\"Space\"}, {\"Timer\":2.5}, or {\"Condition\":\"handler_name\"}"
                    }
                },
                "required": ["index", "trigger"]
            }),
        ),
        def(
            "flow.wire_event",
            "[Operation: Write] Wires `OnEnter`, `OnUpdate`, or `OnExit` on `scene`, returning `{handler, file}`",
            json!({
                "type": "object",
                "properties": {
                    "scene": {
                        "type": "string",
                        "description": "Scene name"
                    },
                    "event": {
                        "type": "string",
                        "description": "Event label: OnEnter, OnUpdate, or OnExit"
                    }
                },
                "required": ["scene", "event"]
            }),
        ),
    ]
}

/// Wraps a `flow.*` tool answer into an MCP `ToolCallResult` and audit status.
#[note("flow-tool-result")]
pub fn result(
    _name: &str,
    answer: Result<serde_json::Value, String>,
) -> (crate::protocol::ToolCallResult, &'static str) {
    crate::protocol::ToolCallResult::of_answer("flow-refused", false, answer)
}
