//! Reopening arguments after a graphics driver restart (#363).

use crawrad_note::note;
use std::path::Path;

/// Argument appended when the IDE reopens itself after a GPU device loss.
#[note("reopen-gpu-reset-flag")]
pub const GPU_RESET_FLAG: &str = "--reopened-after=gpu-reset";

/// Status bar notice shown once after reopening from a GPU reset.
#[note("reopen-gpu-reset-status")]
pub const GPU_RESET_STATUS: &str =
    "The graphics driver restarted; CrawRAD reopened. Unsaved files are offered below.";

/// Builds the argument list for reopening the IDE after a GPU reset.
#[note("reopen-args")]
pub fn reopen_args(current_args: &[String], project: Option<&Path>) -> Vec<String> {
    let mut out: Vec<String> = current_args
        .iter()
        .skip(1)
        .filter(|arg| *arg != "--reopened-after" && !arg.starts_with("--reopened-after="))
        .cloned()
        .collect();
    let has_positional = out.iter().any(|arg| !arg.starts_with('-'));
    if !has_positional && let Some(dir) = project {
        out.push(dir.to_string_lossy().into_owned());
    }
    out.push(GPU_RESET_FLAG.to_string());
    out
}

/// Saves the unsaved files, notes why, starts a new IDE on the same project
/// and ends this one. The graphics device is gone: nothing more can be
/// drawn, and dying on the next `Present` lost the work typed since the last
/// periodic recovery copy (#363).
#[note("reopen-after-device-lost")]
pub fn after_device_lost<'a>(
    reason: &str,
    mirror: &crate::recover::Mirror,
    edits: impl IntoIterator<Item = (&'a Path, &'a str)>,
) -> ! {
    let _ = mirror.sync(edits);
    let details = "Unsaved files were copied for recovery and the IDE reopened itself.";
    let _ =
        crawrad_os::crash_report::report(reason, details, crate::workspace::config_folder(), false);
    if let Ok(exe) = std::env::current_exe() {
        let args: Vec<String> = std::env::args().collect();
        let mut cmd = crawrad_os::process::no_console(exe);
        cmd.args(reopen_args(&args, mirror.root()));
        // A simulated loss is for one IDE: the reopened one would lose its
        // device again at the same frame, and reopen forever.
        cmd.env_remove("CRAWRAD_SIMULATE_DEVICE_LOST");
        let _ = crawrad_os::process::detach(&mut cmd);
    }
    std::process::exit(0)
}

/// The status bar's first words: why the IDE reopened, if it did, else the
/// extensions the catalog refused.
#[note("reopen-startup-notice")]
pub fn startup_notice() -> Option<String> {
    if std::env::args().any(|a| a == GPU_RESET_FLAG) {
        return Some(GPU_RESET_STATUS.to_string());
    }
    crate::installed::refusal_notice()
}

#[cfg(test)]
#[path = "test/reopen/test.rs"]
mod tests;
