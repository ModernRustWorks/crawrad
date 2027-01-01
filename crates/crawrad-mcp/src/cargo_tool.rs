//! What `project.build` runs: `cargo check`, `build` or `test` in the
//! project folder, and its output as JSON. Pure of the window, so it lives
//! here; the shell only finds the folder.

use std::path::Path;

use crawrad_note::note;
use serde_json::{Value, json};

#[note("cargo-tool-subcommand")]
pub fn subcommand(args: &Value) -> &'static str {
    match args.get("command").and_then(Value::as_str) {
        Some("build") => "build",
        Some("test") => "test",
        _ => "check",
    }
}

#[note("cargo-tool-run-args")]
pub fn run_args(command: &str, release: bool) -> Vec<String> {
    let mut argv = vec![command.to_string(), "--message-format=json".to_string()];
    if release {
        argv.push("--release".to_string());
    }
    argv
}

#[note("cargo-tool-check-args")]
pub fn check_args() -> &'static [&'static str] {
    &["check", "--all-targets", "--message-format=json"]
}

#[note("cargo-tool-non-json-output")]
pub fn non_json_output(stdout: &[u8]) -> String {
    String::from_utf8_lossy(stdout)
        .lines()
        .filter(|l| serde_json::from_str::<Value>(l).is_err())
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_diagnostic(d: &Value) -> String {
    let file = d
        .get("file")
        .and_then(Value::as_str)
        .or_else(|| d.pointer("/spans/0/file_name").and_then(Value::as_str))
        .unwrap_or("<unknown>");
    let line = d
        .get("line")
        .and_then(Value::as_u64)
        .or_else(|| d.pointer("/spans/0/line_start").and_then(Value::as_u64))
        .unwrap_or(0);
    let column = d
        .get("column")
        .and_then(Value::as_u64)
        .or_else(|| d.pointer("/spans/0/column_start").and_then(Value::as_u64))
        .unwrap_or(0);
    let level = d.get("level").and_then(Value::as_str).unwrap_or("info");
    let message = d.get("message").and_then(Value::as_str).unwrap_or("");
    format!("{file}:{line}:{column}: {level}: {message}")
}

#[note("cargo-tool-why-it-failed")]
pub fn why_it_failed(diagnostics: &[Value], output: &str) -> String {
    if diagnostics.iter().any(|d| d["level"] == "error") {
        return told(diagnostics);
    }

    let all: Vec<&str> = output.lines().filter(|l| !l.trim().is_empty()).collect();
    if all.is_empty() {
        return String::new();
    }
    let important: Vec<&str> = all
        .iter()
        .copied()
        .filter(|l| {
            l.contains("panicked")
                || l.contains("FAILED")
                || l.contains("error")
                || l.contains("Error")
                || l.contains("assert")
        })
        .collect();
    let chosen = if important.is_empty() {
        &all[..]
    } else {
        &important[..]
    };
    let start = chosen.len().saturating_sub(30);
    chosen[start..].join("\n")
}

fn failure_output(test_output: &str, stderr: &str) -> String {
    match (test_output.is_empty(), stderr.trim().is_empty()) {
        (true, true) => String::new(),
        (false, true) => test_output.to_string(),
        (true, false) => stderr.to_string(),
        (false, false) => format!("{test_output}\n{stderr}"),
    }
}

fn append_failure(
    first_line: String,
    success: bool,
    diagnostics: &[Value],
    output: &str,
) -> String {
    if success {
        return first_line;
    }
    let why = why_it_failed(diagnostics, output);
    if why.is_empty() {
        first_line
    } else {
        format!("{first_line}\n{why}")
    }
}

/// What cargo works on in `dir`: `package` when one is asked for, else the package
/// of the folder.
fn working_on(dir: &Path, package: Option<&str>) -> String {
    let manifest = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap_or_default();
    let mut lines = manifest.lines().map(str::trim);
    let own = lines
        .by_ref()
        .find(|line| *line == "[package]")
        .and_then(|_| lines.find_map(|line| line.strip_prefix("name")))
        .and_then(|line| line.trim_start().strip_prefix('='))
        .map(|name| name.trim().trim_matches('"').to_string());
    package
        .map(str::to_string)
        .or(own)
        .unwrap_or_else(|| "the workspace".to_string())
}

#[note("cargo-tool-run")]
pub fn run(dir: &Path, args: &Value) -> Result<(Value, String, bool), String> {
    let command = subcommand(args);
    let release = args
        .get("release")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let package = nonempty(args, "package");
    let mut argv = run_args(command, release);
    if let Some(package) = package {
        argv.extend(["-p".to_string(), package.to_string()]);
    }
    let project = working_on(dir, package);
    let arg_refs: Vec<&str> = argv.iter().map(String::as_str).collect();
    let output = cargo(dir, &arg_refs).map_err(|e| format!("Failed to run cargo: {e}"))?;
    let success = output.status.success();
    let code = output.status.code().unwrap_or(-1);
    let diagnostics: Vec<Value> = compiler_messages(&output.stdout)
        .iter()
        .map(summary)
        .collect();
    let diagnostics_count = diagnostics.len();
    let test_output = non_json_output(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = failure_output(&test_output, &stderr);
    let answer = json!({
        "success": success,
        "exit_code": code,
        "diagnostics": diagnostics,
        "diagnostics_count": diagnostics_count,
        "test_output": test_output,
        "stderr": stderr,
        "project": project,
        "directory": dir.display().to_string()
    });
    let said = append_failure(
        format!("cargo {command} of {project} finished with exit code {code}"),
        success,
        &diagnostics,
        &combined,
    );
    Ok((answer, said, success))
}

#[note("cargo-tool-required")]
pub fn required<'a>(args: &'a Value, tool: &str, keys: &[&str]) -> Result<Vec<&'a str>, String> {
    keys.iter()
        .map(|k| {
            args.get(*k)
                .and_then(Value::as_str)
                .ok_or_else(|| format!("Missing required parameter '{k}' for '{tool}'"))
        })
        .collect()
}

