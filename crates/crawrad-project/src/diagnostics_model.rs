//! **WHAT `cargo` RESPONDED**, as data — without UI.

use std::path::{Path, PathBuf};

use crawrad_note::note;
use serde::Deserialize;

// ------------------------------------------------------------------ the format

#[note("diagnostics-model-cargoline")]
#[derive(Deserialize)]
struct CargoLine {
    reason: String,
    message: Option<CargoMessage>,
}

#[derive(Deserialize)]
struct CargoMessage {
    level: String,
    message: String,
    rendered: Option<String>,
    #[serde(default)]
    spans: Vec<CargoSpan>,
    code: Option<CargoCode>,
    #[serde(default)]
    children: Vec<CargoMessage>,
}

/// The lint or error code cargo puts on a message, when it has one.
#[derive(Deserialize)]
struct CargoCode {
    code: String,
}

#[derive(Deserialize)]
struct CargoSpan {
    file_name: String,
    line_start: usize,
    column_start: usize,
    is_primary: bool,
    /// Byte offsets into the file, which is what an edit needs. Columns are
    /// counted in characters, and `café` makes those two different numbers.
    byte_start: usize,
    byte_end: usize,
    suggested_replacement: Option<String>,
    suggestion_applicability: Option<String>,
}

// --------------------------------------------------------------- the diagnostic

#[note("diagnostics-model-severity")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Comes first in list: what prevents running.
    Error,
    Warning,
}

impl Severity {
    #[note("diagnostics-model-severity-label")]
    pub fn label(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }

    fn from_level(level: &str) -> Option<Self> {
        match level {
            "error" => Some(Self::Error),
            "warning" => Some(Self::Warning),
            _ => None,
        }
    }
}

#[note("diagnostics-model-diagnosticlocation")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticLocation {
    pub file: PathBuf,
    /// Base 1, as cargo gives.
    pub line: usize,
    /// Base 1, in characters.
    pub column: usize,
}

#[note("diagnostics-model-diagnostic")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    pub location: Option<DiagnosticLocation>,
    pub rendered: String,
    /// The lint this came from, as cargo names it: `clippy::enum_glob_use`,
    /// `unused_imports`. `None` for anything that is not a lint -- a type
    /// error has a code like `E0308` and no level to set.
    pub lint: Option<String>,
    /// What cargo offered to do about it, if anything (#167).
    pub fixes: Vec<Fix>,
}

#[note("diagnostics-model-marks-in")]
pub fn marks_in(diags: &[Diagnostic], root: &Path, file: &Path) -> Vec<(usize, usize, bool)> {
    diags
        .iter()
        .filter_map(|d| {
            let at = d.location.as_ref()?;
            let error = d.severity == Severity::Error;
            same_file(&root.join(&at.file), file).then(|| {
                (
                    at.line.saturating_sub(1),
                    at.column.saturating_sub(1),
                    error,
                )
            })
        })
        .collect()
}

#[note("diagnostics-model-parse-diagnostics")]
pub fn parse_diagnostics(output: &str) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    let lines: Vec<&str> = output.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some(diag) = line_diagnostic(line) {
            found.push(diag);
            i += 1;
            continue;
        }

        let trimmed = line.trim();
        let is_error =
            trimmed.starts_with("error: ") && !trimmed.starts_with("error: could not compile");
        let is_warning = trimmed.starts_with("warning: ");

        if is_error || is_warning {
            let (severity, prefix) = if is_error {
                (Severity::Error, "error: ")
            } else {
                (Severity::Warning, "warning: ")
            };
            let mut rendered = line.to_string();
            let mut message = trimmed[prefix.len()..].trim().to_string();
            i += 1;
            while i < lines.len() {
                let next = lines[i];
                let next_t = next.trim();
                if next_t.is_empty()
                    || next_t.starts_with('{')
                    || next_t.starts_with("error: ")
                    || next_t.starts_with("warning: ")
                {
                    break;
                }
                if next_t.starts_with("Caused by:")
                    || next_t.starts_with("caused by:")
                    || next.starts_with("  ")
                    || next.starts_with('\t')
                {
                    rendered.push('\n');
                    rendered.push_str(next);
                    if next_t.starts_with("Caused by:") || next_t.starts_with("caused by:") {
                        message.push_str(": ");
                        message.push_str(next_t);
                    } else if message.ends_with(':') {
                        message.push(' ');
                        message.push_str(next_t);
                    } else {
                        message.push_str(": ");
                        message.push_str(next_t);
                    }
                    i += 1;
                } else {
                    break;
                }
            }
            found.push(Diagnostic {
                severity,
                message,
                location: None,
                rendered,
                // Read off rendered text, which carries neither the code
                // nor a suggestion. Cargo's JSON carries both, and that is
                // the path the panel uses.
                lint: None,
                fixes: Vec::new(),
            });
            continue;
        }

        i += 1;
    }
    found.sort_by_key(|d| d.severity);
    found
}

