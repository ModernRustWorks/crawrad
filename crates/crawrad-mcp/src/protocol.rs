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

/// Builds the expert briefing for MCP clients.
pub fn server_instructions() -> String {
    let manual_path = crate::manual::manual_file_path();
    format!(
        "# CrawRAD IDE MCP Expert Briefing\n\n\
        This MCP server drives a running classic RAD IDE featuring both a visual Form Designer \
        and a code editor.\n\n\
        ## Start Here — Read This Server's Skill First\n\n\
        Call `skills.list` and `skills.read` first to become expert in this server before issuing \
        operational tool calls. Call `skills.list` to inspect metadata for `{skill_name}`, then \
        call `skills.read` with `name: \"{skill_name}\"` for the operating rules and \
        `file: \"{tools_ref}\"` for the full supporting tool catalogue.\n\n\
        ## Non-Negotiable Operational Rules\n\n\
        - View affinity & recovery: Code tools require the code editor view, while form and \
        designer tools require the Form Designer view. If invoked in the other view, the server \
        returns error code `wrong-view-code` or `wrong-view-design`. To recover, call `ide.run_action` \
        with `id: \"view.toggle_code\"` (the F12 action) to toggle the view, then resend the tool call.\n\
        - Project execution: Prefer `project.run` over `run.start`. `project.run` generates the \
        form code through the project's own generator, builds the project, and launches it (the path \
        taken by the Run button). In contrast, `run.start` merely invokes `cargo run` directly and \
        skips form code generation.\n\
        - Safe edits and diff review: An edit is PROPOSED and waits in the editor as a pending diff \
        review; call `review.accept` to land the changes.\n\n\
        ## On-Disk Manual Fallback\n\n\
        For clients with no tool support, the full tool catalogue and parameter schemas are also \
        written to disk at:\n\
        {manual}\n",
        skill_name = crate::manual::SERVER_SKILL_NAME,
        tools_ref = crate::manual::SERVER_SKILL_TOOLS_REF,
        manual = manual_path.display()
    )
}

#[note("protocol-initialize-result")]
pub fn initialize_result() -> Value {
    let _ = crate::manual::ensure_server_skill_written();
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

impl ToolDefinition {
    /// One catalogue entry: the tool's name, what it does, and what it takes.
    pub fn new(name: &str, description: &str, input_schema: Value) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            input_schema,
        }
    }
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
    /// The envelope every host-backed tool family answers with (`scm.*`,
    /// `templates.*`, `android.*`): a refusal under `refused`, a read tool's
    /// JSON as its text, and a write tool's `said` line as its text.
    ///
    /// Returns the result and the audit's word for it.
    pub fn of_answer(
        refused: &str,
        read: bool,
        answer: Result<Value, String>,
    ) -> (Self, &'static str) {
        match answer {
            Err(why) => (Self::error_text(refused, why), "error"),
            Ok(data) if read => (Self::success_read_json(data), "applied"),
            Ok(data) => {
                let said = data["said"].as_str().unwrap_or("done").to_string();
                (Self::success_json(data, said), "applied")
            }
        }
    }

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

    /// Builds a successful read-tool result whose MCP `content` carries the
    /// structured JSON payload so standard MCP clients can parse it directly,
    /// while preserving `data` for in-process callers.
    pub fn success_read_json(data: Value) -> Self {
        let text = data.to_string();
        Self {
            content: vec![ToolContent::Text { text }],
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
