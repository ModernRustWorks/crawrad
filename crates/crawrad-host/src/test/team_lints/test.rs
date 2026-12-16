use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use crawrad::lint::{Finding, LintReport};
use crawrad::lint_baseline::{self, Baseline, code_in};
use crawrad_project::diagnostics_model::{Diagnostic, DiagnosticLocation, Severity};

use super::{complete, diagnostic_of, finding_of};

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "crawrad_team_lints_{label}_{}_{}",
            std::process::id(),
            id
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(path.join("src")).expect("create temp crate src");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn write(&self, rel: &str, content: &str) {
        let full = self.path.join(rel);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).expect("create parent dir");
        }
        std::fs::write(full, content).expect("write temp file");
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[test]
fn finding_and_diagnostic_round_trip() {
    let root = Path::new("/workspace/my_crate");
    let finding = Finding {
        file: "src/main.rs".to_string(),
        line: 12,
        level: "warning".to_string(),
        lint: "clippy::unwrap_used".to_string(),
        message: "used `unwrap()` on an `Option` value".to_string(),
    };

    let diag = diagnostic_of(&finding, root);
    assert_eq!(diag.severity, Severity::Warning);
    assert_eq!(diag.lint.as_deref(), Some("clippy::unwrap_used"));
    assert_eq!(
        diag.location,
        Some(DiagnosticLocation {
            file: root.join("src/main.rs"),
            line: 12,
            column: 1,
        })
    );

    let back = finding_of(&diag, root).expect("round-trip finding");
    assert_eq!(back, finding);
}

#[test]
fn complete_adds_team_rule_finding_to_empty_cargo_list() {
    let dir = TempDir::new("rule_finding");
    dir.write(
        "crawrad-rules.toml",
        r#"[[rule]]
id = "team::no-println"
level = "warn"
message = "do not use println!"
macro = "println"
"#,
    );
    dir.write("src/main.rs", "fn main() {\n    println!(\"hello\");\n}\n");

    let diags = complete(&[], dir.path()).expect("complete");
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].severity, Severity::Warning);
    assert_eq!(diags[0].lint.as_deref(), Some("team::no-println"));
    assert_eq!(diags[0].message, "do not use println!");
    assert_eq!(
        diags[0].location.as_ref().map(|l| l.line),
        Some(2),
        "expected finding on line 2"
    );
}

#[test]
fn baseline_hides_known_finding_and_keeps_new_and_compile_errors() {
    let dir = TempDir::new("baseline");
    dir.write(
        "crawrad-rules.toml",
        r#"[[rule]]
id = "team::no-println"
level = "warn"
message = "do not use println!"
macro = "println"
"#,
    );
    dir.write("src/main.rs", "fn main() {\n    println!(\"old\");\n}\n");

    let initial = complete(&[], dir.path()).expect("initial complete");
    let report = LintReport {
        findings: initial
            .iter()
            .filter_map(|d| finding_of(d, dir.path()))
            .collect(),
    };
    assert_eq!(report.findings.len(), 1);

    let baseline = Baseline::from_report(&report, code_in(dir.path()));
    lint_baseline::write(dir.path(), &baseline).expect("write baseline");

    let after_baseline = complete(&[], dir.path()).expect("after baseline");
    assert!(
        after_baseline.is_empty(),
        "baselined finding should be hidden"
    );

    // Add a second, new println! while keeping the first one.
    dir.write(
        "src/main.rs",
        "fn main() {\n    println!(\"old\");\n    println!(\"new\");\n}\n",
    );

    let compile_error = Diagnostic {
        severity: Severity::Error,
        message: "mismatched types".to_string(),
        location: Some(DiagnosticLocation {
            file: dir.path().join("src/main.rs"),
            line: 1,
            column: 1,
        }),
        rendered: "error[E0308]: mismatched types".to_string(),
        lint: None,
        fixes: Vec::new(),
    };

    let with_new_and_error =
        complete(std::slice::from_ref(&compile_error), dir.path()).expect("with new and error");
    assert_eq!(with_new_and_error.len(), 2);
    assert!(
        with_new_and_error
            .iter()
            .any(|d| d.severity == Severity::Error && d.message == "mismatched types"),
        "compile error must always stay"
    );
    let new_lint = with_new_and_error
        .iter()
        .find(|d| d.lint.as_deref() == Some("team::no-println"))
        .expect("new println! finding should be shown");
    assert_eq!(
        new_lint.location.as_ref().map(|l| l.line),
        Some(3),
        "only the new println! on line 3 should remain"
    );
}

#[test]
fn missing_analyzer_command_adds_warning_and_keeps_other_findings() {
    let dir = TempDir::new("missing_analyzer");
    dir.write(
        "crawrad-rules.toml",
        r#"[[rule]]
id = "team::no-println"
level = "warn"
message = "do not use println!"
macro = "println"

[[analyzer]]
name = "missing-tool"
command = ["definitely_nonexistent_crawrad_analyzer_cmd"]
"#,
    );
    dir.write("src/main.rs", "fn main() {\n    println!(\"hello\");\n}\n");

    let diags = complete(&[], dir.path()).expect("complete");
    assert_eq!(diags.len(), 2);
    assert!(
        diags
            .iter()
            .any(|d| d.lint.as_deref() == Some("team::no-println")),
        "rule finding must remain intact"
    );
    let analyzer_warn = diags
        .iter()
        .find(|d| d.message.contains("analyzer `missing-tool` failed"))
        .expect("analyzer failure warning");
    assert_eq!(analyzer_warn.severity, Severity::Warning);
    assert!(analyzer_warn.location.is_none());
    assert!(analyzer_warn.lint.is_none());
}
