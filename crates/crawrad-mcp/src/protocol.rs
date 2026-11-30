//! JSON-RPC 2.0 and MCP protocol data structures.

use crawrad_note::note;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[note("protocol-protocol-version")]
pub const PROTOCOL_VERSION: &str = "2024-11-05";

#[note("protocol-tools-version")]
pub const TOOLS_VERSION: &str = "1.0.0";

#[note("protocol-jsonrpcrequest")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    #[serde(default)]
    pub id: Option<Value>,
    pub method: String,
    #[serde(default)]
    pub params: Option<Value>,
}

#[note("protocol-jsonrpcresponse")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

impl JsonRpcResponse {
    pub fn success(id: Value, result: Value) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(result),
            error: None,
        }
    }

    pub fn error(id: Value, code: i64, message: impl Into<String>, data: Option<Value>) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(JsonRpcError {
                code,
                message: message.into(),
                data,
            }),
        }
    }
}

/// Parses raw JSON-RPC request text, returning either the parsed request or an error response JSON.
pub fn parse_raw_request(trimmed: &str) -> Result<JsonRpcRequest, String> {
    serde_json::from_str(trimmed).map_err(|e| {
        let resp = JsonRpcResponse::error(Value::Null, -32700, format!("Parse error: {e}"), None);
        serde_json::to_string(&resp).unwrap_or_default()
    })
}

/// Checks the pending diff review guard when a save tool is called.
pub fn check_pending_review_save_guard(
    disable_gate: bool,
    name: &str,
    has_pending_review: bool,
) -> Result<(), crate::run_tool::Answer> {
    if !disable_gate && crate::tools::is_save_tool(name) && has_pending_review {
        let said = "Cannot save while a diff review is pending. Accept or reject the diff first.";
        return Err((
            ToolCallResult::error_text("pending-diff-review", said),
            "rejected",
        ));
    }
    Ok(())
}

fn family_purpose(family: &str) -> &'static str {
    match family {
        "acp" => "Agent Client Protocol integration and external assistant connections.",
        "action" => "Action list management and action trigger execution.",
        "ai" => "AI assistant configuration, context management, and completions.",
        "align" => "Visual component alignment and distribution in the form designer.",
        "binding" => "Data binding and dataset connections for visual controls.",
        "build" => "Project compilation, syntax checking, and build diagnostics.",
        "chat" => "Chat sessions, messaging, and prompt interactions.",
        "code" => "Safe source code reading with content hash and verified atomic editing.",
        "collection" => "Component collection item editing and management.",
        "component" => "Form component manipulation, palette insertion, and deletion.",
        "debug" => "Debugging sessions, breakpoints, stepping, and execution inspection.",
        "designer" => "Visual form designer operations, selection, and widget manipulation.",
        "dialog" => "System dialogs and modal prompt interactions.",
        "edit" => "Buffer editing operations including undo, redo, and clipboard.",
        "editor" => "Code editor navigation, bookmarks, folding, and buffer controls.",
        "event" => "Component event handler inspection and navigation.",
        "explorer" => "Project tree and file explorer navigation.",
        "file" => "File operations, opening, saving, closing, and tab management.",
        "form" => "Form file operations and form creation.",
        "help" => "IDE documentation and help resources.",
        "ide" => "Global IDE actions and command invocation.",
        "inspector" => "Object Inspector property and event editing.",
        "layout" => "Visual layout anchors, docking, and spatial positioning.",
        "lsp" => "Language Server Protocol queries (definition, hover, references).",
        "order" => "Component visual z-order, tab order, and hierarchy.",
        "page" => "Multi-page container and notebook tab navigation.",
        "project" => "Project lifecycle, configuration, units, and execution.",
        "review" => "Code diff inspection and pending change review guards.",
        "run" => "Process runner and external command execution.",
        "strings" => "String list and text collection property editing.",
        "tools" => "IDE external tools and utility execution.",
        "view" => "View toggling, layout switching, and panel visibility.",
        _ => "Tools and operations for this family.",
    }
}

fn format_tool_entry(tool: &ToolDefinition) -> String {
    let desc = tool.description.replace(['\r', '\n'], " ");
    let mut params_str = String::new();
    if let Some(props) = tool
        .input_schema
        .get("properties")
        .and_then(|p| p.as_object())
        .filter(|props| !props.is_empty())
    {
        let required: std::collections::HashSet<&str> = tool
            .input_schema
            .get("required")
            .and_then(|r| r.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str()).collect())
            .unwrap_or_default();
        let mut keys: Vec<&String> = props.keys().collect();
        keys.sort();
        let param_parts: Vec<String> = keys
            .into_iter()
            .map(|k| {
                if required.contains(k.as_str()) {
                    format!("{k} [required]")
                } else {
                    k.clone()
                }
            })
            .collect();
        params_str = format!(" ({})", param_parts.join(", "));
    }
    format!("- {}{}: {}", tool.name, params_str, desc)
}