/// Appends parsed diagnostics from stderr to an existing list and sorts by severity.
pub fn append_diagnostics(diags: &mut Vec<Diagnostic>, stderr: &str) {
    diags.extend(parse_diagnostics(stderr));
    diags.sort_by_key(|d| d.severity);
}

fn line_diagnostic(line: &str) -> Option<Diagnostic> {
    let raw: CargoLine = serde_json::from_str(line).ok()?;
    if raw.reason != "compiler-message" {
        return None;
    }
    let m = raw.message?;
    let severity = Severity::from_level(&m.level)?;
    Some(Diagnostic {
        severity,
        message: plain_note_warning(m.message),
        location: location_from_span(&m.spans),
        rendered: m.rendered.unwrap_or_default(),
        lint: m
            .code
            .map(|code| code.code)
            .filter(|code| lint_of(code).is_some()),
        fixes: fixes_in(&m.children),
    })
}

/// The doc-note checks warn through a deprecated marker constant; show what
/// they mean instead of rustc's "use of deprecated constant `…`".
fn plain_note_warning(message: String) -> String {
    const MARKERS: [(&str, &str); 2] = [
        (
            "NOTE_NOT_RUSTDOC_STYLE`: ",
            "Doc note is not in rustdoc style: ",
        ),
        ("NOTE_SIGNATURE_CHANGED`: ", "Note is out of date: "),
    ];
    MARKERS
        .iter()
        .find_map(|(marker, plain)| {
            let at = message.find(marker)?;
            Some(format!("{plain}{}", &message[at + marker.len()..]))
        })
        .unwrap_or(message)
}

#[note("diagnostics-model-location-from-span")]
fn location_from_span(spans: &[CargoSpan]) -> Option<DiagnosticLocation> {
    let s = spans.iter().find(|s| s.is_primary)?;
    Some(DiagnosticLocation {
        file: PathBuf::from(&s.file_name),
        line: s.line_start,
        column: s.column_start,
    })
}

// ------------------------------------------------------------------- destination

#[note("diagnostics-model-destination")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destination {
    /// `<form>.rs` — user unit. Code tab, cursor on line.
    Unit { line: usize, column: usize },
    /// `<form>.designer.rs` — generated source.
    FormSource { line: usize, column: usize },
    /// Other member file.
    InMember { relative: PathBuf, line: usize },
    /// Outside member.
    Outside { path: PathBuf },
}

pub fn destination(
    location: &DiagnosticLocation,
    workspace_root: &Path,
    member: &Path,
    unit: Option<&Path>,
    designer: Option<&Path>,
) -> Destination {
    let full = workspace_root.join(&location.file);

    if unit.is_some_and(|u| same_file(&full, u)) {
        return Destination::Unit {
            line: location.line,
            column: location.column,
        };
    }
    if designer.is_some_and(|d| same_file(&full, d)) {
        return Destination::FormSource {
            line: location.line,
            column: location.column,
        };
    }
    match relative_to(&full, member) {
        Some(relative) => Destination::InMember {
            relative,
            line: location.line,
        },
        None => Destination::Outside { path: full },
    }
}

fn suffix_after(full: &Path, base: &Path) -> Option<PathBuf> {
    let mut c = full.components();
    for b in base.components() {
        let current = c.next()?;
        let (x, y) = (
            current.as_os_str().to_string_lossy(),
            b.as_os_str().to_string_lossy(),
        );
        let equal = if cfg!(windows) {
            x.eq_ignore_ascii_case(&y)
        } else {
            x == y
        };
        if !equal {
            return None;
        }
    }
    Some(c.collect())
}

