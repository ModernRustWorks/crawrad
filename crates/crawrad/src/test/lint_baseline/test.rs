//! Tests for the `crawrad lint` baseline: key stability, counts, JSON round-trip, I/O and rendering.

use std::sync::atomic::{AtomicU64, Ordering};

use super::*;

/// The tests that are not about the line's code leave it empty.
fn no_code(_: &Finding) -> String {
    String::new()
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn finding(file: &str, line: usize, lint: &str, message: &str) -> Finding {
    Finding {
        file: file.to_string(),
        line,
        level: "warning".to_string(),
        lint: lint.to_string(),
        message: message.to_string(),
    }
}

fn report(findings: Vec<Finding>) -> LintReport {
    LintReport { findings }
}

fn unique_temp_dir(label: &str) -> PathBuf {
    let n = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let dir = std::env::temp_dir().join(format!("crawrad_lint_baseline_{label}_{pid}_{n}"));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn key_ignores_line_number() {
    let baseline = Baseline::from_report(
        &report(vec![finding(
            "src/lib.rs",
            10,
            "clippy::unwrap_used",
            "used `unwrap()`",
        )]),
        no_code,
    );
    let later = report(vec![finding(
        "src/lib.rs",
        42,
        "clippy::unwrap_used",
        "used `unwrap()`",
    )]);
    let cmp = baseline.compare(&later, no_code);
    assert!(cmp.new.is_empty());
    assert_eq!(cmp.known, 1);
    assert_eq!(cmp.fixed, 0);
}

#[test]
fn counts_handle_more_and_fewer_occurrences() {
    let baseline = Baseline::from_report(
        &report(vec![
            finding("src/lib.rs", 10, "clippy::unwrap_used", "used `unwrap()`"),
            finding("src/lib.rs", 20, "clippy::unwrap_used", "used `unwrap()`"),
        ]),
        no_code,
    );

    let three = report(vec![
        finding("src/lib.rs", 10, "clippy::unwrap_used", "used `unwrap()`"),
        finding("src/lib.rs", 20, "clippy::unwrap_used", "used `unwrap()`"),
        finding("src/lib.rs", 30, "clippy::unwrap_used", "used `unwrap()`"),
    ]);
    let cmp_three = baseline.compare(&three, no_code);
    assert_eq!(cmp_three.new.len(), 1);
    assert_eq!(cmp_three.new[0].line, 30);
    assert_eq!(cmp_three.known, 2);
    assert_eq!(cmp_three.fixed, 0);

    let one = report(vec![finding(
        "src/lib.rs",
        10,
        "clippy::unwrap_used",
        "used `unwrap()`",
    )]);
    let cmp_one = baseline.compare(&one, no_code);
    assert!(cmp_one.new.is_empty());
    assert_eq!(cmp_one.known, 1);
    assert_eq!(cmp_one.fixed, 1);
}

#[test]
fn finding_with_unknown_key_is_new() {
    let baseline = Baseline::from_report(
        &report(vec![finding(
            "src/lib.rs",
            10,
            "clippy::unwrap_used",
            "used `unwrap()`",
        )]),
        no_code,
    );
    let current = report(vec![
        finding("src/lib.rs", 10, "clippy::unwrap_used", "used `unwrap()`"),
        finding("src/main.rs", 5, "unused_imports", "unused import"),
    ]);
    let cmp = baseline.compare(&current, no_code);
    assert_eq!(
        cmp.new,
        vec![finding("src/main.rs", 5, "unused_imports", "unused import")]
    );
    assert_eq!(cmp.known, 1);
    assert_eq!(cmp.fixed, 0);
}

#[test]
fn json_round_trip_and_error_cases() {
    let baseline = Baseline::from_report(
        &report(vec![
            finding("src/lib.rs", 10, "clippy::unwrap_used", "used `unwrap()`"),
            finding("src/lib.rs", 20, "clippy::unwrap_used", "used `unwrap()`"),
            finding("src/main.rs", 5, "unused_imports", "unused import"),
        ]),
        no_code,
    );
    assert_eq!(baseline.len(), 3);
    assert!(!baseline.is_empty());

    let json = baseline.to_json();
    assert!(json.ends_with('\n'));
    let parsed = Baseline::from_json(&json).expect("valid baseline JSON");
    assert_eq!(parsed, baseline);

    let wrong_version = r#"{"version": 2, "findings": []}"#;
    let err = Baseline::from_json(wrong_version).unwrap_err();
    assert_eq!(
        err,
        "lint baseline version 2 is not 1: write it again with crawrad lint --update-baseline"
    );

    assert!(Baseline::from_json("not json at all").is_err());
    assert!(Baseline::from_json(r#"{"version": 1}"#).is_err());
    assert!(Baseline::from_json(r#"[]"#).is_err());
}

#[test]
fn read_and_write_round_trip() {
    let dir = unique_temp_dir("rw");

    assert_eq!(read(&dir).expect("missing file is Ok(None)"), None);

    let baseline = Baseline::from_report(
        &report(vec![finding(
            "src/lib.rs",
            12,
            "clippy::unwrap_used",
            "used `unwrap()`",
        )]),
        no_code,
    );
    let written = write(&dir, &baseline).expect("write baseline");
    assert_eq!(written, dir.join(BASELINE_FILE));

    let loaded = read(&dir).expect("read baseline").expect("baseline exists");
    assert_eq!(loaded, baseline);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn format_comparison_includes_line_known_count_and_conditional_shrink_hint() {
    let with_new_and_fixed = Comparison {
        new: vec![finding(
            "src/lib.rs",
            77,
            "clippy::unwrap_used",
            "used `unwrap()`",
        )],
        known: 4,
        fixed: 2,
    };
    let text = format_comparison(&with_new_and_fixed);
    assert!(
        text.contains("src/lib.rs:77: warning [clippy::unwrap_used] used `unwrap()`"),
        "{text}"
    );
    assert!(text.contains("1 new finding\n"), "{text}");
    assert!(text.contains("4 already in lint-baseline.json"), "{text}");
    assert!(
        text.contains("2 fixed since the baseline: shrink it with crawrad lint --update-baseline"),
        "{text}"
    );
    assert!(text.contains("1  clippy::unwrap_used"), "{text}");

    let without_fixed = Comparison {
        new: Vec::new(),
        known: 3,
        fixed: 0,
    };
    let text_no_fixed = format_comparison(&without_fixed);
    assert!(text_no_fixed.contains("no new findings"), "{text_no_fixed}");
    assert!(
        text_no_fixed.contains("3 already in lint-baseline.json"),
        "{text_no_fixed}"
    );
    assert!(
        !text_no_fixed.contains("shrink it with crawrad lint --update-baseline"),
        "{text_no_fixed}"
    );
}

/// Two findings of the same lint and message in one file are told apart by
/// their line's code: a new `unwrap()` ABOVE an old one is the one reported,
/// even though every old line moved down.
#[test]
fn the_line_s_code_tells_which_finding_is_new() {
    let old = finding(
        "src/main.rs",
        7,
        "clippy::unwrap_used",
        "used `unwrap()` on an `Option` value",
    );
    let baseline = Baseline::from_report(&report(vec![old.clone()]), |_| "a.unwrap()".to_string());
    let mut moved = old.clone();
    moved.line = 11;
    let added = finding(
        "src/main.rs",
        2,
        "clippy::unwrap_used",
        "used `unwrap()` on an `Option` value",
    );
    let code = |f: &Finding| match f.line {
        2 => "text.chars().next().unwrap()".to_string(),
        _ => "a.unwrap()".to_string(),
    };
    let cmp = baseline.compare(&report(vec![added.clone(), moved]), code);
    assert_eq!(
        cmp.new,
        vec![added],
        "the new line is blamed, not the old one"
    );
    assert_eq!((cmp.known, cmp.fixed), (1, 0));
}

/// The code comes from the crate's own files, trimmed, each file read once;
/// a file or a line that is not there gives an empty code.
#[test]
fn code_in_reads_the_finding_s_line() {
    let dir = std::env::temp_dir().join(format!("crawrad_code_in_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("src/main.rs"),
        "fn main() {\n    let x = y.unwrap();\n}\n",
    )
    .unwrap();
    let mut code = code_in(&dir);
    assert_eq!(
        code(&finding("src/main.rs", 2, "l", "m")),
        "let x = y.unwrap();"
    );
    assert_eq!(code(&finding("src/main.rs", 99, "l", "m")), "");
    assert_eq!(code(&finding("src/none.rs", 1, "l", "m")), "");
    std::fs::remove_dir_all(&dir).unwrap();
}
