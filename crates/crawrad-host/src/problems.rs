//! The Problems panel: the last build's errors and warnings, one flat list.
//!
//! Errors first, then warnings, each in file and line order. A filter chip
//! narrows the list, and the `Output` chip swaps it for the build's full log.
//! When the app Run started panics, its panics lead the list: the
//! message, the spot, and the project's own backtrace frames.
//! Pure model in the domain crate; the shell only draws the rows.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::navigation::Place;
use crawrad_project::panic_report::{FrameOrigin, PanicSite, SourceSpot};

/// The frame groups under a panic, in the order they are shown, each with the
/// heading that says what it is. Their order is the whole point of #152: the
/// person's own code is read first, and nothing is thrown away to get it
/// there.
const GROUPS: [(FrameOrigin, &str); 3] = [
    (FrameOrigin::Theirs, "CALLED FROM (YOUR CODE)"),
    (FrameOrigin::Elsewhere, "IN DEPENDENCIES AND THE TOOLCHAIN"),
    (
        FrameOrigin::Unplaced,
        "NAMED BUT NOT PLACED \u{2014} a Debug Run gives these a line",
    ),
];

pub use crawrad_project::diagnostics_model::{Diagnostic, DiagnosticLocation, Severity};

/// What the list shows: every problem, one severity, or the build's log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    #[default]
    All,
    Errors,
    Warnings,
    Panics,
    Output,
}

/// One row of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    /// A diagnostic: `index` is its position in [`Problems::items`].
    Problem {
        index: usize,
        severity: Severity,
        message: String,
        place: String,
        code: String,
        /// What the fix cargo is sure of does (#167), or empty without one.
        fix: String,
    },
    /// A panic of the app: `site` is its position in [`Problems::panics`].
    Panic {
        site: usize,
        message: String,
        place: String,
        meta: String,
    },
    /// A quiet line between a panic's rows (`Called from (your code)`).
    Heading { text: String },
    /// One of the project's backtrace frames under a panic.
    Frame {
        site: usize,
        frame: usize,
        function: String,
        place: String,
    },
    /// A line of the build's full output.
    Output { line: String },
}

impl Row {
    /// The icon the row wears: `Some(true)` the error glyph, `Some(false)` the
    /// warning triangle (a panic wears it in red), `None` no icon.
    pub fn error_icon(&self) -> Option<bool> {
        match self {
            Self::Problem { severity, .. } => Some(*severity == Severity::Error),
            Self::Panic { .. } => Some(false),
            _ => None,
        }
    }

    /// Each label of the row's template, by its path, and the text it shows.
    pub fn labels(&self) -> Vec<(&'static str, String)> {
        match self.clone() {
            Self::Problem {
                message,
                place,
                code,
                fix,
                ..
            } => vec![
                ("face.message", message),
                ("face.place", place),
                ("face.code", code),
                ("face.fix.label", fix),
            ],
            Self::Panic {
                message,
                place,
                meta,
                ..
            } => vec![
                ("face.text.head.message", message),
                ("face.text.head.place", place),
                ("face.text.meta", meta),
            ],
            Self::Frame {
                function, place, ..
            } => vec![("face.function", function), ("face.place", place)],
            Self::Heading { text } | Self::Output { line: text } => vec![("line", text)],
        }
    }

    /// The list template that draws this row.
    pub fn template(&self) -> &'static str {
        match self {
            Self::Problem {
                severity: Severity::Error,
                ..
            } => "ProblemError",
            Self::Problem { .. } => "ProblemWarning",
            Self::Panic { .. } => "ProblemPanic",
            Self::Heading { .. } => "ProblemHeading",
            Self::Frame { .. } => "ProblemFrame",
            Self::Output { .. } => "ProblemOutput",
        }
    }
}

