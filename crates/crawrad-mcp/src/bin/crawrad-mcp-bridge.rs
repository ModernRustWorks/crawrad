//! Stdio MCP bridge for CrawRAD IDE.
//!
//! Spawns as a lightweight CLI proxy between an external AI agent speaking MCP
//! over stdio and the live in-process IDE MCP server via local IPC (Named Pipe / Unix socket).
//!
//! `--groups design,debug` (or `CRAWRAD_MCP_GROUPS`) narrows what the agent
//! sees to those toolsets — one IDE server, several small connections.
#![forbid(unsafe_code)]

use std::io::{BufRead, Write};

fn main() {
    let mut instance_id = "default".to_string();
    let mut groups_spec = std::env::var("CRAWRAD_MCP_GROUPS").unwrap_or_default();

    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        if (args[i] == "--instance" || args[i] == "-i") && i + 1 < args.len() {
            instance_id = args[i + 1].clone();
            i += 2;
        } else if args[i].starts_with("--instance=") {
            instance_id = args[i]["--instance=".len()..].to_string();
            i += 1;
        } else if args[i] == "--groups" && i + 1 < args.len() {
            groups_spec = args[i + 1].clone();
            i += 2;
        } else if let Some(spec) = args[i].strip_prefix("--groups=") {
            groups_spec = spec.to_string();
            i += 1;
        } else {
            i += 1;
        }
    }

    if instance_id == "default"
        && let Ok(env_inst) = std::env::var("CRAWRAD_INSTANCE")
        && !env_inst.is_empty()
    {
        instance_id = env_inst;
    }

    let _ = crawrad_mcp::manual::write_manual();

    let mut toolset = match crawrad_mcp::Toolset::parse(&groups_spec) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("crawrad-mcp-bridge: {e}");
            std::process::exit(2);
        }
    };

    // THE BRIDGE OUTLIVES THE IDE. It used to connect once, at start-up,
    // and answer EVERY request with an error if the IDE was shut -- the
    // handshake included. A client that cannot finish `initialize` writes
    // the server off for the whole session, so opening CrawRAD afterwards
    // changed nothing and the only cure was restarting the client. The
    // owner, on this: "o tal do MCP é chato, e já senti isso no Aefos AI".
    //
    // So: it starts with or without the IDE, answers the handshake and the
    // catalogue from its own crate -- both are the same whoever is running
    // -- and tries the pipe again on each request that really needs the
    // IDE. Open CrawRAD and the next call goes through.
    let mut ipc_stream = crawrad_os::ipc::IpcStream::connect(&instance_id).ok();

    // Connected: single-threaded synchronous bridge to avoid Windows named-pipe deadlocks.
    // Writes request to pipe and, if the JSON-RPC message contains an "id", synchronously
    // waits for and outputs the single-line response from the server.
    let mut pipe_reader = ipc_stream.take().map(std::io::BufReader::new);
    let stdin = std::io::stdin();
    let mut reader = stdin.lock();
    let stdout = std::io::stdout();
    let mut writer = stdout.lock();
    let mut line = String::new();

    while let Ok(n) = reader.read_line(&mut line) {
        if n == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            line.clear();
            continue;
        }

        // Answer exactly when the IDE answers, or every answer after this
        // line goes to the wrong request (see `crawrad_mcp::route`).
        let (has_id, request) = match crawrad_mcp::route::route(trimmed) {
            crawrad_mcp::route::Route::Forward {
                expects_answer,
                request,
            } => (expects_answer, Some(request)),
            crawrad_mcp::route::Route::AnswerHere(answer) => {
                let _ = writeln!(writer, "{answer}");
                let _ = writer.flush();
                line.clear();
                continue;
            }
        };
        if let Some(refusal) = request.as_ref().and_then(|r| toolset.refuse_call(r)) {
            let _ = writeln!(writer, "{refusal}");
            let _ = writer.flush();
            line.clear();
            continue;
        }
        let is_list = request
            .as_ref()
            .and_then(|r| r.get("method"))
            .and_then(serde_json::Value::as_str)
            == Some("tools/list");

        // The IDE may have opened since the last message: try again before
        // giving up on it, so nobody has to restart the client.
        if pipe_reader.is_none() {
            pipe_reader = crawrad_os::ipc::IpcStream::connect(&instance_id)
                .ok()
                .map(std::io::BufReader::new);
        }

        let Some(pipe) = pipe_reader.as_mut() else {
            // Still shut. The handshake and the catalogue are the same
            // whoever is running, so answer those ourselves and keep the
            // connection alive; only work that needs the IDE is refused.
            answer_without_the_ide(&mut writer, request.as_ref(), &instance_id, &mut toolset);
            line.clear();
            continue;
        };

        if pipe.get_mut().write_all(line.as_bytes()).is_err() || pipe.get_mut().flush().is_err() {
            pipe_reader = None;
            answer_without_the_ide(&mut writer, request.as_ref(), &instance_id, &mut toolset);
            line.clear();
            continue;
        }

        if has_id {
            let mut resp_line = String::new();
            if pipe.read_line(&mut resp_line).is_err() || resp_line.is_empty() {
                // The IDE went away mid-conversation: say so and stay up.
                pipe_reader = None;
                answer_without_the_ide(&mut writer, request.as_ref(), &instance_id, &mut toolset);
                line.clear();
                continue;
            }
            if is_list
                && let Ok(mut resp) = serde_json::from_str::<serde_json::Value>(resp_line.trim())
            {
                toolset.filter_list_response(&mut resp);
                resp_line = format!("{resp}\n");
            }
            let _ = writer.write_all(resp_line.as_bytes());
            let _ = writer.flush();
        }

        line.clear();
    }

    let _ = writer.flush();
}

