//! MCP host tools: Action catalogue and extension capability dispatch.
//!
//! Validates preconditions, view affinity, and enabled predicates before running
//! actions, and shapes standard JSON-RPC results and audit records upon completion.

use crawrad_actions::capability::CapabilityError;
use crawrad_actions::{Action, Context, ViewAffinity};
use serde_json::{Value, json};

use crate::protocol::ToolCallResult;
use crate::run_tool::Answer;

/// Snapshotted IDE state used to determine if an action mutated document or view state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateSnapshot {
    pub revision: Option<u64>,
    pub selection: Option<Vec<crawrad_ir::NodeId>>,
    pub center_view: String,
    pub is_dirty: bool,
    /// Whether a dialog is open. An action that opens one has asked a
    /// question, and the answer must say so: "no change" there sent agents
    /// on to commands the open dialog then refused (#411).
    pub dialog_open: bool,
    /// What the status bar says.
    pub said: Option<String>,
}

impl StateSnapshot {
    /// Captures a snapshot of the current document revision, selection, view, and dirty flag.
    pub fn capture(
        doc: Option<&crawrad_doc::Doc>,
        center_view: &str,
        is_dirty: bool,
        dialog_open: bool,
    ) -> Self {
        Self {
            revision: doc.map(|d| d.revision()),
            selection: doc.map(|d| d.selection().to_vec()),
            center_view: center_view.to_string(),
            is_dirty,
            dialog_open,
            said: None,
        }
    }

    /// The same, with what the status bar says.
    pub fn saying(self, said: Option<&str>) -> Self {
        Self {
            said: said.map(str::to_string),
            ..self
        }
    }
}

/// Evaluates modal dialog state, argument schemas, and view affinity guards for a catalogue action.
pub fn check_action_preconditions(
    action: &Action,
    args: &Value,
    modal_open: bool,
    is_design_center: bool,
) -> Result<(), Answer> {
    if let Some(why) = crate::dialogs::modal_refusal(modal_open, action.label) {
        let text = format!("Action '{}' was not run: {why}.", action.id);
        return Err((
            ToolCallResult::error_text("action-disabled", text),
            "rejected",
        ));
    }

    if let Err(err_msg) = crate::tools::validate_arguments(action, args) {
        return Err((
            ToolCallResult::error_text("invalid-params", &err_msg),
            "error",
        ));
    }

    match action.view {
        needs @ ViewAffinity::Design if !is_design_center => {
            let (code, said) = crate::edit::wrong_view(needs);
            return Err((ToolCallResult::error_text(code, said), "rejected"));
        }
        needs @ ViewAffinity::Code if is_design_center => {
            let (code, said) = crate::edit::wrong_view(needs);
            return Err((ToolCallResult::error_text(code, said), "rejected"));
        }
        _ => {}
    }

    Ok(())
}

/// Evaluates whether an action is enabled in the current IDE execution context.
pub fn check_action_enabled(action: &Action, ctx: &Context<'_>) -> Result<(), Answer> {
    if !action.enabled.allows(ctx) {
        let instruction = match Some(action.enabled.need).filter(|n| !n.met(ctx)) {
            Some(n) => format!("It needs {}. {}", n.reason(), n.remedy()),
            None => "Check active selection and IDE state and resend.".to_string(),
        };
        let err = ToolCallResult::error_text(
            "action-disabled",
            format!(
                "Action '{}' is currently disabled in the IDE context: {instruction}",
                action.id
            ),
        );
        return Err((err, "rejected"));
    }
    Ok(())
}

/// The answer of a catalogue action that ran, from the state before and after it and
/// what the IDE wrote in its status bar meanwhile. The state is only that of the open
/// form: a file opened or a task that failed is told by the status bar alone.
pub fn format_action_result(
    name: &str,
    before: &StateSnapshot,
    after: &StateSnapshot,
) -> ToolCallResult {
    let said = after.said.as_deref().filter(|text| !text.trim().is_empty());
    let told = said.map_or_else(String::new, |text| format!(" The IDE says: {text}"));
    if after.dialog_open && !before.dialog_open {
        return ToolCallResult::success_json(
            json!({
                "action": name,
                "mutated": false,
                "dialog_opened": true,
                "revision": after.revision,
                "center_view": after.center_view,
            }),
            format!(
                "Action '{name}' opened a dialog, and it owns the IDE until it closes: \
                 view.get_dialog lists its controls, dialog.set_field fills one, \
                 dialog.press presses one."
            ),
        );
    }
    let mudou = before.revision != after.revision
        || before.selection != after.selection
        || before.center_view != after.center_view
        || before.is_dirty != after.is_dirty;

    if mudou {
        ToolCallResult::success_json(
            json!({
                "action": name,
                "mutated": true,
                "revision_before": before.revision,
                "revision_after": after.revision,
                "selection": after.selection,
                "center_view": after.center_view,
                "is_dirty": after.is_dirty,
                "status": said,
            }),
            format!(
                "Action '{name}' applied successfully (rev: {}).{told}",
                after.revision.unwrap_or(0)
            ),
        )
    } else {
        ToolCallResult::success_json(
            json!({
                "action": name,
                "mutated": false,
                "revision": after.revision,
                "selection": after.selection,
                "center_view": after.center_view,
                "is_dirty": after.is_dirty,
                "status": said,
            }),
            if said.is_some() {
                format!("Action '{name}' executed.{told}")
            } else {
                format!("Action '{name}' executed (no document or state change).")
            },
        )
    }
}