/// Builds the expert briefing for MCP clients, dynamically rendered from the tool catalogue.
pub fn server_instructions() -> String {
    let tools = crate::tools::build_tools_list();
    let count = tools.len();

    let mut families: std::collections::BTreeMap<String, Vec<&ToolDefinition>> =
        std::collections::BTreeMap::new();
    for tool in &tools {
        let prefix = tool.name.split('.').next().unwrap_or("general").to_string();
        families.entry(prefix).or_default().push(tool);
    }
    let family_count = families.len();

    let mut out = String::with_capacity(32 * 1024);

    // 1. Opening paragraph
    out.push_str("# CrawRAD IDE MCP Expert Briefing\n\n");
    out.push_str(&format!(
        "This MCP server drives a running classic RAD IDE featuring both a visual Form Designer and a code editor. As an agent controlling this IDE over MCP, you are provided with this complete briefing of the entire tool surface upon connection. You are expected to know these tools rather than discover them on the fly. This server exposes {count} tools across {family_count} families.\n\n"
    ));

    // 2. Non-negotiable rules
    out.push_str("## Non-Negotiable Operational Rules\n\n");
    out.push_str("- View affinity: The IDE operates in distinct view modes. Code tools require the code editor view, while form and designer tools require the Form Designer view. If the IDE is in the other view, call `ide.run_action` with `id: \"view.toggle_code\"` (the F12 action) to switch views before invoking the tool.\n");
    out.push_str("- Safe edits: Modifying code via `code.edit` strictly requires a matching `base_hash` obtained from a prior `code.read` on the target file buffer to guarantee synchronization and prevent clobbering concurrent changes.\n");
    out.push_str("- Run vs build: Prefer `project.run` over `run.start`. `project.run` generates source code from form definitions through the project's own generator, builds the project, and launches it (the path taken by the Run button). In contrast, `run.start` merely invokes `cargo run` directly and bypasses form code generation.\n\n");

    // 3. Tools grouped by family
    out.push_str("## Tool Catalogue by Family\n\n");
    for (family, mut list) in families {
        list.sort_by_key(|t| &t.name);
        let purpose = family_purpose(&family);
        out.push_str(&format!(
            "### {family} ({} tools)\nPurpose: {purpose}\n",
            list.len()
        ));
        for tool in list {
            out.push_str(&format_tool_entry(tool));
            out.push('\n');
        }
        out.push('\n');
    }

    // 4. Recovery from wrong-view rejection
    out.push_str("## Error Recovery\n\n");
    out.push_str("When a tool is invoked in the wrong IDE view, the server returns an error response with error code `wrong-view-code` (if a form or designer tool was called while the code editor is active) or `wrong-view-design` (if a code tool was called while the form designer is active), stating that the required view is not active.\n");
    out.push_str("To recover from a wrong-view rejection:\n");
    out.push_str("1. Call `ide.run_action` with `id: \"view.toggle_code\"` (the F12 action) to switch to the required view.\n");
    out.push_str("2. Resend the original tool call once the view switch has completed.\n");

    out
}

#[note("protocol-initialize-result")]
pub fn initialize_result() -> Value {
    serde_json::json!({
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": { "name": "crawrad-ide", "version": "0.1.0" },
        "instructions": server_instructions()
    })
}

/// Dispatches generic JSON-RPC methods (initialize, notifications/initialized, and unknown methods).
pub fn dispatch_generic(
    method: &str,
    _params: &Value,
    id: Value,
) -> (JsonRpcResponse, &'static str) {
    match method {
        "initialize" => (JsonRpcResponse::success(id, initialize_result()), "applied"),
        "notifications/initialized" => (
            JsonRpcResponse::success(id, serde_json::json!({})),
            "applied",
        ),
        _ => (
            JsonRpcResponse::error(id, -32601, format!("Method not found: '{method}'"), None),
            "error",
        ),
    }
}

#[note("protocol-jsonrpcerror")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcError {
    pub code: i64,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

#[note("protocol-tooldefinition")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    #[serde(rename = "inputSchema")]
    pub input_schema: Value,
}

#[note("protocol-toolcontent")]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ToolContent {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(rename = "image")]
    Image {
        data: String,
        #[serde(rename = "mimeType")]
        mime_type: String,
    },
}

#[note("protocol-toolcallresult")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallResult {
    pub content: Vec<ToolContent>,
    #[serde(rename = "isError", skip_serializing_if = "std::ops::Not::not")]
    pub is_error: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl ToolCallResult {
    pub fn success_text(text: impl Into<String>) -> Self {
        Self {
            content: vec![ToolContent::Text { text: text.into() }],
            is_error: false,
            data: None,
        }
    }

    pub fn success_json(data: Value, text: impl Into<String>) -> Self {
        Self {
            content: vec![ToolContent::Text { text: text.into() }],
            is_error: false,
            data: Some(data),
        }
    }

    #[note("protocol-toolcallresult-success-image")]
    pub fn success_image(
        png_base64: impl Into<String>,
        data: Value,
        text: impl Into<String>,
    ) -> Self {
        Self {
            content: vec![
                ToolContent::Image {
                    data: png_base64.into(),
                    mime_type: "image/png".to_string(),
                },
                ToolContent::Text { text: text.into() },
            ],
            is_error: false,
            data: Some(data),
        }
    }

    pub fn error_text(code: impl Into<String>, message: impl Into<String>) -> Self {
        let code = code.into();
        let message = message.into();
        let text = format!("[{code}] {message}");
        let data = serde_json::json!({
            "code": code,
            "message": message,
        });
        Self {
            content: vec![ToolContent::Text { text }],
            is_error: true,
            data: Some(data),
        }
    }
}