/// The panel's state: the diagnostics, the filter, why the run stopped, and the log.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Problems {
    /// Errors first, then warnings, by file and line: the build's, and what the
    /// language server says beside it.
    pub items: Vec<Diagnostic>,
    built: Vec<Diagnostic>,
    heard: Vec<Diagnostic>,
    pub filter: Filter,
    /// Why the last build stopped (`Run stopped: the build failed — …`), or empty.
    pub reason: String,
    /// The panics of the app the last Run started, newest run only.
    pub panics: Vec<PanicSite>,
    /// The last build's full output, shown by the `Output` chip.
    pub log: Vec<String>,
    /// The folder cargo's relative paths start from.
    pub root: Option<PathBuf>,
    /// The rows the list drew, with their rectangles, for MCP.
    pub rects: Vec<(usize, [f64; 4])>,
}

impl Problems {
    /// Takes a build's diagnostics; `root` is the folder their paths are relative to.
    pub fn populate(&mut self, diagnostics: &[Diagnostic], root: Option<&Path>) {
        self.built = diagnostics.to_vec();
        self.panics.clear();
        if self.filter == Filter::Panics {
            self.filter = Filter::All;
        }
        self.root = root.map(Path::to_path_buf);
        self.join();
    }

    /// Takes what the language server says of every file, in the place of what it
    /// said before; `root` is the folder the rows name the files from. Whether the
    /// list changed.
    pub fn hear(
        &mut self,
        said: Vec<(PathBuf, crawrad_lsp::Diagnostic)>,
        root: Option<&Path>,
    ) -> bool {
        self.root = self.root.take().or(root.map(Path::to_path_buf));
        let mut heard: Vec<Diagnostic> = Vec::new();
        for (file, d) in said {
            let d = from_server(file, d, root);
            if !heard.iter().any(|h| same_problem(h, &d)) {
                heard.push(d);
            }
        }
        let new = heard != self.heard;
        // What the server said and takes back is right again, whatever the build said
        let in_list = |list: &[Diagnostic], b: &Diagnostic| list.iter().any(|d| same_problem(d, b));
        let (before, now) = (&self.heard, &heard);
        self.built
            .retain(|b| in_list(now, b) || !in_list(before, b));
        self.heard = heard;
        if new {
            self.join();
        }
        new
    }

    /// The build and the server often say the same: it is one problem.
    fn join(&mut self) {
        let told = |d: &&Diagnostic| !self.built.iter().any(|b| same_problem(b, d));
        let mut items = self.built.clone();
        items.extend(self.heard.iter().filter(told).cloned());
        items.sort_by_key(|d| {
            let at = d.location.as_ref();
            (
                d.severity,
                at.map(|l| l.file.clone()),
                at.map(|l| (l.line, l.column)),
            )
        });
        self.items = items;
    }

    /// What the list shows, for MCP: each row's words, and where it was drawn.
    pub fn json(&self) -> serde_json::Value {
        let row = |(i, row): (usize, &Row)| {
            let words: Vec<String> = row.labels().into_iter().map(|(_, text)| text).collect();
            let rect = self.rects.iter().find(|(at, _)| *at == i).map(|(_, r)| r);
            serde_json::json!({
                "error": row.error_icon(),
                "words": words.iter().filter(|w| !w.is_empty()).collect::<Vec<_>>(),
                "rect": rect,
            })
        };
        serde_json::json!({
            "errors": self.error_count(),
            "warnings": self.warning_count(),
            "reason": self.reason,
            "rows": self.rows().iter().enumerate().map(row).collect::<Vec<_>>(),
        })
    }

    /// The app ended in `panics`: they lead the list, the `Full output` chip
    /// shows its stderr, and the reason says the Run stopped.
    pub fn show_panics(&mut self, panics: Vec<PanicSite>, stderr: &str, root: &Path) {
        self.panics = panics;
        self.log = stderr.lines().map(str::to_string).collect();
        self.root = Some(root.to_path_buf());
        self.filter = Filter::Panics;
        self.reason = "The app panicked \u{2014} Run stopped".to_string();
    }

    fn count(&self, severity: Severity) -> usize {
        self.items.iter().filter(|d| d.severity == severity).count()
    }