/// **Answers what can be answered with CrawRAD shut.**
///
/// `initialize` and `tools/list` do not need the IDE: the handshake and
/// the catalogue come from this crate, and they are the same whoever is
/// running. Answering them keeps the client's connection alive, so the
/// moment CrawRAD opens the next call simply works -- instead of the
/// client having written the server off at start-up and needing a restart.
///
/// Anything that really needs the IDE is refused, and the refusal SAYS
/// what to do rather than leaving a bare code on screen.
fn answer_without_the_ide(
    writer: &mut impl Write,
    request: Option<&serde_json::Value>,
    instance_id: &str,
    toolset: &mut crawrad_mcp::Toolset,
) {
    // JSON-RPC 2.0: a notification carries no id and MUST NOT be answered.
    let Some(id_val) = request.and_then(|r| r.get("id")).cloned() else {
        return;
    };
    let method = request
        .and_then(|r| r.get("method"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();

    let answer = match method {
        "initialize" => serde_json::json!({
            "jsonrpc": "2.0", "id": id_val,
            "result": crawrad_mcp::protocol::initialize_result(),
        }),
        "tools/list" => {
            let mut resp = serde_json::json!({
                "jsonrpc": "2.0", "id": id_val,
                "result": crawrad_mcp::tools::tools_list_result(None),
            });
            toolset.filter_list_response(&mut resp);
            resp
        }
        _ => {
            // Name the instances that ARE listening. "Not open on
            // 'default'" is true and useless with an IDE on the screen
            // under another name, which is exactly what happened to the
            // owner: "a ide está aberta e foi você quem abriu".
            let others: Vec<String> = crawrad_os::ipc::instances_listening()
                .into_iter()
                .filter(|name| name != instance_id)
                .collect();
            let elsewhere = match others.as_slice() {
                [] => String::new(),
                names => format!(
                    " CrawRAD IS running on {}: point this server at it with \
                     `--instance {}`, or start the IDE on '{instance_id}'.",
                    names
                        .iter()
                        .map(|n| format!("'{n}'"))
                        .collect::<Vec<_>>()
                        .join(", "),
                    names[0]
                ),
            };
            serde_json::json!({
                "jsonrpc": "2.0", "id": id_val,
                "error": {
                    "code": -32000,
                    "message": format!(
                        "CrawRAD is not open on instance '{instance_id}', so there \
                         is nothing to drive. Open the IDE and send this again -- \
                         the connection stays, and the next call goes \
                         through.{elsewhere}"
                    )
                }
            })
        }
    };

    if let Ok(msg) = serde_json::to_string(&answer) {
        let _ = writeln!(writer, "{msg}");
        let _ = writer.flush();
    }
}
