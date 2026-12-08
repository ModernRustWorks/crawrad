//! A panic of the user's app, read from its stderr: where it happened, why, and
//! the backtrace frames that are the project's own code.
//!
//! Both message shapes are read — the current `thread 'main' panicked at
//! src/x.rs:12:5:` with the message on the next line, and the older
//! `panicked at 'msg', src/x.rs:12:5` — and a backtrace (`RUST_BACKTRACE=1`)
//! adds the frames whose `at` line points into the project.

use std::path::{Path, PathBuf};

/// A place in a source file, as the panic wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceSpot {
    /// The path as written: relative to the workspace root, or absolute.
    pub file: String,
    pub line: u32,
    pub column: u32,
}

impl SourceSpot {
    /// The file on disk: the path itself when absolute, else under `root`,
    /// else under the `member` — the first that exists.
    pub fn resolve(&self, root: &Path, member: &Path) -> Option<PathBuf> {
        let p = Path::new(&self.file);
        if p.is_absolute() {
            return p.is_file().then(|| p.to_path_buf());
        }
        [root.join(p), member.join(p)]
            .into_iter()
            .find(|c| c.is_file())
    }

    /// `file:line:column`, as the panel shows it.
    pub fn label(&self) -> String {
        format!("{}:{}:{}", self.file, self.line, self.column)
    }
}

/// Whose code a frame is, which is what decides where it is shown (#152).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameOrigin {
    /// A file of the project: what the person wrote, or what the designer
    /// writes for them. Theirs either way, and it leads the list.
    Theirs,
    /// A dependency, the standard library or the toolchain. Present, and
    /// below: a panic in a library is still answered by the frame that
    /// called it, and hiding the library frame hides the reason.
    Elsewhere,
    /// A frame the backtrace names and does not place. A release build
    /// writes these: the function is there, the `at` line is not. Shown
    /// last, with what to do about it, because the name alone is still the
    /// only sight of the person's own code in such a trace.
    Unplaced,
}

/// One frame of the backtrace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// `crate::module::function`, as the backtrace names it.
    pub function: String,
    /// Where it is, when the backtrace says: a release build does not.
    pub spot: Option<SourceSpot>,
    pub origin: FrameOrigin,
}

/// One panic: the thread, the message, where, and the backtrace's frames.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanicSite {
    pub thread: String,
    pub message: String,
    pub spot: SourceSpot,
    /// Every frame the backtrace gave, in the order it gave them.
    pub frames: Vec<Frame>,
}

impl PanicSite {
    /// The status-bar line: `calc panicked: <first message line> — <spot>`.
    pub fn headline(&self, package: &str) -> String {
        let first = self.message.lines().next().unwrap_or_default();
        format!("{package} panicked: {first} — {}", self.spot.label())
    }

    /// The frames of one origin, in the backtrace's order, with their index.
    ///
    /// The index is into `frames` and not into the answer: a click has to
    /// find the frame again, and the list is drawn in groups.
    pub fn frames_of(&self, origin: FrameOrigin) -> Vec<(usize, &Frame)> {
        self.frames
            .iter()
            .enumerate()
            .filter(|(_, f)| f.origin == origin)
            .collect()
    }

    /// The first frame that is the person's own: the one that answers
    /// "where did this come from", in a panic raised inside a library.
    pub fn theirs_first(&self) -> Option<&Frame> {
        self.frames.iter().find(|f| f.origin == FrameOrigin::Theirs)
    }
}

/// `path:line:column` at the end of `text`, if it ends with one. A backtrace
/// frame writes only `path:line`; its column is then 1.
fn spot_at_end(text: &str) -> Option<SourceSpot> {
    let text = text.trim().trim_end_matches(':');
    let (rest, last) = text.rsplit_once(':')?;
    let last: u32 = last.parse().ok()?;
    let (file, line, column) = match rest.rsplit_once(':') {
        Some((file, line)) if line.parse::<u32>().is_ok() => (file, line.parse().ok()?, last),
        _ => (rest, last, 1),
    };
    let file = file.trim().to_string();
    (!file.is_empty()).then_some(SourceSpot { file, line, column })
}

/// A file the designer rewrites: a line in it is not a line to open.
fn is_generated(file: &str) -> bool {
    file.ends_with(".designer.rs")
}

/// A path the toolchain or a dependency owns, not the project.
fn is_outside(file: &str) -> bool {
    let f = file.replace('\\', "/");
    f.starts_with("/rustc/")
        || f.contains("/.cargo/registry/")
        || f.contains("/.cargo/git/")
        || f.contains("/.rustup/")
        || f.contains("/library/std/")
        || f.contains("/library/core/")
}

/// An absolute path outside `root`, or a toolchain path.
fn is_foreign(file: &str, root: &Path) -> bool {
    if is_outside(file) {
        return true;
    }
    let p = Path::new(file);
    let norm = |p: &Path| p.to_string_lossy().replace('\\', "/").to_lowercase();
    looks_absolute(file) && !norm(p).starts_with(&norm(root))
}

