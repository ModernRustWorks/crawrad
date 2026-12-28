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
            "flow.open_scene",
            "[Operation: Write] Shows what is in `scene` on the canvas, in the place of the flow; with no `scene`, goes back to the flow",
            json!({
                "type": "object",
                "properties": {
                    "scene": { "type": "string", "description": "Scene name; absent goes back to the flow" }
                }
            }),
        ),
        def(
            "flow.add_entity",
            "[Operation: Write] Puts a piece in `scene`, in front of the others: `kind` is box or text, places are pixels of the 800x600 field",
            json!({
                "type": "object",
                "properties": piece_properties(json!({
                    "kind": { "type": "string", "enum": ["box", "text"], "description": "What the piece is" },
                    "name": { "type": "string", "description": "snake_case name; box1, box2 or text1, ... when absent" }
                })),
                "required": ["scene", "kind"]
            }),
        ),
        def(
            "flow.set_entity",
            "[Operation: Write] Changes only what is given of the piece `name` in `scene`; a new name is followed by its collisions",
            json!({
                "type": "object",
                "properties": piece_properties(json!({
                    "name": { "type": "string", "description": "The piece to change" },
                    "new_name": { "type": "string", "description": "New snake_case name" },
                    "place": { "type": "integer", "minimum": 0, "description": "Place in the drawing order: 0 is behind everything" }
                })),
                "required": ["scene", "name"]
            }),
        ),
        def(
            "flow.remove_entity",
            "[Operation: Write] Takes the piece `name` out of `scene`, with the collisions that name it",
            json!({
                "type": "object",
                "properties": {
                    "scene": { "type": "string", "description": "Scene name" },
                    "name": { "type": "string", "description": "The piece to remove" }
                },
                "required": ["scene", "name"]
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
            "[Operation: Write] Makes the handler of an event of `scene`, returning `{handler, file}`",
            json!({
                "type": "object",
                "properties": {
                    "scene": {
                        "type": "string",
                        "description": "Scene name"
                    },
                    "event": {
                        "type": "string",
                        "description": "OnEnter, OnUpdate, OnExit, a key as `Key Left`, or two pieces as `player hits coin`"
                    }
                },
                "required": ["scene", "event"]
            }),
        ),
        def(
            "flow.unwire_event",
            "[Operation: Write] Takes the handler off an event of `scene`; its function stays in the code",
            json!({
                "type": "object",
                "properties": {
                    "scene": { "type": "string", "description": "Scene name" },
                    "event": { "type": "string", "description": "The event, as `view.get_flow` labels it" }
                },
                "required": ["scene", "event"]
            }),
        ),
    ]
}

/// What both tools of a piece take, and `more` that only one of them does.
fn piece_properties(mut more: serde_json::Value) -> serde_json::Value {
    let number = |says: &str| json!({ "type": "number", "description": says });
    more["scene"] = json!({ "type": "string", "description": "Scene name" });
    more["x"] = number("Left edge");
    more["y"] = number("Top edge");
    more["w"] = number("Width, above zero");
    more["h"] = number("Height, above zero");
    more["color"] = json!({ "type": "string", "description": "#rrggbb or #rrggbbaa" });
    more["text"] = json!({ "type": "string", "description": "What a text says" });
    more["size"] = number("Height of the letters of a text");
    more["collides"] = json!({ "type": "boolean", "description": "Whether it can be hit" });
    more
}

/// Wraps a `flow.*` tool answer into an MCP `ToolCallResult` and audit status.
#[note("flow-tool-result")]
pub fn result(
    _name: &str,
    answer: Result<serde_json::Value, String>,
) -> (crate::protocol::ToolCallResult, &'static str) {
    crate::protocol::ToolCallResult::of_answer("flow-refused", false, answer)
}
