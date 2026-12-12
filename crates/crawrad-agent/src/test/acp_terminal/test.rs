//! The agent's terminal requests, answered as ACP v1 defines them.
use super::*;
use crawrad_terminal::agent::AgentTerminals;

fn sum() -> Value {
    match cfg!(windows) {
        true => json!({ "sessionId": "s", "command": "cmd", "args": ["/c", "set /a 20+3"] }),
        false => json!({ "sessionId": "s", "command": "sh", "args": ["-c", "echo $((20+3))"] }),
    }
}

fn now(a: Option<Answer>) -> Result<Value, (i64, String)> {
    match a.expect("a terminal method") {
        Answer::Now(r) => r,
        Answer::Wait(id) => panic!("waits on {id}"),
    }
}

/// **The whole round, as an agent drives it**: create answers an id at
/// once, wait_for_exit is handed to a thread, output reads what the shell
/// COMPUTED with `exitStatus`, release ends the id.
#[test]
fn create_wait_output_release() {
    let terms = AgentTerminals::isolated();
    let made = now(answer("terminal/create", &sum(), &terms, None, true)).expect("created");
    let id = made["terminalId"]
        .as_str()
        .expect("a terminalId")
        .to_string();
    let ask = json!({ "sessionId": "s", "terminalId": id });

    let wait = answer("terminal/wait_for_exit", &ask, &terms, None, true);
    assert_eq!(
        wait,
        Some(Answer::Wait(id.clone())),
        "the reader must not block"
    );
    let exit = terms.wait_for_exit(&id).expect("exits");
    assert_eq!(exit_result(&exit), json!({ "exitCode": 0, "signal": null }));
    std::thread::sleep(std::time::Duration::from_millis(200));

    let out = now(answer("terminal/output", &ask, &terms, None, true)).expect("output");
    assert_eq!(out["output"].as_str().unwrap().trim(), "23");
    assert_eq!(out["truncated"], json!(false));
    assert_eq!(out["exitStatus"]["exitCode"], json!(0));

    assert_eq!(
        now(answer("terminal/release", &ask, &terms, None, true)),
        Ok(json!({}))
    );
    let gone = now(answer("terminal/output", &ask, &terms, None, true));
    assert_eq!(gone.unwrap_err().0, -32602, "a released id answers no more");
    assert!(
        answer("session/prompt", &ask, &terms, None, true).is_none(),
        "not a terminal method"
    );
}

/// **The person's setting holds, and the session's folder too**: with the
/// agent's own tools off, create is refused IN WORDS; a cwd outside the
/// session's folder is refused before anything runs.
#[test]
fn create_is_refused_when_off_or_outside_the_session() {
    let terms = AgentTerminals::isolated();
    let off = now(answer("terminal/create", &sum(), &terms, None, false)).unwrap_err();
    assert!(off.1.contains("turned off"), "{}", off.1);

    let root = std::env::temp_dir().join("crawrad-session");
    let mut outside = sum();
    outside["cwd"] = json!(
        std::env::temp_dir()
            .parent()
            .unwrap_or(Path::new("/"))
            .display()
            .to_string()
    );
    let refused = now(answer(
        "terminal/create",
        &outside,
        &terms,
        Some(&root),
        true,
    ))
    .unwrap_err();
    assert!(refused.1.contains("outside the session"), "{}", refused.1);
    assert!(terms.rows().is_empty(), "nothing ran");
}

/// **The client says it has terminals**: without `terminal: true` in its
/// capabilities, the protocol forbids the agent to call any of this.
#[test]
fn initialize_advertises_terminals() {
    let client = include_str!("../../client.rs");
    let at = client
        .find("\"clientCapabilities\": {")
        .expect("the handshake");
    assert!(client[at..at + 300].contains("\"terminal\": true"));
}

/// **What Claude's adapter reports becomes a terminal row** -- the exact
/// shape of `claude-agent-acp` 0.117's `_meta`: `terminal_info` on the tool
/// call, then `terminal_output` and `terminal_exit` on its update.
#[test]
fn a_reported_terminal_is_listed_with_its_output_and_exit() {
    let terms = AgentTerminals::isolated();
    on_update(
        &json!({ "sessionUpdate": "tool_call", "toolCallId": "toolu_1", "title": "`cargo --version`",
                 "rawInput": { "command": "cargo --version" },
                 "_meta": { "terminal_info": { "terminal_id": "toolu_1" } } }),
        &terms,
    );
    let rows = terms.rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].command, "cargo --version");
    assert!(!rows[0].done);

    on_update(
        &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "toolu_1",
                 "_meta": { "terminal_info": { "terminal_id": "toolu_1" },
                            "terminal_output": { "terminal_id": "toolu_1", "data": "cargo 1.95.0\n" },
                            "terminal_exit": { "terminal_id": "toolu_1", "exit_code": 0, "signal": null } } }),
        &terms,
    );
    assert_eq!(terms.text("toolu_1").as_deref(), Some("cargo 1.95.0\n"));
    assert!(terms.rows()[0].done, "it ended");
    assert_eq!(terms.rows().len(), 1, "the same terminal, not a second one");

    on_update(
        &json!({ "_meta": { "terminal_output_delta": { "terminal_id": "toolu_1", "data": "more" } } }),
        &terms,
    );
    assert_eq!(
        terms.text("toolu_1").as_deref(),
        Some("cargo 1.95.0\nmore"),
        "a delta appends"
    );
    on_update(&json!({ "sessionUpdate": "agent_message_chunk" }), &terms);
    assert_eq!(
        terms.rows().len(),
        1,
        "an update with no terminal leaves the list alone"
    );
}

/// **The client declares it renders reported terminals**: without it the
/// adapter keeps the output to itself, as it did in the owner's test.
#[test]
fn initialize_declares_the_terminal_output_extension() {
    let client = include_str!("../../client.rs");
    let at = client
        .find("\"clientCapabilities\": {")
        .expect("the handshake");
    assert!(client[at..at + 600].contains("\"terminal_output\": true"));
}

/// **The row names the command, not the tool**: the adapter's first report
/// carries only the title "Terminal"; `rawInput.command` comes on a later
/// update, and the row takes it (seen live, 11/12/2026: "agent Terminal").
#[test]
fn the_row_takes_the_command_when_it_arrives_later() {
    let terms = AgentTerminals::isolated();
    on_update(
        &json!({ "sessionUpdate": "tool_call", "toolCallId": "t2", "title": "Terminal",
                 "rawInput": {}, "_meta": { "terminal_info": { "terminal_id": "t2" } } }),
        &terms,
    );
    assert_eq!(terms.rows()[0].command, "Terminal");
    on_update(
        &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t2", "title": "Terminal",
                 "rawInput": { "command": "cargo --version" },
                 "_meta": { "terminal_info": { "terminal_id": "t2" } } }),
        &terms,
    );
    assert_eq!(terms.rows()[0].command, "cargo --version");
    // and from an update with no `_meta` at all, by the tool call's id
    on_update(
        &json!({ "toolCallId": "t2", "rawInput": { "command": "git status" } }),
        &terms,
    );
    assert_eq!(terms.rows()[0].command, "git status");
}
