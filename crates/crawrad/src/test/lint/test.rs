//! `crawrad lint`: cargo's JSON read into findings, counted by lint.

use std::path::Path;

use super::*;

fn message(code: &str, level: &str, file: &str, line: u64, text: &str) -> String {
    serde_json::json!({
        "reason": "compiler-message",
        "message": {
            "message": text,
            "level": level,
            "code": { "code": code },
            "spans": [{ "file_name": file, "line_start": line, "is_primary": true }]
        }
    })
    .to_string()
}

#[test]
fn lints_are_read_and_counted_and_errors_and_noise_are_not() {
    let stdout = [
        message(
            "clippy::unwrap_used",
            "warning",
            "src/lib.rs",
            3,
            "used `unwrap()`",
        ),
        message(
            "clippy::unwrap_used",
            "warning",
            "src/lib.rs",
            9,
            "used `unwrap()`",
        ),
        message(
            "unused_imports",
            "warning",
            "src/main.rs",
            1,
            "unused import",
        ),
        // A type error is not a lint: no setting changes it.
        message("E0308", "error", "src/lib.rs", 4, "mismatched types"),
        // The same place reported by the library and by its tests.
        message(
            "unused_imports",
            "warning",
            "src/main.rs",
            1,
            "unused import",
        ),
        r#"{"reason":"build-finished","success":true}"#.to_string(),
        "not json at all".to_string(),
    ]
    .join("\n");
    let report = findings_from_cargo_json(&stdout, Path::new("/p"));
    assert_eq!(report.findings.len(), 3, "{report}");
    assert_eq!(
        report.by_lint(),
        vec![
            ("clippy::unwrap_used".to_string(), 2),
            ("unused_imports".to_string(), 1)
        ]
    );
    let text = report.to_string();
    assert!(
        text.contains("src/lib.rs:3: warning [clippy::unwrap_used] used `unwrap()`"),
        "{text}"
    );
    assert!(text.contains("3 findings by lint"), "{text}");
}

#[test]
fn an_absolute_path_is_shown_relative_to_the_package() {
    let stdout = message("unused_imports", "warning", "/p/src/main.rs", 1, "x");
    let report = findings_from_cargo_json(&stdout, Path::new("/p"));
    assert_eq!(report.findings[0].file, "src/main.rs");
}

#[test]
fn nothing_found_says_so() {
    let report = findings_from_cargo_json("", Path::new("/p"));
    assert_eq!(report.to_string(), "no lint findings\n");
    assert!(report.by_lint().is_empty());
}