/// Builds the success envelope for an extension capability execution.
pub fn format_capability_result(
    cap_id: &str,
    status_msg: Option<String>,
    ext_result: Option<Value>,
    messages: &[Value],
) -> ToolCallResult {
    let mut data_map = serde_json::Map::new();
    data_map.insert("capability".to_string(), json!(cap_id));
    data_map.insert(
        "status".to_string(),
        json!(status_msg.unwrap_or_else(|| "executed".to_string())),
    );
    if let Some(res) = ext_result {
        data_map.insert("result".to_string(), res);
    }
    if !messages.is_empty() {
        data_map.insert("messages".to_string(), json!(messages));
    }

    ToolCallResult::success_json(
        Value::Object(data_map),
        format!("Capability '{cap_id}' executed successfully."),
    )
}

/// Converts a [`CapabilityError`] to the corresponding standard MCP error result.
pub fn format_capability_error(cap_err: CapabilityError) -> ToolCallResult {
    match cap_err {
        CapabilityError::ViewMismatch { required, .. } => {
            let (code, msg) = crate::edit::wrong_view(required);
            ToolCallResult::error_text(code, msg)
        }
        CapabilityError::MissingParameter {
            param,
            capability_id,
        } => ToolCallResult::error_text(
            "invalid-params",
            format!("Missing required parameter '{param}' for capability '{capability_id}'"),
        ),
        CapabilityError::Disabled(id) => ToolCallResult::error_text(
            "action-disabled",
            format!("Capability '{id}' is currently disabled in the IDE context."),
        ),
        other => ToolCallResult::error_text("execution-failed", other.to_string()),
    }
}

/// Validates arguments and existence of an action for the designer runner.
pub fn check_designer_action(name: &str, args: &Value) -> Result<Action, String> {
    let action = crawrad_actions::catalogue()
        .into_iter()
        .find(|a| a.id == name)
        .ok_or_else(|| format!("Unknown action: '{name}'"))?;
    if let Err(err_msg) = crate::tools::validate_arguments(&action, args) {
        return Err(format!("Invalid arguments for '{name}': {err_msg}"));
    }
    Ok(action)
}

/// Runs a designer action, verifying enabled predicates and status results.
pub fn run_designer_action(
    action: &Action,
    ctx: &Context<'_>,
) -> Result<crawrad_actions::Effect, String> {
    if !action.enabled.allows(ctx) {
        return Err(format!(
            "Action '{}' is currently disabled in the IDE context.",
            action.id
        ));
    }
    let effect = (action.execute)(ctx);
    if let Some(status) = &effect.status
        && effect.transaction.is_none()
        && effect.selection.is_none()
        && effect.file.is_none()
    {
        return Err(status.clone());
    }
    Ok(effect)
}

/// Prepares catalogue action execution by evaluating preconditions, enabled predicates,
/// and capturing the initial snapshot.
pub fn plan_action_execution(
    action: &Action,
    args: &Value,
    modal_open: bool,
    is_design: bool,
    ctx: &Context<'_>,
) -> Result<(crawrad_actions::Effect, StateSnapshot), Answer> {
    check_action_preconditions(action, args, modal_open, is_design)?;
    check_action_enabled(action, ctx)?;
    let snap_antes = StateSnapshot::capture(
        ctx.doc,
        if is_design { "design" } else { "code" },
        ctx.editor_dirty,
        modal_open,
    );
    let effect = (action.execute)(ctx);
    Ok((effect, snap_antes))
}

/// The answer of an action that was let run: what changed, or why the IDE refused it.
pub fn answered(
    name: &str,
    ran: Result<(), String>,
    before: &StateSnapshot,
    after: &StateSnapshot,
) -> Answer {
    match ran {
        Ok(()) => (format_action_result(name, before, after), "applied"),
        Err(why) => (ToolCallResult::error_text("effect-error", why), "error"),
    }
}

/// Formats the result or failure of applying an action effect.
pub fn finish_action_execution(
    name: &str,
    snap_antes: &StateSnapshot,
    applied: Result<(), String>,
    doc: Option<&crawrad_doc::Doc>,
    center_view: &str,
    is_dirty: bool,
) -> Answer {
    match applied {
        Ok(()) => {
            let snap_depois = StateSnapshot::capture(doc, center_view, is_dirty, false);
            (
                format_action_result(name, snap_antes, &snap_depois),
                "applied",
            )
        }
        Err(e) => (ToolCallResult::error_text("effect-error", e), "error"),
    }
}

/// Formats the success response for capability dispatch execution from raw messages.
pub fn finish_capability_messages(
    cap_id: &str,
    status_msg: Option<String>,
    ext_result: Option<Value>,
    msgs: &[(impl std::fmt::Debug, String)],
) -> Answer {
    let json_msgs: Vec<Value> = msgs
        .iter()
        .map(|(lvl, msg)| json!({ "level": format!("{lvl:?}"), "message": msg }))
        .collect();
    (
        format_capability_result(cap_id, status_msg, ext_result, &json_msgs),
        "applied",
    )
}

#[cfg(test)]
#[path = "test/action_tool/test.rs"]
mod action_tool_test;
