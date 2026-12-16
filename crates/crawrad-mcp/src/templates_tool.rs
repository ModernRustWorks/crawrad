//! The Custom Templates tools' catalogue entries (#160).
//!
//! What they do lives in `crawrad_host::templates_tool`; this crate only says
//! what each one takes and how its answer is enveloped.

use serde_json::json;

use crate::protocol::ToolDefinition;

/// The catalogue entries, in the order the host lists its tools.
pub fn definitions() -> Vec<ToolDefinition> {
    let def = ToolDefinition::new;
    vec![
        def(
            "templates.list",
            "[Operation: Read] Lists user-installed cargo-generate templates and their placeholder questions (#160): each with `id`, `name`, `category`, `description`, `source` and `questions` (`name`, `prompt`, `kind`, `choices`, `default`)",
            json!({ "type": "object", "properties": {} }),
        ),
        def(
            "templates.install",
            "[Operation: Write] Installs a cargo-generate template from a Git URL (`http://`, `https://`, `git@`, `ssh://`, `file://`) or local folder into the user's template store (#160)",
            json!({
                "type": "object",
                "properties": {
                    "source": {
                        "type": "string",
                        "description": "Git URL or local folder path of the template"
                    },
                    "id": {
                        "type": "string",
                        "description": "Optional template id override"
                    }
                },
                "required": ["source"]
            }),
        ),
        def(
            "templates.remove",
            "[Operation: Write] Removes an installed template by `id` from the user's template store (#160)",
            json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "The template id from templates.list"
                    }
                },
                "required": ["id"]
            }),
        ),
        def(
            "templates.create",
            "[Operation: Write] Creates a new project on disk from an installed template `id` with optional placeholder `answers` (#160). Writes the project only; call project.open to open it in the IDE",
            json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "The template id from templates.list"
                    },
                    "name": {
                        "type": "string",
                        "description": "New project name (folder created under `folder`)"
                    },
                    "folder": {
                        "type": "string",
                        "description": "Parent folder where the project directory will be created"
                    },
                    "answers": {
                        "type": "object",
                        "description": "Optional map of placeholder name to answer value"
                    }
                },
                "required": ["id", "name", "folder"]
            }),
        ),
        def(
            "templates.project_values",
            "[Operation: Read] Lists placeholder candidate values extracted from the open project (project name, form titles, authors, SQLite files)",
            json!({ "type": "object", "properties": {} }),
        ),
        def(
            "templates.save_project",
            "[Operation: Write] Saves the open project as a reusable cargo-generate template in the user's template store",
            json!({
                "type": "object",
                "properties": {
                    "name": {
                        "type": "string",
                        "description": "Display name of the new template"
                    },
                    "category": {
                        "type": "string",
                        "description": "Template category (e.g. Desktop, Console)"
                    },
                    "description": {
                        "type": "string",
                        "description": "Short template description"
                    },
                    "values": {
                        "type": "array",
                        "description": "Values to parameterize as placeholders",
                        "items": {
                            "type": "object",
                            "properties": {
                                "value": { "type": "string" },
                                "placeholder": { "type": "string" },
                                "prompt": { "type": "string" }
                            },
                            "required": ["value", "placeholder", "prompt"]
                        }
                    }
                },
                "required": ["name"]
            }),
        ),
        def(
            "templates.gallery",
            "[Operation: Read] Lists templates in the public CrawRAD gallery (#160). Reads the local cache when present, or clones the gallery over the network when `refresh` is true or nothing is cached",
            json!({
                "type": "object",
                "properties": {
                    "refresh": {
                        "type": "boolean",
                        "description": "When true, clones the gallery over the network to refresh the local cache"
                    }
                }
            }),
        ),
        def(
            "templates.install_from_gallery",
            "[Operation: Write] Installs a template by `id` from the public CrawRAD gallery into the user's template store (#160). Refreshes the gallery cache over the network first if nothing is cached",
            json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "The template id from templates.gallery"
                    }
                },
                "required": ["id"]
            }),
        ),
    ]
}

/// The answer envelope and the audit's word for it.
pub fn result(
    name: &str,
    answer: Result<serde_json::Value, String>,
) -> (crate::protocol::ToolCallResult, &'static str) {
    use crate::protocol::ToolCallResult;
    match answer {
        Err(why) => (
            ToolCallResult::error_text("templates-refused", why),
            "error",
        ),
        Ok(data)
            if matches!(
                name,
                "templates.list" | "templates.gallery" | "templates.project_values"
            ) =>
        {
            (ToolCallResult::success_read_json(data), "applied")
        }
        Ok(data) => {
            let said = data["said"].as_str().unwrap_or("done").to_string();
            (ToolCallResult::success_json(data, said), "applied")
        }
    }
}
