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
