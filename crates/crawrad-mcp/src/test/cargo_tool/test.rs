//! `project.build`'s subcommand, and the required parameters of a tool.

use super::{
    check_args, compiler_messages, dependencies, form_unit, non_json_output, required, run_args,
    subcommand, summary, why_it_failed,
};
use serde_json::json;

#[test]
fn only_build_and_test_change_the_check() {
    assert_eq!(subcommand(&json!({})), "check");
    assert_eq!(subcommand(&json!({ "command": "build" })), "build");
    assert_eq!(subcommand(&json!({ "command": "test" })), "test");
    assert_eq!(subcommand(&json!({ "command": "rm -rf" })), "check");
}

#[test]
fn the_first_missing_parameter_is_named() {
    let args = json!({ "path": "a.rs", "content": "x" });
    assert_eq!(
        required(&args, "code.edit", &["path", "base_hash", "content"]),
        Err("Missing required parameter 'base_hash' for 'code.edit'".to_string())
    );
    assert_eq!(
        required(&args, "code.edit", &["path", "content"]),
        Ok(vec!["a.rs", "x"])
    );
}

/// The compiler messages of `--message-format=json`, and one in short.
#[test]
fn compiler_messages_are_read_and_summed_up() {
    let stdout = br#"{"reason":"compiler-artifact"}
{"reason":"compiler-message","message":{"level":"error","message":"boom","spans":[{"file_name":"src/a.rs","line_start":3,"column_start":5}],"rendered":"r"}}
not json"#;
    let msgs = compiler_messages(stdout);
    assert_eq!(msgs.len(), 1);
    let s = summary(&msgs[0]);
    assert_eq!(s["level"], "error");
    assert_eq!(s["file"], "src/a.rs");
    assert_eq!(s["line"], 3);
    assert_eq!(s["column"], 5);
}

/// Only `[dependencies]`, comments and other tables left out.
#[test]
fn the_dependencies_section_only() {
    let toml = "[package]
name = \"x\"
[dependencies]
serde = \"1\"
# c
rand = { version = \"0.8\" }
[dev-dependencies]
z = \"1\"
";
    let deps = dependencies(toml);
    assert_eq!(deps.len(), 2);
    assert_eq!(deps["serde"], "\"1\"");
    assert!(deps["rand"].starts_with('{'));
}

#[test]
fn the_form_unit_names_its_struct() {
    let unit = form_unit("FormA");
    assert!(unit.contains("pub struct FormA {"));
    assert!(unit.contains("impl FormA {"));
}

#[test]
fn check_args_covers_all_targets_with_json() {
    let args = check_args();
    assert!(args.contains(&"check"));
    assert!(args.contains(&"--all-targets"));
    assert!(args.contains(&"--message-format=json"));
}

#[test]
fn run_args_passes_json_format_before_release() {
    assert_eq!(
        run_args("test", false),
        vec!["test", "--message-format=json"]
    );
    assert_eq!(
        run_args("build", true),
        vec!["build", "--message-format=json", "--release"]
    );
}

#[test]
fn non_json_output_keeps_test_runner_lines() {
    let stdout = b"{\"reason\":\"compiler-artifact\"}\nrunning 1 test\ntest a ... FAILED\n";
    assert_eq!(non_json_output(stdout), "running 1 test\ntest a ... FAILED");
}

#[test]
fn why_it_failed_orders_errors_before_warnings() {
    let diagnostics = vec![
        json!({
            "level": "warning",
            "message": "unused variable",
            "file": "src/warn.rs",
            "line": 12,
            "column": 9
        }),
        json!({
            "level": "error",
            "message": "first error",
            "file": "src/a.rs",
            "line": 3,
            "column": 5
        }),
        json!({
            "level": "error",
            "message": "second error",
            "file": "src/b.rs",
            "line": 7,
            "column": 1
        }),
    ];
    let text = why_it_failed(&diagnostics, "");
    assert_eq!(
        text,
        "src/a.rs:3:5: error: first error\n\
         src/b.rs:7:1: error: second error\n\
         src/warn.rs:12:9: warning: unused variable"
    );
}

#[test]
fn why_it_failed_caps_at_twenty_diagnostics_with_remainder_count() {
    let diagnostics: Vec<_> = (1..=25)
        .map(|i| {
            json!({
                "level": "error",
                "message": format!("err {i}"),
                "file": "src/lib.rs",
                "line": i,
                "column": 1
            })
        })
        .collect();
    let text = why_it_failed(&diagnostics, "");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 21);
    assert_eq!(lines[0], "src/lib.rs:1:1: error: err 1");
    assert_eq!(lines[19], "src/lib.rs:20:1: error: err 20");
    assert_eq!(lines[20], "... and 5 more");
}

#[test]
fn why_it_failed_keeps_panicking_test_output_when_no_diagnostics() {
    let output = "\
running 1 test
test it_works ... FAILED

failures:

---- it_works stdout ----
thread 'it_works' panicked at src/lib.rs:10:5:
assertion `left == right` failed
  left: 1
 right: 2
";
    let text = why_it_failed(&[], output);
    assert!(text.contains("thread 'it_works' panicked at src/lib.rs:10:5:"));
    assert!(text.contains("test it_works ... FAILED"));
    assert!(text.contains("assertion `left == right` failed"));
}

#[test]
fn why_it_failed_returns_empty_for_empty_failure() {
    assert_eq!(why_it_failed(&[], ""), "");
    assert_eq!(why_it_failed(&[], "   \n  "), "");
}