/// Whether a path in a backtrace is absolute, by its own shape.
///
/// Not `Path::is_absolute`, which answers for the machine ASKING. This text
/// was written by another process, and `C:\work\...` is absolute wherever it
/// is read. The standard library on Linux calls it relative, and that put a
/// dependency's frame in the person's own group when a Windows trace was
/// read on a Linux runner -- which is how CI found this.
fn looks_absolute(file: &str) -> bool {
    let f = file.replace('\\', "/");
    let bytes = f.as_bytes();
    f.starts_with('/') || matches!(bytes, [drive, b':', b'/', ..] if drive.is_ascii_alphabetic())
}

/// The thread and the rest after `panicked at `, from a `thread '…' panicked at` line.
fn panic_line(line: &str) -> Option<(String, &str)> {
    let at = line.find("panicked at ")?;
    let thread = line[..at]
        .trim()
        .strip_prefix("thread '")
        .and_then(|t| t.split_once('\'').map(|(name, _)| name.to_string()))
        .unwrap_or_else(|| "main".to_string());
    Some((thread, &line[at + "panicked at ".len()..]))
}

/// Every panic in an app's stderr, in order.
pub fn find_panics(output: &str, root: &Path) -> Vec<PanicSite> {
    let lines: Vec<&str> = output.lines().collect();
    let mut found: Vec<PanicSite> = Vec::new();
    let mut i = 0;
    // Frames are read only between `stack backtrace:` and the blank line or
    // `note:` that ends it. Before #152 a frame needed an `at` line to exist
    // at all, which made it almost impossible to mistake app output for one;
    // now that a NAMED frame counts, the section has to be respected, or a
    // line of the person's own logging that happens to read `3: something`
    // becomes a frame of their backtrace.
    let mut in_trace = false;
    while i < lines.len() {
        let Some((thread, rest)) = panic_line(lines[i]) else {
            let trimmed = lines[i].trim();
            if trimmed == "stack backtrace:" {
                in_trace = true;
            } else if in_trace {
                if trimmed.is_empty() || trimmed.starts_with("note: ") {
                    in_trace = false;
                } else if let Some(last) = found.last_mut() {
                    i = read_frames(&lines, i, root, last);
                }
            }
            i += 1;
            continue;
        };
        in_trace = false;
        // Older shape: `panicked at 'message', src/x.rs:1:2`.
        let old = rest
            .strip_prefix('\'')
            .and_then(|r| r.rsplit_once("', "))
            .and_then(|(msg, s)| Some((msg.to_string(), spot_at_end(s)?)));
        let site = match old {
            Some((message, spot)) => Some((message, spot)),
            None => spot_at_end(rest).map(|spot| {
                let mut message = Vec::new();
                while let Some(next) = lines.get(i + 1) {
                    if next.starts_with("note: ")
                        || next.starts_with("stack backtrace:")
                        || next.is_empty()
                        || panic_line(next).is_some()
                    {
                        break;
                    }
                    message.push(next.trim_end());
                    i += 1;
                }
                (message.join("\n"), spot)
            }),
        };
        if let Some((message, spot)) = site {
            found.push(PanicSite {
                thread,
                message,
                spot,
                frames: Vec::new(),
            });
        }
        i += 1;
    }
    // A panic inside a callback that cannot unwind ends in a second panic in the
    // toolchain (`panic in a function that cannot unwind`): an echo, not news.
    if found.iter().any(|p| !is_foreign(&p.spot.file, root)) {
        found.retain(|p| !is_foreign(&p.spot.file, root));
    }
    found
}

/// Reads a backtrace frame at `i` (`  5: name`, then `at path:l:c` when the
/// build has line information) into `site`; returns the last line it used.
fn read_frames(lines: &[&str], i: usize, root: &Path, site: &mut PanicSite) -> usize {
    let head = lines[i].trim_start();
    let Some((n, function)) = head.split_once(": ") else {
        return i;
    };
    if n.is_empty() || !n.chars().all(|c| c.is_ascii_digit()) {
        return i;
    }
    let function = function.trim().to_string();
    let Some(spot) = lines
        .get(i + 1)
        .and_then(|l| l.trim_start().strip_prefix("at "))
        .and_then(spot_at_end)
    else {
        // A release build names the function and does not place it. Dropping
        // it threw away the only sight of the person's own code in such a
        // trace: `3: panic_app::main`, with no `at` line under it.
        site.frames.push(Frame {
            function,
            spot: None,
            origin: FrameOrigin::Unplaced,
        });
        return i;
    };
    // A `.designer.rs` frame stays out, as it always has: it is a file the
    // designer rewrites, so a click would open a line that moves. The house
    // answer for a generated place is to point at the FORM instead
    // (`diagnostics_model`), and doing that needs a source map this parser
    // does not have. Until it does, the frame is not offered.
    if is_generated(&spot.file) {
        return i + 1;
    }
    let origin = match is_foreign(&spot.file, root) {
        true => FrameOrigin::Elsewhere,
        false => FrameOrigin::Theirs,
    };
    site.frames.push(Frame {
        function,
        spot: Some(spot),
        origin,
    });
    i + 1
}

#[cfg(test)]
#[path = "test/panic_report/test.rs"]
mod panic_report_test;