#[note("diagnostics-model-same-file")]
pub fn same_file(a: &Path, b: &Path) -> bool {
    suffix_after(a, b).is_some_and(|r| r.as_os_str().is_empty())
}

fn relative_to(full: &Path, base: &Path) -> Option<PathBuf> {
    suffix_after(full, base).filter(|r| !r.as_os_str().is_empty())
}

// ------------------------------------------------------------------ artifacts

#[note("diagnostics-model-compiledartifact")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledArtifact {
    pub package_name: String,
    pub kind: Vec<String>,
    pub manifest_path: Option<PathBuf>,
    pub executable: Option<PathBuf>,
    pub filenames: Vec<PathBuf>,
}

#[derive(Deserialize)]
struct CargoArtifactLine {
    reason: String,
    manifest_path: Option<PathBuf>,
    target: Option<CargoArtifactTarget>,
    executable: Option<PathBuf>,
    #[serde(default)]
    filenames: Vec<PathBuf>,
}

#[derive(Deserialize)]
struct CargoArtifactTarget {
    name: String,
    #[serde(default)]
    kind: Vec<String>,
}

#[note("diagnostics-model-extract-artifacts")]
pub fn extract_artifacts(output: &str) -> Vec<CompiledArtifact> {
    let mut artifacts = Vec::new();
    for line in output.lines() {
        let l = line.trim();
        if l.starts_with('{')
            && l.ends_with('}')
            && let Ok(art) = serde_json::from_str::<CargoArtifactLine>(l)
            && art.reason == "compiler-artifact"
        {
            let (name, kind) = match art.target.as_ref() {
                Some(t) => (t.name.clone(), t.kind.clone()),
                None => (String::new(), Vec::new()),
            };
            artifacts.push(CompiledArtifact {
                package_name: name,
                kind,
                manifest_path: art.manifest_path,
                executable: art.executable,
                filenames: art.filenames,
            });
        }
    }
    artifacts
}

#[note("diagnostics-model-format-file-size")]
pub fn format_file_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

// -------------------------------------------------------------------- summary

#[note("diagnostics-model-summary")]
pub fn summary(diags: &[Diagnostic]) -> String {
    let count = |s: Severity| diags.iter().filter(|d| d.severity == s).count();
    let plural = |n: usize, name: &str| format!("{n} {name}{}", if n == 1 { "" } else { "s" });
    let mut parts = Vec::new();
    let errors = count(Severity::Error);
    if errors > 0 {
        parts.push(plural(errors, "error"));
    }
    let warnings = count(Severity::Warning);
    if warnings > 0 {
        parts.push(plural(warnings, "warning"));
    }
    parts.join("  ·  ")
}

/// Errors and warnings: the LSP's totals when it has them, else the build's
/// diagnostics, else `unmeasured` for both.
pub fn count_problems_or_diagnostics(
    lsp_totals: Option<(usize, usize)>,
    diags: Option<&[Diagnostic]>,
    unmeasured: &str,
) -> (String, String) {
    if let Some((e, w)) = lsp_totals {
        return (e.to_string(), w.to_string());
    }
    let Some(diags) = diags else {
        return (unmeasured.to_string(), unmeasured.to_string());
    };
    let errors = diags
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .count();
    let warnings = diags
        .iter()
        .filter(|d| d.severity == Severity::Warning)
        .count();
    (errors.to_string(), warnings.to_string())
}

#[cfg(test)]
#[path = "test/diagnostics_model/test.rs"]
mod tests;

// ------------------------------------------------------- findings by lint

#[note("diagnostics-model-lint-of")]
pub fn lint_of(code: &str) -> Option<(&str, &str)> {
    match code.split_once("::") {
        Some((tool, name)) => (!tool.is_empty() && !name.is_empty()).then_some((tool, name)),
        // `E0308`, `E0600`: a letter and digits, never a lint.
        None => {
            let error_code = code.starts_with('E')
                && code.len() > 1
                && code[1..].bytes().all(|byte| byte.is_ascii_digit());
            (!code.is_empty() && !error_code).then_some(("rust", code))
        }
    }
}

