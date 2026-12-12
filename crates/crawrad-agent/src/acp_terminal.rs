//! **The agent's terminal requests, answered** (#258): ACP v1
//! `terminal/create`, `terminal/output`, `terminal/wait_for_exit`,
//! `terminal/kill`, `terminal/release`.
//!
//! Pure on the protocol side: a method and its params in, the JSON-RPC
//! result or error out -- testable without an agent running. The one
//! answer that waits (`wait_for_exit`) is handed back as [`Answer::Wait`]
//! for the reader to wait on another thread: blocking the reader would
//! stop every other message from the agent.

use std::path::Path;

use crawrad_terminal::agent::{AgentTerminals, Exit};
use serde_json::{Value, json};

/// What to send back.
#[derive(Debug, PartialEq)]
pub enum Answer {
    /// The result, or a JSON-RPC error (code, message).
    Now(Result<Value, (i64, String)>),
    /// Wait for this terminal to exit, then answer [`exit_result`].
    Wait(String),
}

/// An exit as the protocol writes it.
pub fn exit_result(exit: &Exit) -> Value {
    json!({ "exitCode": exit.code, "signal": exit.signal })
}

fn bad(message: impl Into<String>) -> Answer {
    Answer::Now(Err((-32602, message.into())))
}

/// Answers a `terminal/*` request; `None` for any other method.
///
/// `cwd` is the session's folder: a command runs inside it or not at all.
/// `allowed` is the person's setting for the agent's own tools: off, the
/// agent is told so in words instead of left waiting.
pub fn answer(
    method: &str,
    params: &Value,
    terms: &AgentTerminals,
    cwd: Option<&Path>,
    allowed: bool,
) -> Option<Answer> {
    let id = params.get("terminalId").and_then(Value::as_str);
    let unknown = || bad(format!("no terminal `{}`", id.unwrap_or("")));
    Some(match method {
        "terminal/create" => create(params, terms, cwd, allowed),
        "terminal/output" => match id.and_then(|id| terms.output(id)) {
            Some((output, truncated, exit)) => Answer::Now(Ok(json!({
                "output": output,
                "truncated": truncated,
                "exitStatus": exit.as_ref().map(exit_result),
            }))),
            None => unknown(),
        },
        "terminal/wait_for_exit" => match id.filter(|id| terms.output(id).is_some()) {
            Some(id) => Answer::Wait(id.to_string()),
            None => unknown(),
        },
        "terminal/kill" => match id.is_some_and(|id| terms.kill(id)) {
            true => Answer::Now(Ok(json!({}))),
            false => unknown(),
        },
        "terminal/release" => match id.is_some_and(|id| terms.output(id).is_some()) {
            true => {
                terms.release(id.unwrap_or(""));
                Answer::Now(Ok(json!({})))
            }
            false => unknown(),
        },
        _ => return None,
    })
}

/// **A terminal an agent reports instead of asking for** (#258): Claude's
/// adapter runs its own Bash and, to a client that declares
/// `_meta.terminal_output`, sends it in a tool call's `_meta` --
/// `terminal_info` opens it, `terminal_output` (or `_delta`, appended)
/// carries what it wrote, `terminal_exit` how it ended. Each becomes a row
/// of the Terminal tab, so what the agent runs is seen there too.
pub fn on_update(update: &Value, terms: &AgentTerminals) {
    // the command line can come on an update that no longer carries the
    // terminal's `_meta`: the tool call's id is the terminal's
    if let (Some(command), Some(id)) = (
        update.pointer("/rawInput/command").and_then(Value::as_str),
        update.get("toolCallId").and_then(Value::as_str),
    ) {
        terms.display_command(id, command);
    }
    let Some(meta) = update.get("_meta") else {
        return;
    };
    let id_of = |v: &Value| {
        v.get("terminal_id")
            .and_then(Value::as_str)
            .map(str::to_string)
    };
    let input = update.pointer("/rawInput/command").and_then(Value::as_str);
    if let Some(id) = meta.get("terminal_info").and_then(id_of) {
        let title = update.get("title").and_then(Value::as_str);
        terms.display(&id, input.or(title).unwrap_or("command"));
        // the command line often comes in a LATER update than the opening
        // one, which names only the tool ("Terminal"): it wins when it does
        if let Some(command) = input {
            terms.display_command(&id, command);
        }
    }
    for (key, append) in [("terminal_output", false), ("terminal_output_delta", true)] {
        if let Some(out) = meta.get(key)
            && let (Some(id), Some(data)) = (id_of(out), out.get("data").and_then(Value::as_str))
        {
            terms.display_output(&id, data, append);
        }
    }
    if let Some(exit) = meta.get("terminal_exit")
        && let Some(id) = id_of(exit)
    {
        let code = exit
            .get("exit_code")
            .and_then(Value::as_i64)
            .map(|c| c as i32);
        let signal = exit
            .get("signal")
            .and_then(Value::as_str)
            .map(str::to_string);
        terms.display_exit(&id, code, signal);
    }
}

fn create(params: &Value, terms: &AgentTerminals, cwd: Option<&Path>, allowed: bool) -> Answer {
    if !allowed {
        return Answer::Now(Err((
            -32000,
            "running commands is turned off for this agent (Options > ACP: the agent's own tools)"
                .into(),
        )));
    }
    let Some(command) = params.get("command").and_then(Value::as_str) else {
        return bad("`command` is required");
    };
    let strings = |v: Option<&Value>| -> Vec<String> {
        let items = v.and_then(Value::as_array).into_iter().flatten();
        items
            .filter_map(|s| s.as_str().map(str::to_string))
            .collect()
    };
    let args = strings(params.get("args"));
    let env: Vec<(String, String)> = params
        .get("env")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|e| {
            Some((
                e.get("name")?.as_str()?.to_string(),
                e.get("value")?.as_str()?.to_string(),
            ))
        })
        .collect();
    let dir = params.get("cwd").and_then(Value::as_str);
    if let (Some(dir), Some(root)) = (dir, cwd)
        && !crate::client::is_path_within_dir(Path::new(dir), root)
    {
        return bad(format!("`{dir}` is outside the session's folder"));
    }
    let dir = dir
        .map(str::to_string)
        .or_else(|| cwd.map(|c| c.display().to_string()));
    let limit = params
        .get("outputByteLimit")
        .and_then(Value::as_u64)
        .map(|n| n as usize);
    match terms.create(command, &args, dir.as_deref(), &env, limit) {
        Ok(id) => Answer::Now(Ok(json!({ "terminalId": id }))),
        Err(why) => Answer::Now(Err((-32000, why))),
    }
}

#[cfg(test)]
#[path = "test/acp_terminal/test.rs"]
mod tests;