#[note("cargo-tool-nonempty")]
pub fn nonempty<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    let v = args.get(key)?.as_str()?.trim();
    (!v.is_empty()).then_some(v)
}

#[note("cargo-tool-ran")]
pub type Ran = Result<(Value, String, bool), String>;

fn cargo(dir: &Path, args: &[&str]) -> std::io::Result<std::process::Output> {
    let mut cmd = crawrad_os::process::no_console("cargo");
    cmd.args(args).current_dir(dir);
    cmd.output()
}

#[note("cargo-tool-compiler-messages")]
pub fn compiler_messages(stdout: &[u8]) -> Vec<Value> {
    String::from_utf8_lossy(stdout)
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v.get("reason").and_then(Value::as_str) == Some("compiler-message"))
        .filter_map(|v| v.get("message").cloned())
        .collect()
}

#[note("cargo-tool-summary")]
pub fn summary(msg: &Value) -> Value {
    let span = msg.pointer("/spans/0");
    let at = |k: &str| span.and_then(|s| s.get(k)).cloned();
    json!({
        "level": msg.get("level").and_then(Value::as_str).unwrap_or("info"),
        "message": msg.get("message").and_then(Value::as_str).unwrap_or(""),
        "file": at("file_name"),
        "line": at("line_start"),
        "column": at("column_start"),
        "rendered": msg.get("rendered"),
    })
}

#[note("cargo-tool-check")]
pub fn check(dir: &Path) -> Ran {
    let out = cargo(dir, check_args()).map_err(|e| format!("Failed to run cargo check: {e}"))?;
    let diagnostics = compiler_messages(&out.stdout);
    let summaries: Vec<Value> = diagnostics.iter().map(summary).collect();
    let (success, n) = (out.status.success(), diagnostics.len());
    let stderr = String::from_utf8_lossy(&out.stderr);
    let project = working_on(dir, None);
    let answer = json!({
        "success": success,
        "project": project,
        "exit_code": out.status.code().unwrap_or(-1),
        "diagnostics": diagnostics,
        "diagnostics_count": n,
        "raw_stderr": stderr,
    });
    let said = append_failure(
        format!("cargo check of {project} finished (diagnostics: {n}, success: {success})."),
        success,
        &summaries,
        &stderr,
    );
    Ok((answer, said, success))
}

