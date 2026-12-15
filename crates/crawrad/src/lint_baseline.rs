//! Lint baseline for `crawrad lint`, so an existing project's CI fails only on new findings.
//!
//! A finding is keyed by `(file, lint, message, code)`, where `code` is the
//! text of the finding's line, trimmed -- never by its line NUMBER. Adding or
//! removing lines above an existing finding shifts its number without making
//! it a new problem. The code is what tells two findings of the same lint and
//! message in one file apart: without it, a new `unwrap()` above an old one
//! counted right but blamed the OLD line. Editing the line of a finding makes
//! it new: whoever touches it owns it.
//!
//! For each key, the baseline stores how many times that finding appeared.
//! When comparing a new [`LintReport`] against a [`Baseline`], the first
//! `baseline count` occurrences of a key are counted as `known`, any further
//! occurrences are reported as `new` (with their current line numbers kept
//! intact for display), and any shortfall relative to the baseline is summed
//! into `fixed`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::lint::{Finding, LintReport};

/// `(file, lint, message, code)`: what identifies a finding across edits.
type Key = (String, String, String, String);

fn key_of(finding: &Finding, code: &mut impl FnMut(&Finding) -> String) -> Key {
    (
        finding.file.clone(),
        finding.lint.clone(),
        finding.message.clone(),
        code(finding),
    )
}

/// The trimmed text of each finding's line, read from the files under `root`
/// (each file read once); empty when the file or the line is not there.
pub fn code_in(root: &Path) -> impl FnMut(&Finding) -> String + '_ {
    let mut files: BTreeMap<String, Vec<String>> = BTreeMap::new();
    move |finding: &Finding| {
        let lines = files.entry(finding.file.clone()).or_insert_with(|| {
            std::fs::read_to_string(root.join(&finding.file))
                .map(|text| text.lines().map(str::to_string).collect())
                .unwrap_or_default()
        });
        finding
            .line
            .checked_sub(1)
            .and_then(|i| lines.get(i))
            .map(|l| l.trim().to_string())
            .unwrap_or_default()
    }
}

/// `1 new finding`, `3 new findings`.
fn findings(n: usize, kind: &str) -> String {
    let noun = if n == 1 { "finding" } else { "findings" };
    format!("{n} {kind} {noun}")
}

/// Default filename for the lint baseline inside a crate root.
pub const BASELINE_FILE: &str = "lint-baseline.json";

/// Recorded counts of known lint findings, keyed by `(file, lint, message, code)`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Baseline {
    counts: BTreeMap<Key, usize>,
}

/// Result of comparing a [`LintReport`] against a [`Baseline`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    /// Findings not covered by the baseline, in report order.
    pub new: Vec<Finding>,
    /// Number of findings already accounted for by the baseline.
    pub known: usize,
    /// Number of baseline findings no longer present in the report.
    pub fixed: usize,
}

impl Baseline {
    /// Builds a baseline by counting each key in `report`; `code` gives a
    /// finding's line text ([`code_in`] reads it from the crate).
    pub fn from_report(report: &LintReport, mut code: impl FnMut(&Finding) -> String) -> Self {
        let mut counts = BTreeMap::new();
        for finding in &report.findings {
            *counts.entry(key_of(finding, &mut code)).or_default() += 1;
        }
        Self { counts }
    }

    /// Serializes the baseline as pretty-printed JSON in sorted key order, ending with a newline.
    pub fn to_json(&self) -> String {
        let entries: Vec<serde_json::Value> = self
            .counts
            .iter()
            .map(|((file, lint, message, code), count)| {
                serde_json::json!({
                    "file": file,
                    "lint": lint,
                    "message": message,
                    "code": code,
                    "count": count,
                })
            })
            .collect();
        let root = serde_json::json!({
            "version": 1,
            "findings": entries,
        });
        let mut out = serde_json::to_string_pretty(&root).unwrap_or_default();
        out.push('\n');
        out
    }

