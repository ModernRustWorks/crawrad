//! `crawrad lint`: the project's lint findings, for a person or for CI (#167).
//!
//! It runs `cargo clippy`, which obeys the package's `[lints]` table -- the
//! same table the IDE's Lints page writes -- so the IDE, a terminal and CI
//! see the same findings. What it adds over cargo's own output is the count
//! per lint, which is the question a person deciding a setting asks: which
//! lints does this code trip, and how often.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::process::{Command, Stdio};

/// One finding, as cargo reported it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// Relative to the package, forward slashes.
    pub file: String,
    pub line: usize,
    /// `warning` or `error`.
    pub level: String,
    /// The lint, as cargo names it: `clippy::unwrap_used`, `unused_imports`.
    pub lint: String,
    pub message: String,
}

/// What a run found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LintReport {
    pub findings: Vec<Finding>,
}

impl LintReport {
    /// Each lint and how many times it was found, the most frequent first.
    pub fn by_lint(&self) -> Vec<(String, usize)> {
        let mut counted: BTreeMap<&str, usize> = BTreeMap::new();
        for f in &self.findings {
            *counted.entry(&f.lint).or_default() += 1;
        }
        let mut out: Vec<(String, usize)> = counted
            .into_iter()
            .map(|(k, n)| (k.to_string(), n))
            .collect();
        out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        out
    }
}

impl fmt::Display for LintReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for x in &self.findings {
            writeln!(
                f,
                "{}:{}: {} [{}] {}",
                x.file, x.line, x.level, x.lint, x.message
            )?;
        }
        if self.findings.is_empty() {
            return writeln!(f, "no lint findings");
        }
        writeln!(f, "\n{} findings by lint:", self.findings.len())?;
        for (lint, n) in self.by_lint() {
            writeln!(f, "  {n:>5}  {lint}")?;
        }
        Ok(())
    }
}

/// Whether a diagnostic's code names a lint -- `clippy::x`, `unused_imports`
/// -- and not a compiler error such as `E0308`, which no setting changes.
fn is_lint(code: &str) -> bool {
    let error_code =
        code.len() > 1 && code.starts_with('E') && code[1..].chars().all(|c| c.is_ascii_digit());
    !code.is_empty() && !error_code
}

/// **Reads `cargo clippy --message-format=json`**: one finding per lint
/// diagnostic, each place once -- a lint on code shared by the library and
/// its tests is reported by both builds, and counted twice it would lie.
pub fn findings_from_cargo_json(stdout: &str, root: &Path) -> LintReport {
    let mut findings = Vec::new();
    for line in stdout.lines() {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if value["reason"] != "compiler-message" {
            continue;
        }
        let message = &value["message"];
        let Some(lint) = message["code"]["code"].as_str().filter(|c| is_lint(c)) else {
            continue;
        };
        let primary = message["spans"]
            .as_array()
            .and_then(|spans| spans.iter().find(|s| s["is_primary"] == true));
        let Some(span) = primary else {
            continue;
        };
        let file = span["file_name"].as_str().unwrap_or_default();
        let file = Path::new(file)
            .strip_prefix(root)
            .unwrap_or(Path::new(file))
            .to_string_lossy()
            .replace('\\', "/");
        findings.push(Finding {
            file,
            line: span["line_start"].as_u64().unwrap_or_default() as usize,
            level: message["level"].as_str().unwrap_or("warning").to_string(),
            lint: lint.to_string(),
            message: message["message"].as_str().unwrap_or_default().to_string(),
        });
    }
    findings.sort();
    findings.dedup();
    LintReport { findings }
}

/// Runs `cargo clippy --all-targets` in `root` and reads what it found.
///
/// # Errors
///
/// cargo could not be run, or the build failed with no lint to show for it
/// -- a compile error, said in cargo's own words.
pub fn lint(root: &Path) -> Result<LintReport, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let mut command = Command::new(cargo);
    // As in `note::broken_links`: the IDE may run this, and without
    // `CREATE_NO_WINDOW` the cargo child opens a console window beside it.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let output = command
        .args(["clippy", "--all-targets", "--message-format=json"])
        .current_dir(root)
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("cannot run cargo clippy: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let report = findings_from_cargo_json(&stdout, root);
    if !output.status.success() && report.findings.is_empty() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let said = stderr
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("cargo clippy failed");
        return Err(said.trim().to_string());
    }
    Ok(report)
}

/// Runs [`lint`] and appends findings from any structural rules in
/// [`crate::lint_rules::RULES_FILE`].
///
/// # Errors
///
/// Returns an error if [`lint`] fails or if the rules file cannot be read or
/// parsed.
pub fn lint_with_rules(root: &Path) -> Result<LintReport, String> {
    let mut report = lint(root)?;
    let rules = crate::lint_rules::read_rules(root)?;
    if !rules.is_empty() {
        let custom = crate::lint_rules::check(root, &rules)?;
        report.findings.extend(custom);
        report.findings.sort();
        report.findings.dedup();
    }
    Ok(report)
}

#[cfg(test)]
#[path = "test/lint/test.rs"]
mod tests;