#[note("diagnostics-model-by-lint")]
pub fn by_lint(diags: &[Diagnostic]) -> Vec<(String, String, usize)> {
    let mut counted: Vec<(String, String, usize)> = Vec::new();
    for code in diags.iter().filter_map(|diag| diag.lint.as_deref()) {
        let Some((tool, name)) = lint_of(code) else {
            continue;
        };
        match counted
            .iter_mut()
            .find(|(had_tool, had_name, _)| had_tool == tool && had_name == name)
        {
            Some((_, _, how_many)) => *how_many += 1,
            None => counted.push((tool.to_string(), name.to_string(), 1)),
        }
    }
    // Stable, so a tie does not reshuffle the page between two runs over the
    // same findings.
    counted.sort_by_key(|(_, _, how_many)| std::cmp::Reverse(*how_many));
    counted
}

// ------------------------------------------------------------ the quick fix

/// **One piece of text to replace**, in byte offsets into one file (#167).
///
/// Bytes, not line and column, because cargo gives both and only one of them
/// survives `café`: a column is counted in characters, and an edit is made in
/// bytes. Taking the column would put the cut in the wrong place in every
/// file that has an accent in it before the finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    /// The file this cuts into.
    pub file: PathBuf,
    /// First byte to replace.
    pub from: usize,
    /// One past the last byte to replace.
    pub to: usize,
    /// What goes in its place; empty deletes.
    pub replacement: String,
}

#[note("diagnostics-model-fix")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fix {
    /// Cargo's own words for the offer: "remove the whole `use` item".
    pub what: String,
    /// The edits, which belong together.
    pub edits: Vec<Edit>,
    /// Cargo called every edit of it machine applicable.
    ///
    /// Only these can be applied without showing the person first. The
    /// others -- `MaybeIncorrect`, `HasPlaceholders` -- are offers to read,
    /// not to run: a placeholder fix writes `todo!()` into their code.
    pub sure: bool,
}

#[note("diagnostics-model-fixes-in")]
fn fixes_in(children: &[CargoMessage]) -> Vec<Fix> {
    children
        .iter()
        .filter_map(|child| {
            let edits: Vec<Edit> = child
                .spans
                .iter()
                .filter_map(|span| {
                    Some(Edit {
                        file: PathBuf::from(&span.file_name),
                        from: span.byte_start,
                        to: span.byte_end,
                        replacement: span.suggested_replacement.clone()?,
                    })
                })
                .collect();
            if edits.is_empty() {
                return None;
            }
            // Every edit, because a fix applied in half does not compile.
            let sure = child
                .spans
                .iter()
                .filter(|span| span.suggested_replacement.is_some())
                .all(|span| span.suggestion_applicability.as_deref() == Some("MachineApplicable"));
            Some(Fix {
                what: child.message.clone(),
                edits,
                sure,
            })
        })
        .collect()
}

#[note("diagnostics-model-applied")]
pub fn applied(text: &str, edits: &[Edit]) -> Result<String, String> {
    let mut order: Vec<&Edit> = edits.iter().collect();
    order.sort_by_key(|edit| std::cmp::Reverse(edit.from));

    // Every check against the ORIGINAL text, and all of them before the
    // first change. The offsets cargo gave describe the file it read, so
    // measuring a later edit against a text an earlier one has already
    // shortened asks the wrong question -- and answers it with the wrong
    // message, which is how this was found.
    let mut lowest = text.len();
    for edit in &order {
        if edit.from > edit.to || edit.to > text.len() {
            return Err(format!(
                "the fix reaches bytes {}..{} of a file that is {} bytes long, \
                 so the file on disk is not the one cargo read. Build again.",
                edit.from,
                edit.to,
                text.len()
            ));
        }
        if edit.to > lowest {
            return Err(
                "two parts of this fix cover the same text, so applying both would \
                 corrupt it. Show the fix instead of making it."
                    .to_string(),
            );
        }
        if !text.is_char_boundary(edit.from) || !text.is_char_boundary(edit.to) {
            return Err(format!(
                "the fix cuts bytes {}..{}, which falls inside a character. \
                 The file on disk is not the one cargo read.",
                edit.from, edit.to
            ));
        }
        lowest = edit.from;
    }

    let mut out = text.to_string();
    for edit in order {
        out.replace_range(edit.from..edit.to, &edit.replacement);
    }
    Ok(out)
}
