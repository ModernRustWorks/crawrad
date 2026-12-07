//! **Running a command in a shell, for real** (#168).
//!
//! Before this, the terminal panel appended
//! `[Process completed with exit code 0]` to its buffer and ran NOTHING.
//! That is worse than a button that does nothing: it reported SUCCESS for
//! work that never happened, so a person could type `cargo build`, read
//! "exit code 0", and believe it.
//!
//! What this does is the honest half: it starts the chosen shell with the
//! command, waits, and gives back what the shell actually wrote and the
//! status it actually exited with. An interactive terminal -- a pty, a
//! prompt that stays alive between commands -- is the next step and is NOT
//! what this claims to be.

use crawrad_note::note;

use crate::session::ShellType;

/// What a command did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ran {
    /// Everything the shell wrote, in the order a terminal would show it:
    /// its own complaints first, then the output.
    pub text: String,
    /// The status the process exited with, or `None` when it could not be
    /// started at all -- which is a different thing from failing, and the
    /// panel says so.
    pub code: Option<i32>,
}

impl Ran {
    /// The line a terminal prints after a command, with the TRUE status.
    #[note("run-ran-tail")]
    pub fn tail(&self) -> String {
        match self.code {
            Some(0) => "[Process completed with exit code 0]".to_string(),
            Some(c) => format!("[Process completed with exit code {c}]"),
            None => "[The shell could not be started]".to_string(),
        }
    }

    /// **What the panel appends after a command**: the command echoed, what
    /// the shell wrote, the true status line, and a fresh prompt.
    ///
    /// The shape of a transcript is decided here rather than in the shell,
    /// so it can be read in a test instead of on a screen.
    #[note("run-ran-transcript")]
    pub fn transcript(&self, command: &str) -> String {
        format!(
            "{command}
{}{}

> ",
            self.text,
            self.tail()
        )
    }
}

/// **The arguments that make a shell run one command and exit.**
///
/// Each shell has its own, and getting it wrong is silent: `cmd /c` with
/// pwsh's flag would run nothing and exit zero.
#[note("run-one-shot-args")]
pub fn one_shot_args(shell: ShellType, command: &str) -> Vec<String> {
    match shell {
        // `/c` is cmd's; off Windows this variant IS the system shell, and
        // `sh /c` would be a file called `/c`.
        ShellType::Cmd if cfg!(windows) => vec!["/c".to_string(), command.to_string()],
        ShellType::Cmd => vec!["-c".to_string(), command.to_string()],
        ShellType::Pwsh => vec![
            "-NoProfile".to_string(),
            "-Command".to_string(),
            command.to_string(),
        ],
        ShellType::Wsl => vec![
            "-e".to_string(),
            "bash".to_string(),
            "-c".to_string(),
            command.to_string(),
        ],
        // `-c`, NOT `-lc`: a login shell runs the profile, and a profile
        // that does `cd` throws away the folder the caller asked for. The
        // Linux runner caught exactly that (#168).
        ShellType::GitBash => vec!["-c".to_string(), command.to_string()],
    }
}

/// **Runs `command` in `shell`, in `cwd`, and waits.**
///
/// The working directory is honoured because a terminal that ignores it is
/// a terminal that runs the wrong build.
#[note("run-run-once")]
pub fn run_once(shell: ShellType, cwd: &str, command: &str) -> Ran {
    let mut cmd = crawrad_os::process::no_console(shell.executable());
    cmd.args(one_shot_args(shell, command));
    if !cwd.trim().is_empty() && std::path::Path::new(cwd).is_dir() {
        cmd.current_dir(cwd);
    }
    match crawrad_os::process::wait(&mut cmd) {
        // The TRUE code, not a yes/no dressed as a number: a command that
        // exits 3 shown as 1 sends a person looking for the wrong bug.
        Ok(out) => Ran {
            text: out.merged(),
            code: out.code,
        },
        Err(why) => Ran {
            text: format!("{why}\n"),
            code: None,
        },
    }
}

#[cfg(test)]
#[path = "test/run/test.rs"]
mod test;