    pub fn error_count(&self) -> usize {
        self.count(Severity::Error)
    }

    pub fn warning_count(&self) -> usize {
        self.count(Severity::Warning)
    }

    /// The errors and the warnings of the list.
    pub fn totals(&self) -> (usize, usize) {
        (self.error_count(), self.warning_count())
    }

    /// The errors and the warnings of the list in each file that has one, by the key the
    /// Explorer knows it by.
    pub fn by_file(&self) -> Vec<(String, usize, usize)> {
        let mut files = std::collections::BTreeMap::<String, (usize, usize)>::new();
        for one in &self.items {
            let Some(at) = &one.location else { continue };
            let file = match &self.root {
                Some(root) => root.join(&at.file),
                None => at.file.clone(),
            };
            let (errors, warnings) = files
                .entry(crawrad_lsp::client::file_key(&file))
                .or_default();
            match one.severity {
                Severity::Error => *errors += 1,
                Severity::Warning => *warnings += 1,
            }
        }
        let each = files.into_iter();
        each.map(|(file, (errors, warnings))| (file, errors, warnings))
            .collect()
    }

    /// `1 error, 2 warnings`, or `No problems`.
    pub fn summary(&self) -> String {
        let plural = |n: usize, word: &str| match n {
            1 => format!("1 {word}"),
            _ => format!("{n} {word}s"),
        };
        match (self.error_count(), self.warning_count()) {
            (0, 0) => "No problems".to_string(),
            (e, 0) => plural(e, "error"),
            (0, w) => plural(w, "warning"),
            (e, w) => format!("{}, {}", plural(e, "error"), plural(w, "warning")),
        }
    }

    /// The line that says why a failed build stopped, as the mockup words it.
    pub fn stop_text(&self, run: bool, elapsed: Duration) -> String {
        let what = match run {
            true => "Run stopped: the build failed",
            false => "Build failed",
        };
        let seconds = elapsed.as_secs_f64();
        format!("{what} \u{2014} {} \u{00b7} {seconds:.1} s", self.summary())
    }

    /// A filter chip's text (`Errors 2`) and whether it is the active filter.
    pub fn chip(&self, filter: Filter) -> (String, bool) {
        let text = match filter {
            Filter::All => format!("All {}", self.items.len()),
            Filter::Errors => format!("Errors {}", self.error_count()),
            Filter::Warnings => format!("Warnings {}", self.warning_count()),
            Filter::Panics => format!("Panics {}", self.panics.len()),
            Filter::Output => "Full output".to_string(),
        };
        (text, self.filter == filter)
    }

    /// Picks a filter; picking the active one again goes back to all.
    pub fn set_filter(&mut self, filter: Filter) {
        self.filter = match self.filter == filter {
            true => Filter::All,
            false => filter,
        };
    }

    pub fn rows(&self) -> Vec<Row> {
        if self.filter == Filter::Output {
            let line = |l: &String| Row::Output { line: l.clone() };
            return self.log.iter().map(line).collect();
        }
        let shown = |d: &Diagnostic| match self.filter {
            Filter::Errors => d.severity == Severity::Error,
            Filter::Warnings => d.severity == Severity::Warning,
            _ => true,
        };
        let row = |(index, d): (usize, &Diagnostic)| Row::Problem {
            index,
            severity: d.severity,
            message: detail(d),
            place: d.location.as_ref().map(place_text).unwrap_or_default(),
            code: code_of(d),
            fix: sure_fix(d)
                .map(|f| format!("Fix: {}", f.what))
                .unwrap_or_default(),
        };
        let mut rows = match self.filter {
            Filter::All | Filter::Panics => self.panic_rows(),
            _ => Vec::new(),
        };
        if self.filter == Filter::Panics {
            return rows;
        }
        let items = self.items.iter().enumerate().filter(|(_, d)| shown(d));
        rows.extend(items.map(row));
        rows
    }

