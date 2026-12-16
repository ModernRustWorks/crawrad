//! Team lint rules (`crawrad-rules.toml`), SARIF analyzers, and lint baseline
//! filtering for the IDE's Problems panel (#274).

use std::collections::BTreeMap;
use std::path::Path;

use crawrad::lint::{Finding, LintReport, run_analyzer};
use crawrad::lint_baseline::{self, code_in};
use crawrad::lint_rules::{check, read_analyzers, read_rules};
use crawrad_os::tasks::{TaskEvent, TaskId, TaskManager};
use crawrad_project::diagnostics_model::{Diagnostic, DiagnosticLocation, Severity};

/// Converts a lint [`Diagnostic`] with a location into a [`Finding`].
///
/// Returns `None` for non-lint diagnostics (such as compile errors) or
/// diagnostics without a source location.
pub fn finding_of(d: &Diagnostic, root: &Path) -> Option<Finding> {
    let lint = d.lint.as_deref()?;
    let loc = d.location.as_ref()?;
    let file = loc
        .file
        .strip_prefix(root)
        .unwrap_or(&loc.file)
        .to_string_lossy()
        .replace('\\', "/");
    Some(Finding {
        file,
        line: loc.line,
        level: d.severity.label().to_string(),
        lint: lint.to_string(),
        message: d.message.clone(),
    })
}

/// Converts a [`Finding`] into a [`Diagnostic`] for the Problems panel.
pub fn diagnostic_of(f: &Finding, root: &Path) -> Diagnostic {
    let severity = if f.level == "error" {
        Severity::Error
    } else {
        Severity::Warning
    };
    Diagnostic {
        severity,
        message: f.message.clone(),
        location: Some(DiagnosticLocation {
            file: root.join(&f.file),
            line: f.line,
            column: 1,
        }),
        rendered: format!(
            "{}: {} [{}]\n --> {}:{}",
            f.level, f.message, f.lint, f.file, f.line
        ),
        lint: Some(f.lint.clone()),
        fixes: Vec::new(),
    }
}

/// Runs team structural rules and external SARIF analyzers under `root`, merges
/// them with `cargo`'s diagnostics, and filters out lint findings already
/// recorded in `lint-baseline.json`.
///
/// # Errors
///
/// Returns an error if reading or parsing `crawrad-rules.toml`, checking
/// structural rules, or reading `lint-baseline.json` fails. An individual
/// analyzer failure is reported as a warning diagnostic instead of failing the
/// whole run.
pub fn complete(cargo: &[Diagnostic], root: &Path) -> Result<Vec<Diagnostic>, String> {
    let mut all = cargo.to_vec();

    let rules = read_rules(root)?;
    if !rules.is_empty() {
        for finding in check(root, &rules)? {
            all.push(diagnostic_of(&finding, root));
        }
    }

    let analyzers = read_analyzers(root)?;
    for analyzer in &analyzers {
        match run_analyzer(root, analyzer) {
            Ok(findings) => {
                for finding in findings {
                    all.push(diagnostic_of(&finding, root));
                }
            }
            Err(err) => {
                let message = format!("analyzer `{}` failed: {err}", analyzer.name);
                all.push(Diagnostic {
                    severity: Severity::Warning,
                    rendered: format!("warning: {message}"),
                    message,
                    location: None,
                    lint: None,
                    fixes: Vec::new(),
                });
            }
        }
    }

    if let Some(baseline) = lint_baseline::read(root)? {
        let findings: Vec<Finding> = all.iter().filter_map(|d| finding_of(d, root)).collect();
        let comparison = baseline.compare(&LintReport { findings }, code_in(root));
        let mut keep_counts: BTreeMap<(String, usize, String, String), usize> = BTreeMap::new();
        for f in comparison.new {
            *keep_counts
                .entry((f.file, f.line, f.lint, f.message))
                .or_default() += 1;
        }
        all.retain(|d| {
            let Some(f) = finding_of(d, root) else {
                return true;
            };
            let key = (f.file, f.line, f.lint, f.message);
            match keep_counts.get_mut(&key) {
                Some(n) if *n > 0 => {
                    *n -= 1;
                    true
                }
                _ => false,
            }
        });
    }

    all.sort_by_key(|d| d.severity);
    Ok(all)
}

/// Background runner for [`complete`], keeping only the latest started task.
pub struct TeamLints {
    tasks: TaskManager<Result<Vec<Diagnostic>, String>>,
    running: Option<(TaskId, Vec<Diagnostic>)>,
}

impl Default for TeamLints {
    fn default() -> Self {
        Self::new()
    }
}

impl TeamLints {
    /// Creates an idle [`TeamLints`] runner.
    pub fn new() -> Self {
        Self {
            tasks: TaskManager::new(),
            running: None,
        }
    }

    /// Starts computing team lints for `member` in the background, replacing any
    /// older running task. Does nothing when `member` is `None`.
    pub fn start(&mut self, member: Option<&Path>, cargo: &[Diagnostic]) {
        let Some(member) = member else {
            self.running = None;
            return;
        };
        let root = member.to_path_buf();
        let cargo_snapshot = cargo.to_vec();
        let cargo_for_task = cargo_snapshot.clone();
        let id = self.tasks.spawn("team_lints", move |reporter| {
            reporter.done(complete(&cargo_for_task, &root));
        });
        self.running = Some((id, cargo_snapshot));
    }

    /// Polls background task events and returns the finished diagnostics once.
    ///
    /// If the task fails, returns `cargo`'s diagnostics plus a single warning
    /// diagnostic so cargo's findings are never lost.
    pub fn pump(&mut self) -> Option<Vec<Diagnostic>> {
        let mut latest = None;
        for (id, event) in self.tasks.drain() {
            let outcome = match event {
                TaskEvent::Done(res) => res,
                TaskEvent::Failed(e) => Err(e),
                TaskEvent::Progress(_) => continue,
            };
            let Some((running_id, _)) = &self.running else {
                continue;
            };
            if *running_id != id {
                continue;
            }
            let (_, mut cargo) = self.running.take()?;
            match outcome {
                Ok(diags) => latest = Some(diags),
                Err(e) => {
                    let message = format!("team lints: {e}");
                    cargo.push(Diagnostic {
                        severity: Severity::Warning,
                        rendered: format!("warning: {message}"),
                        message,
                        location: None,
                        lint: None,
                        fixes: Vec::new(),
                    });
                    latest = Some(cargo);
                }
            }
        }
        latest
    }
}

#[cfg(test)]
#[path = "test/team_lints/test.rs"]
mod tests;
