//! The Android Run tools' catalogue entries (#157).
//!
//! What they do lives in `crawrad_host::android_tool`; this crate only says
//! what each one takes and how its answer is enveloped.

use serde_json::json;

use crate::protocol::ToolDefinition;

/// Returns the MCP tool definitions for `android.*` operations in catalogue order.
///
/// # Examples
///
/// ```rust
/// use crawrad_mcp::android_tool::definitions;
///
/// let defs = definitions();
/// assert_eq!(defs.len(), 8);
/// assert_eq!(defs[0].name, "android.setup");
/// ```
pub fn definitions() -> Vec<ToolDefinition> {
    let def = ToolDefinition::new;
    vec![
        def(
            "android.setup",
            "[Operation: Read] Checks Android prerequisites on this machine (Rust targets, cargo-makepad, Android SDK/NDK/Java 17, and optional emulator) and returns their installation status and sizes",
            json!({ "type": "object", "properties": {} }),
        ),
        def(
            "android.devices",
            "[Operation: Read] Lists connected Android devices and running emulators (`devices`) along with configured AVD names (`avds`)",
            json!({ "type": "object", "properties": {} }),
        ),
        def(
            "android.select",
            "[Operation: Write] Remembers the Android device `serial` for subsequent runs in this session",
            json!({
                "type": "object",
                "properties": {
                    "serial": {
                        "type": "string",
                        "description": "adb device serial to select"
                    }
                },
                "required": ["serial"]
            }),
        ),
        def(
            "android.start_emulator",
            "[Operation: Write] Launches a configured Android emulator AVD in the background; call android.devices to list known AVDs",
            json!({
                "type": "object",
                "properties": {
                    "avd": {
                        "type": "string",
                        "description": "Name of the AVD to launch"
                    }
                },
                "required": ["avd"]
            }),
        ),
        def(
            "android.run",
            "[Operation: Write] Packages, installs, and launches the open Mobile project on an Android device or emulator; picks the single ready device when `serial` is omitted",
            json!({
                "type": "object",
                "properties": {
                    "serial": {
                        "type": "string",
                        "description": "Optional adb device serial when multiple devices are connected"
                    }
                }
            }),
        ),
        def(
            "android.stop",
            "[Operation: Write] Stops the currently running Android app on the device and ends log streaming",
            json!({ "type": "object", "properties": {} }),
        ),
        def(
            "android.log",
            "[Operation: Read] Returns whether the Android app is running and the last `lines` (default 200) of its device log",
            json!({
                "type": "object",
                "properties": {
                    "lines": {
                        "type": "integer",
                        "minimum": 1,
                        "description": "Maximum number of trailing log lines to return (default: 200)"
                    }
                }
            }),
        ),
        def(
            "android.clear_log",
            "[Operation: Write] Clears the in-memory Android device log buffer",
            json!({ "type": "object", "properties": {} }),
        ),
    ]
}

/// Wraps an `android.*` tool answer into an MCP `ToolCallResult` and audit status.
///
/// # Examples
///
/// ```rust
/// use crawrad_mcp::android_tool::result;
/// use serde_json::json;
///
/// let (_res, status) = result("android.setup", Ok(json!({ "items": [] })));
/// assert_eq!(status, "applied");
/// ```
pub fn result(
    name: &str,
    answer: Result<serde_json::Value, String>,
) -> (crate::protocol::ToolCallResult, &'static str) {
    let read = matches!(name, "android.setup" | "android.devices" | "android.log");
    crate::protocol::ToolCallResult::of_answer("android-refused", read, answer)
}