    /// Each panic, then its frames in three groups: the person's own first,
    /// then the libraries, then the ones the build did not place (#152).
    ///
    /// Every frame the backtrace gave is here. What stood before showed only
    /// the person's own and then said the rest were "hidden — see Full
    /// output", which in two ordinary cases left them with nothing: a panic
    /// raised inside a library has no frame of theirs at the top, and a
    /// release Run places no frame at all.
    fn panic_rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        for (site, p) in self.panics.iter().enumerate() {
            // The caller shown beside the thread is the first frame that is
            // THEIRS, never simply the first: in a library panic the first
            // frame is `std::panicking::panic_handler`, which tells nobody
            // anything.
            let caller = p.theirs_first().map(|f| short_function(&f.function));
            rows.push(Row::Panic {
                site,
                message: p.message.lines().next().unwrap_or_default().to_string(),
                place: spot_text(&p.spot),
                meta: match caller {
                    Some(f) => format!("thread '{}' \u{00b7} {f}", p.thread),
                    None => format!("thread '{}'", p.thread),
                },
            });
            for (origin, heading) in GROUPS {
                let group = p.frames_of(origin);
                if group.is_empty() {
                    continue;
                }
                rows.push(Row::Heading {
                    text: heading.to_string(),
                });
                rows.extend(group.into_iter().map(|(frame, f)| Row::Frame {
                    site,
                    frame,
                    function: f.function.clone(),
                    place: f.spot.as_ref().map(spot_text).unwrap_or_default(),
                }));
            }
        }
        rows
    }

    /// Where a click on `row` goes, if anywhere.
    pub fn row_place(&self, row: &Row) -> Option<Place> {
        match *row {
            Row::Problem { index, .. } => self.place(index),
            Row::Panic { site, .. } => self.panic_place(site, None),
            Row::Frame { site, frame, .. } => self.panic_place(site, Some(frame)),
            _ => None,
        }
    }

    /// The marks the panics leave on `file`: 0-based line and byte, and the
    /// message the editor writes at the end of that line.
    pub fn panic_marks(&self, file: &Path) -> Vec<(usize, usize, String)> {
        (0..self.panics.len())
            .filter_map(|site| {
                let at = self.panic_place(site, None)?;
                let first = self.panics[site].message.lines().next().unwrap_or_default();
                (at.file == file).then(|| (at.line, at.byte, format!("panicked: {first}")))
            })
            .collect()
    }

    /// Where a click on a panic (`frame: None`) or one of its frames goes.
    pub fn panic_place(&self, site: usize, frame: Option<usize>) -> Option<Place> {
        let p = self.panics.get(site)?;
        let spot = match frame {
            // A frame the build did not place has nowhere to go, and a click
            // that silently does nothing is better than one that opens the
            // wrong line.
            Some(i) => p.frames.get(i)?.spot.as_ref()?,
            None => &p.spot,
        };
        let root = self.root.as_deref().unwrap_or(Path::new("."));
        Some(Place {
            file: spot.resolve(root, root)?,
            line: (spot.line as usize).saturating_sub(1),
            byte: (spot.column as usize).saturating_sub(1),
        })
    }

    /// **The problem `index` after its fix** (#167): the file, its text with
    /// the fix made, and what the fix did. `text_of` gives the file's text as
    /// the person has it -- the editor's buffer when it is open, else the disk.
    ///
    /// Only a fix cargo called machine applicable is made: the others are
    /// offers to read, and one with a placeholder writes `todo!()` into the
    /// code.
    ///
    /// # Errors
    ///
    /// There is no such fix, it reaches into more than one file, the file
    /// cannot be read, or its edits no longer fit the text.
    pub fn fixed(
        &self,
        index: usize,
        text_of: impl FnOnce(&Path) -> Option<String>,
    ) -> Result<(PathBuf, String, String), String> {
        let fix = (self.items.get(index))
            .and_then(sure_fix)
            .ok_or("cargo offered no fix it is sure of for this one")?;
        let file = match fix.edits.first().map(|e| &e.file) {
            Some(f) if fix.edits.iter().all(|e| &e.file == f) => f.clone(),
            _ => {
                return Err(
                    "this fix reaches into more than one file: apply it with cargo fix".into(),
                );
            }
        };
        let file = match &self.root {
            Some(root) if file.is_relative() => root.join(file),
            _ => file,
        };
        let text = text_of(&file).ok_or_else(|| format!("cannot read {}", file.display()))?;
        let fixed = crawrad_project::diagnostics_model::applied(&text, &fix.edits)?;
        Ok((file, fixed, fix.what.clone()))
    }

    /// **Makes problem `index`'s fix** where the person's text is: answers
    /// the new text when the file is `in_view` -- the editor replaces its
    /// buffer, one undo step -- else writes the disk, and always says what
    /// happened. A file with unsaved changes in another tab is left alone:
    /// writing the disk under it would be overwritten by the next save.
    pub fn fix(
        &self,
        index: usize,
        text_of: impl FnOnce(&Path) -> Option<String>,
        in_view: Option<&Path>,
        unsaved: impl FnOnce(&Path) -> bool,
    ) -> (Option<String>, String) {
        let (file, text, what) = match self.fixed(index, text_of) {
            Ok(done) => done,
            Err(why) => return (None, why),
        };
        if in_view.is_some_and(|v| crate::references::same_file(v, &file)) {
            return (Some(text), format!("Fixed: {what}"));
        }
        if unsaved(&file) {
            return (
                None,
                format!("{} has unsaved changes: open it, then Fix", file.display()),
            );
        }
        match crawrad_os::safe_file::write(&file, text) {
            Ok(()) => (
                None,
                format!("Fixed: {what} -- build again to refresh the list"),
            ),
            Err(e) => (None, format!("cannot write {}: {e}", file.display())),
        }
    }

    /// Where a click on the problem `index` goes: 0-based line and column.
    pub fn place(&self, index: usize) -> Option<Place> {
        let at = self.items.get(index)?.location.as_ref()?;
        let file = match &self.root {
            Some(root) if at.file.is_relative() => root.join(&at.file),
            _ => at.file.clone(),
        };
        Some(Place {
            file,
            line: at.line.saturating_sub(1),
            byte: at.column.saturating_sub(1),
        })
    }
}