#[note("cargo-tool-build")]
pub fn build(dir: &Path, args: &Value) -> Ran {
    let release = args.get("release").and_then(Value::as_bool) == Some(true);
    let argv = run_args("build", release);
    let arg_refs: Vec<&str> = argv.iter().map(String::as_str).collect();
    let out = cargo(dir, &arg_refs).map_err(|e| format!("Failed to run cargo build: {e}"))?;
    let (success, code) = (out.status.success(), out.status.code().unwrap_or(-1));
    let diagnostics: Vec<Value> = compiler_messages(&out.stdout).iter().map(summary).collect();
    let diagnostics_count = diagnostics.len();
    let test_output = non_json_output(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let combined = failure_output(&test_output, &stderr);
    let project = working_on(dir, None);
    let answer = json!({
        "success": success,
        "project": project,
        "exit_code": code,
        "diagnostics": diagnostics,
        "diagnostics_count": diagnostics_count,
        "test_output": test_output,
        "stderr": stderr,
    });
    let said = append_failure(
        format!("cargo build of {project} finished with exit code {code}."),
        success,
        &diagnostics,
        &combined,
    );
    Ok((answer, said, success))
}

#[note("cargo-tool-diagnostics")]
pub fn diagnostics(dir: &Path) -> Ran {
    let out =
        cargo(dir, check_args()).map_err(|e| format!("Failed to collect diagnostics: {e}"))?;
    let diagnostics = once_each(compiler_messages(&out.stdout).iter().map(summary));
    let n = diagnostics.len();
    let project = working_on(dir, None);
    let said = format!(
        "Collected {n} compiler diagnostics of {project}.\n{}",
        told(&diagnostics)
    );
    let said = said.trim_end().to_string();
    let answer = json!({ "project": project, "diagnostics": diagnostics, "count": n });
    Ok((answer, said, true))
}

/// The errors and then the warnings, a line each, up to twenty.
fn told(diagnostics: &[Value]) -> String {
    let of = |level: &'static str| diagnostics.iter().filter(move |d| d["level"] == level);
    let all: Vec<&Value> = of("error").chain(of("warning")).collect();
    let mut lines: Vec<String> = all.iter().take(20).map(|d| format_diagnostic(d)).collect();
    if all.len() > 20 {
        lines.push(format!("... and {} more", all.len() - 20));
    }
    lines.join("\n")
}

/// The same message comes once for each thing that is built: the program and its tests.
/// A note on how to read about an error is not a message about the code.
pub(crate) fn once_each(messages: impl Iterator<Item = Value>) -> Vec<Value> {
    let mut once: Vec<Value> = Vec::new();
    for message in messages {
        if message["level"] != "failure-note" && !once.contains(&message) {
            once.push(message);
        }
    }
    once
}

#[note("cargo-tool-dependencies")]
pub fn dependencies(toml: &str) -> std::collections::HashMap<String, String> {
    let mut deps = std::collections::HashMap::new();
    let mut inside = false;
    for line in toml.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == "[dependencies]";
        } else if inside
            && !line.is_empty()
            && !line.starts_with('#')
            && let Some((k, v)) = line.split_once('=')
        {
            deps.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    deps
}

#[note("cargo-tool-add-dependency")]
pub fn add_dependency(dir: &Path, crate_name: &str, args: &Value) -> Ran {
    let mut argv = vec!["add", crate_name];
    for f in args
        .get("features")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let Some(s) = f.as_str() {
            argv.extend(["--features", s]);
        }
    }
    if args.get("dev").and_then(Value::as_bool) == Some(true) {
        argv.push("--dev");
    }
    if args.get("default_features").and_then(Value::as_bool) == Some(false) {
        argv.push("--no-default-features");
    }
    let out = cargo(dir, &argv).map_err(|e| format!("Failed to run cargo add: {e}"))?;
    let success = out.status.success();
    let answer = json!({
        "success": success,
        "crate": crate_name,
        "stdout": String::from_utf8_lossy(&out.stdout),
        "stderr": String::from_utf8_lossy(&out.stderr),
    });
    let said = if success {
        format!("cargo add {crate_name} finished (success: true).")
    } else {
        // Cargo says what is wrong, and often what to write instead.
        let stderr = String::from_utf8_lossy(&out.stderr);
        let why = stderr.find("error:").map_or("", |at| stderr[at..].trim());
        format!("cargo add {crate_name} did not add it (success: false). {why}")
    };
    Ok((answer, said, success))
}

#[note("cargo-tool-run-command")]
pub fn run_command(dir: &Path, args: &Value) -> std::process::Command {
    let mut cmd = crawrad_os::process::no_console("cargo");
    cmd.arg("run");
    if let Some(extra) = args.get("args").and_then(Value::as_array) {
        cmd.arg("--");
        cmd.args(extra.iter().filter_map(Value::as_str));
    }
    cmd.current_dir(dir);
    cmd
}

#[cfg(test)]
#[path = "test/cargo_tool/test.rs"]
mod tests;