    /// Parses a baseline from JSON text.
    ///
    /// # Errors
    ///
    /// Returns an error if `text` is not valid JSON of the expected shape or if
    /// `version` is not `1`.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| format!("invalid lint baseline JSON: {e}"))?;
        let obj = value
            .as_object()
            .ok_or_else(|| "lint baseline must be a JSON object".to_string())?;
        let version = obj
            .get("version")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| "lint baseline is missing integer `version`".to_string())?;
        if version != 1 {
            return Err(format!(
                "lint baseline version {version} is not 1: write it again with crawrad lint --update-baseline"
            ));
        }
        let findings = obj
            .get("findings")
            .and_then(|v| v.as_array())
            .ok_or_else(|| "lint baseline is missing `findings` array".to_string())?;

        let mut counts = BTreeMap::new();
        for item in findings {
            let entry = item
                .as_object()
                .ok_or_else(|| "lint baseline finding must be a JSON object".to_string())?;
            let file = entry
                .get("file")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "lint baseline finding is missing string `file`".to_string())?;
            let lint = entry
                .get("lint")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "lint baseline finding is missing string `lint`".to_string())?;
            let message = entry
                .get("message")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "lint baseline finding is missing string `message`".to_string())?;
            let count_u64 = entry
                .get("count")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "lint baseline finding is missing integer `count`".to_string())?;
            let count = usize::try_from(count_u64)
                .map_err(|_| "lint baseline finding `count` is too large".to_string())?;
            // `code` may be absent: an empty code still keys the finding.
            let code = entry
                .get("code")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            let key = (
                file.to_string(),
                lint.to_string(),
                message.to_string(),
                code.to_string(),
            );
            *counts.entry(key).or_default() += count;
        }

        Ok(Self { counts })
    }

    /// Returns the total number of findings recorded in the baseline.
    pub fn len(&self) -> usize {
        self.counts.values().sum()
    }

    /// Returns `true` when the baseline records no findings.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Compares `report` against this baseline, classifying findings as `known`, `new`, or `fixed`.
    pub fn compare(
        &self,
        report: &LintReport,
        mut code: impl FnMut(&Finding) -> String,
    ) -> Comparison {
        let mut seen: BTreeMap<Key, usize> = BTreeMap::new();
        let mut new = Vec::new();
        let mut known = 0usize;

        for finding in &report.findings {
            let key = key_of(finding, &mut code);
            let baseline_count = self.counts.get(&key).copied().unwrap_or(0);
            let count_so_far = seen.entry(key).or_default();
            if *count_so_far < baseline_count {
                known += 1;
            } else {
                new.push(finding.clone());
            }
            *count_so_far += 1;
        }

        let fixed = self
            .counts
            .iter()
            .map(|(key, &baseline_count)| {
                let report_count = seen.get(key).copied().unwrap_or(0);
                baseline_count.saturating_sub(report_count)
            })
            .sum();

        Comparison { new, known, fixed }
    }
}

/// Reads `root.join(BASELINE_FILE)`, returning `Ok(None)` if the file does not exist.
///
/// # Errors
///
/// Returns an error if the file exists but cannot be read or parsed as a valid baseline.
pub fn read(root: &Path) -> Result<Option<Baseline>, String> {
    let path = root.join(BASELINE_FILE);
    match std::fs::read_to_string(&path) {
        Ok(text) => Baseline::from_json(&text).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("cannot read {}: {e}", path.display())),
    }
}

/// Writes `baseline` to `root.join(BASELINE_FILE)` and returns the written path.
///
/// # Errors
///
/// Returns an error if writing the file fails.
pub fn write(root: &Path, baseline: &Baseline) -> Result<PathBuf, String> {
    let path = root.join(BASELINE_FILE);
    std::fs::write(&path, baseline.to_json())
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(path)
}

/// Renders a [`Comparison`] into human-readable report text.
pub fn format_comparison(comparison: &Comparison) -> String {
    let mut out = String::new();
    for finding in &comparison.new {
        let _ = writeln!(
            out,
            "{}:{}: {} [{}] {}",
            finding.file, finding.line, finding.level, finding.lint, finding.message
        );
    }
    if !comparison.new.is_empty() {
        out.push('\n');
    }

    if comparison.new.is_empty() {
        let _ = writeln!(out, "no new findings");
    } else {
        let _ = writeln!(out, "{}", findings(comparison.new.len(), "new"));
    }
    let _ = writeln!(out, "{} already in {BASELINE_FILE}", comparison.known);
    if comparison.fixed > 0 {
        let _ = writeln!(
            out,
            "{} fixed since the baseline: shrink it with crawrad lint --update-baseline",
            comparison.fixed
        );
    }

    if !comparison.new.is_empty() {
        let new_report = LintReport {
            findings: comparison.new.clone(),
        };
        let _ = writeln!(
            out,
            "\n{} by lint:",
            findings(new_report.findings.len(), "new")
        );
        for (lint, count) in new_report.by_lint() {
            let _ = writeln!(out, "  {count:>5}  {lint}");
        }
    }

    out
}

#[cfg(test)]
#[path = "test/lint_baseline/test.rs"]
mod tests;