/// A problem the language server told, as the build would have told it.
fn from_server(file: PathBuf, d: crawrad_lsp::Diagnostic, root: Option<&Path>) -> Diagnostic {
    let error = d.severity == Some(crawrad_lsp::DiagnosticSeverity::Error);
    let level = if error { "error" } else { "warning" };
    let code = d.code.map(|code| format!("[{code}]")).unwrap_or_default();
    let at = d.range.start;
    Diagnostic {
        severity: if error {
            Severity::Error
        } else {
            Severity::Warning
        },
        rendered: format!("{level}{code}: {}", d.message),
        message: explained(&d.message),
        location: Some(DiagnosticLocation {
            file: root.map_or(file.clone(), |root| under(root, &file)),
            line: at.line as usize + 1,
            column: at.character as usize + 1,
        }),
        lint: None,
        fixes: Vec::new(),
    }
}

/// The message with the line that explains it, as cargo's row has it:
/// `mismatched types: expected i32, found &str`.
fn explained(message: &str) -> String {
    let mut lines = message.lines();
    let first = lines.next().unwrap_or_default();
    let next = lines.next().map(str::trim).filter(|l| {
        !l.is_empty() && !first.contains(':') && !l.starts_with(['`', '#', '\u{2502}'])
    });
    next.map_or(first.to_string(), |next| format!("{first}: {next}"))
}

/// `file` from `root` when it is in it, whatever way the two are written.
fn under(root: &Path, file: &Path) -> PathBuf {
    let plain = |p: &Path| crawrad_lsp::client::file_key(p);
    let (from, whole) = (plain(root), file.to_string_lossy());
    let inside = plain(file).starts_with(&format!("{}/", from.trim_end_matches('/')));
    let rest = whole.get(from.trim_end_matches('/').len() + 1..);
    match rest.filter(|_| inside) {
        Some(rest) => PathBuf::from(rest),
        None => file.to_path_buf(),
    }
}

