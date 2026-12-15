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

#[test]
fn run_analyzer_reads_sarif_from_stdout_and_names_missing_command() {
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let root =
        std::env::temp_dir().join(format!("crawrad_run_analyzer_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&root).expect("create temp dir");

    let sarif = serde_json::json!({
        "version": "2.1.0",
        "runs": [{
            "tool": { "driver": { "name": "company" } },
            "results": [{
                "ruleId": "custom-rule",
                "level": "warning",
                "message": { "text": "from external tool" },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": "src/lib.rs" },
                        "region": { "startLine": 7 }
                    }
                }]
            }]
        }]
    })
    .to_string();
    std::fs::write(root.join("out.sarif"), sarif).expect("write out.sarif");

    let command = if cfg!(windows) {
        vec![
            "cmd".to_string(),
            "/C".to_string(),
            "type".to_string(),
            "out.sarif".to_string(),
        ]
    } else {
        vec!["cat".to_string(), "out.sarif".to_string()]
    };
    let analyzer = crate::lint_rules::Analyzer {
        name: "company".to_string(),
        command,
        output: None,
    };

    let findings = run_analyzer(&root, &analyzer).expect("run_analyzer");
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].lint, "company::custom-rule");
    assert_eq!(findings[0].file, "src/lib.rs");
    assert_eq!(findings[0].line, 7);
    assert_eq!(findings[0].level, "warning");
    assert_eq!(findings[0].message, "from external tool");

    let missing = crate::lint_rules::Analyzer {
        name: "missing-tool".to_string(),
        command: vec!["crawrad-nonexistent-analyzer-binary".to_string()],
        output: None,
    };
    let err = run_analyzer(&root, &missing).expect_err("missing binary must fail");
    assert!(err.contains("missing-tool"), "{err}");
    assert!(err.contains("crawrad-nonexistent-analyzer-binary"), "{err}");

    let _ = std::fs::remove_dir_all(&root);
}
