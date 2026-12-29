//! The `build.*` and `run.*` answers, and the one program `run.start` keeps.

use super::{RunSlot, answer, debug_state_answer, in_project};
use crate::protocol::ToolContent;
use serde_json::{Value, json};

fn status(a: &super::Answer) -> Value {
    a.0.data
        .as_ref()
        .map_or(Value::Null, |d| d["status"].clone())
}

/// A program that outlives the test's checks, on every runner.
fn long_lived() -> std::process::Command {
    if cfg!(windows) {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", "ping -n 30 127.0.0.1 > NUL"]);
        c
    } else {
        let mut c = std::process::Command::new("sleep");
        c.arg("30");
        c
    }
}

#[test]
fn no_project_refuses_before_cargo_runs() {
    let a = in_project(None, |_| unreachable!("cargo ran without a project"));
    assert!(a.0.is_error);
    assert_eq!(
        (a.0.data.unwrap()["code"].clone(), a.1),
        (json!("no-project"), "error")
    );
    let a = RunSlot::default().start(None, &json!({}));
    assert_eq!((a.0.is_error, a.1), (true, "error"));
}

#[test]
fn a_failed_build_answers_but_audits_as_an_error() {
    let ok = answer(Ok((json!({ "ok": true }), "built".into(), true)));
    assert_eq!((ok.0.is_error, ok.1), (false, "applied"));
    let failed = answer(Ok((json!({ "ok": false }), "errors".into(), false)));
    assert_eq!((failed.0.is_error, failed.1), (false, "error"));
    let spawn = answer(Err("no cargo".into()));
    assert_eq!((spawn.0.is_error, spawn.1), (true, "error"));
}

#[test]
fn run_start_keeps_one_program_until_run_stop() {
    let mut slot = RunSlot::default();
    assert_eq!(status(&slot.stop()), json!("not_running"));
    let started = slot.spawn(long_lived());
    assert_eq!((status(&started), started.1), (json!("started"), "applied"));
    let root = std::env::temp_dir();
    let again = slot.start(Some(root), &json!({}));
    assert_eq!(
        (status(&again), again.1),
        (json!("already_running"), "rejected")
    );
    let stopped = slot.stop();
    assert_eq!((status(&stopped), stopped.1), (json!("stopped"), "applied"));
    assert_eq!(slot.running(), None);
}

#[test]
fn debug_state_returns_parseable_json_content_with_documented_fields() {
    let state = json!({
        "phase": "stopped",
        "stack": [{ "frame": 0, "fn": "main" }],
        "locals": [{ "name": "x", "value": "42" }],
        "output": "hello\n",
        "breakpoints": { "src/main.rs": [10] }
    });
    let (res, outcome) = debug_state_answer(state.clone());
    assert_eq!(outcome, "applied");
    let ToolContent::Text { text } = &res.content[0] else {
        panic!("expected text content");
    };
    let parsed: Value = serde_json::from_str(text).expect("debug.state content must be JSON");
    assert_eq!(parsed, state);
}

#[test]
fn run_stop_consults_external_runner_and_stays_honest_when_idle() {
    let mut slot = RunSlot::default();

    // Neither RunSlot nor external runner is active -> honest "not_running".
    let idle = slot.stop_or(|| None, false);
    assert_eq!((status(&idle), idle.1), (json!("not_running"), "applied"));
    let ToolContent::Text { text } = &idle.0.content[0] else {
        panic!("expected text content");
    };
    assert_eq!(text, "No application process was running.");

    // RunSlot idle, external runner (e.g. AppRun from `project.run`) stops PID 4242.
    let stopped = slot.stop_or(|| Some(4242), false);
    assert_eq!((status(&stopped), stopped.1), (json!("stopped"), "applied"));
    assert_eq!(stopped.0.data.as_ref().unwrap()["pid"], json!(4242));
    let ToolContent::Text { text } = &stopped.0.content[0] else {
        panic!("expected text content");
    };
    assert_eq!(text, "Application process with PID 4242 stopped.");

    // The one `project.run` started under the debugger (#566).
    let debugged = slot.stop_or(|| None, true);
    assert_eq!(status(&debugged), json!("stopped"));
}

/// **The build tools say what they checked, and it is the project of the folder, not the
/// one the workspace marks (#538).** The library marked in `default-members` compiles;
/// the program does not.
#[test]
fn the_project_in_front_is_the_one_checked() {
    let root = std::env::temp_dir().join(format!("crawrad_build_what_{}", std::process::id()));
    let write = |file: &str, text: &str| {
        let file = root.join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    };
    let package = |name| format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n");
    write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"lib\", \"app\"]\ndefault-members = [\"lib\"]\n",
    );
    write("lib/Cargo.toml", &package("good_lib"));
    write("lib/src/lib.rs", "pub fn one() {}\n");
    write("app/Cargo.toml", &package("bad_app"));
    write("app/src/main.rs", "fn main() { missing(); }\n");
    let ask = |tool, folder: &str, args| {
        let (answer, audit) = super::dispatch_build(tool, Some(root.join(folder)), &args).unwrap();
        let data = answer.data.unwrap();
        (data["project"].clone(), data["success"].clone(), audit)
    };
    let failed = (json!("bad_app"), json!(false), "error");
    assert_eq!(ask("project.build", "app", json!({})), failed);
    assert_eq!(ask("build.check", "app", json!({})), failed);
    let good = (json!("good_lib"), json!(true), "applied");
    assert_eq!(
        ask("project.build", "app", json!({ "package": "good_lib" })),
        good
    );
    let (found, _) =
        super::dispatch_build("build.get_diagnostics", Some(root.join("app")), &json!({})).unwrap();
    assert!(found.data.unwrap()["count"].as_u64() > Some(0));
    std::fs::remove_dir_all(root).unwrap();
}