/// Whether a server started for `server` knows nothing of the project in `root`.
pub fn another_project(server: Option<&Path>, root: &Path) -> bool {
    let key = |p: &Path| {
        crawrad_lsp::client::file_key(p)
            .trim_end_matches('/')
            .to_string()
    };
    server.is_none_or(|server| key(server) != key(root))
}

/// Whether two tellers mean one problem: the same line, and the same words or the
/// same code at the same column. The server and the compiler word one differently.
fn same_problem(a: &Diagnostic, b: &Diagnostic) -> bool {
    let place = |d: &Diagnostic| {
        let at = d.location.as_ref()?;
        Some((crawrad_lsp::client::file_key(&at.file), at.line))
    };
    let column = |d: &Diagnostic| d.location.as_ref().map(|at| at.column);
    // The server's row has the explanation after the same words
    let words = |d: &Diagnostic| d.message.lines().next().unwrap_or_default().to_string();
    let (said, told) = (words(a), words(b));
    let same_words = said.starts_with(&told) || told.starts_with(&said);
    let code = code_of(a);
    let same_code = !code.is_empty() && code == code_of(b) && column(a) == column(b);
    a.severity == b.severity && place(a) == place(b) && (same_code || same_words)
}

/// The first fix cargo is sure of, if it offered one.
fn sure_fix(d: &Diagnostic) -> Option<&crawrad_project::diagnostics_model::Fix> {
    d.fixes.iter().find(|f| f.sure)
}

/// A panic's spot as the row shows it, with forward slashes.
fn spot_text(spot: &SourceSpot) -> String {
    let label = spot.label().replace('\\', "/");
    label
        .strip_prefix("./")
        .map(str::to_string)
        .unwrap_or(label)
}

/// `FormMain::divide` from `calc::form_main::FormMain::divide`.
fn short_function(path: &str) -> String {
    let parts: Vec<&str> = path.split("::").collect();
    parts[parts.len().saturating_sub(2)..].join("::")
}

/// `src/main.rs:8:20`, with forward slashes on every system.
fn place_text(at: &DiagnosticLocation) -> String {
    let file = at.file.to_string_lossy().replace('\\', "/");
    format!("{file}:{}:{}", at.line, at.column)
}

/// The message, and for a short one the primary label that explains it:
/// `mismatched types: expected i32, found &str`. Backticks go: the row is prose.
fn detail(d: &Diagnostic) -> String {
    let message = d.message.lines().next().unwrap_or("").trim();
    let label = primary_label(&d.rendered);
    let label = label.filter(|l| !message.contains(':') && !l.starts_with("help"));
    let text = match label {
        Some(l) => format!("{message}: {l}"),
        None => message.to_string(),
    };
    text.replace('`', "")
}

/// The text after the `^^^` marks in cargo's rendered message.
fn primary_label(rendered: &str) -> Option<String> {
    rendered.lines().find_map(|l| {
        let after = l.split_once('|')?.1;
        let at = after.rfind('^')?;
        let text = after[at + 1..].trim();
        (!text.is_empty()).then(|| text.to_string())
    })
}

/// `E0308` from `error[E0308]`, or the lint name from `#[warn(unused_variables)]`.
fn code_of(d: &Diagnostic) -> String {
    let first = d.rendered.lines().next().unwrap_or("");
    if let Some((level, rest)) = first.split_once('[')
        && matches!(level, "error" | "warning")
        && let Some((code, _)) = rest.split_once(']')
    {
        return code.to_string();
    }
    let lint = d.rendered.split_once("#[warn(");
    let lint = lint.and_then(|(_, r)| r.split_once(")]"));
    lint.map(|(name, _)| name.to_string()).unwrap_or_default()
}

#[cfg(test)]
#[path = "test/problems/test.rs"]
mod tests;
