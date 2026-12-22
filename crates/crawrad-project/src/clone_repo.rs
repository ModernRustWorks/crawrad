//! **Clone Repository** (#350): from an address and a folder to a project on disk.
//!
//! The dialog and the agent's tool only draw and ask; where the clone lands,
//! what git is asked, and what is said when it fails are decided here, without
//! a window.

use crawrad_note::note;
use crawrad_os::tasks::{TaskEvent, TaskId, TaskManager};
use std::path::{Path, PathBuf};

/// What one round of the dialog's events, or of the clone itself, came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Nothing the window has to draw.
    Idle,
    /// Something it says changed.
    Changed,
    /// The dialog is over, with nothing made.
    Closed,
    /// The repository is on disk, in this folder.
    Cloned(PathBuf),
}

/// The open dialog: the address, the folder it goes into, and the clone running.
#[derive(Default)]
pub struct CloneRepo {
    pub url: String,
    pub parent: String,
    /// The last refusal, or git's own words.
    pub message: String,
    /// The address field still has to take the keyboard.
    pub focus: bool,
    progress: String,
    running: Option<TaskId>,
    tasks: TaskManager<PathBuf>,
}

impl CloneRepo {
    /// The dialog as it opens: an empty address, cloning into `parent`.
    pub fn new(parent: &Path) -> Self {
        Self {
            parent: parent.display().to_string(),
            focus: true,
            ..Default::default()
        }
    }

    /// Whether git is working right now.
    pub fn is_cloning(&self) -> bool {
        self.running.is_some()
    }

    /// What the button that starts the clone reads.
    pub fn button(&self) -> &'static str {
        if self.is_cloning() {
            "Cloning..."
        } else {
            "Clone"
        }
    }

    /// The line under the fields: a refusal, how far git is, or where it lands.
    pub fn says(&self) -> String {
        if self.is_cloning() {
            return self.progress.clone();
        }
        if !self.message.is_empty() {
            return self.message.clone();
        }
        match destination(&self.url, &self.parent) {
            Ok(dest) => format!("Clones into {}", dest.display()),
            Err(_) => "The folder takes the repository's name".into(),
        }
    }

    /// Whether the line under the fields is a refusal.
    pub fn refused(&self) -> bool {
        !self.is_cloning() && !self.message.is_empty()
    }

    /// What was typed; it clears the last refusal.
    pub fn typed(&mut self, url: Option<String>, parent: Option<String>) -> Step {
        if url.is_none() && parent.is_none() {
            return Step::Idle;
        }
        if let Some(url) = url {
            self.url = url;
        }
        if let Some(parent) = parent {
            self.parent = parent;
        }
        self.message.clear();
        Step::Changed
    }

    /// Clone was pressed: starts git, or says why it cannot.
    pub fn start(&mut self) -> Step {
        if self.is_cloning() {
            return Step::Idle;
        }
        let dest = match destination(&self.url, &self.parent) {
            Ok(dest) => dest,
            Err(why) => {
                self.message = why;
                return Step::Changed;
            }
        };
        self.message.clear();
        self.progress = "Connecting...".into();
        let url = self.url.trim().to_string();
        self.running = Some(self.tasks.spawn("clone", move |reporter| {
            let made = clone(
                &url,
                &dest,
                |line| reporter.progress(line),
                || reporter.is_cancelled(),
            );
            match made {
                Ok(()) => reporter.done(dest),
                Err(why) => reporter.failed(why),
            }
        }));
        Step::Changed
    }

    /// Cancel: stops a running clone and keeps the dialog, or closes it.
    pub fn cancel(&mut self) -> Step {
        match self.running {
            Some(id) => {
                self.tasks.cancel(id);
                self.progress = "Stopping...".into();
                Step::Changed
            }
            None => Step::Closed,
        }
    }

    /// Reads what the clone said since the last call.
    pub fn poll(&mut self) -> Step {
        let mut step = Step::Idle;
        for (_, event) in self.tasks.drain() {
            step = Step::Changed;
            match event {
                TaskEvent::Progress(line) => self.progress = line,
                TaskEvent::Failed(why) => (self.running, self.message) = (None, why),
                TaskEvent::Done(dest) => {
                    self.running = None;
                    return Step::Cloned(dest);
                }
            }
        }
        step
    }
}

#[note("clone-repo-folder-name")]
pub fn folder_name(url: &str) -> Result<String, String> {
    let url = url.trim();
    if url.is_empty() {
        return Err("Type the repository's address".into());
    }
    // git would read it as an option.
    if url.starts_with('-') {
        return Err("An address does not start with `-`".into());
    }
    let last = url
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\', ':'])
        .next()
        .unwrap_or_default();
    let name = last.strip_suffix(".git").unwrap_or(last);
    let odd = |c: char| c.is_control() || "<>\"|?*".contains(c);
    if name.is_empty() || name == "." || name == ".." || name.contains(odd) {
        return Err("This address does not name a repository".into());
    }
    Ok(name.to_string())
}

#[note("clone-repo-destination")]
pub fn destination(url: &str, parent: &str) -> Result<PathBuf, String> {
    let name = folder_name(url)?;
    let parent = Path::new(parent.trim());
    if !parent.is_absolute() {
        return Err("Choose the folder to clone into".into());
    }
    // Collected again so that a typed `/` and the joined name use one separator.
    let dest: PathBuf = parent.join(&name).components().collect();
    if dest.exists() {
        return Err(format!("`{name}` already exists in this folder"));
    }
    Ok(dest)
}

#[note("clone-repo-clone")]
pub fn clone(
    url: &str,
    dest: &Path,
    mut on_progress: impl FnMut(&str),
    cancelled: impl Fn() -> bool,
) -> Result<(), String> {
    // Only what this call makes may be removed when it fails.
    if dest.exists() {
        return Err(format!("{} already exists", dest.display()));
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let mut git = crawrad_os::process::no_console("git");
    git.args(["clone", "--progress", "--"])
        .arg(url)
        .arg(dest)
        // There is no terminal to answer a password question in: the
        // credential manager asks in its own window, or git says why not.
        .env("GIT_TERMINAL_PROMPT", "0");
    let ran = crawrad_os::process::stream(&mut git, |_, line| on_progress(line.trim()), cancelled)?;
    if ran.success {
        return Ok(());
    }
    if dest.exists() {
        let _ = std::fs::remove_dir_all(dest);
    }
    if ran.cancelled {
        return Err("Cancelled: nothing was kept".into());
    }
    Err(failure(&ran.stderr))
}

#[note("clone-repo-failure")]
pub fn failure(stderr: &str) -> String {
    let said: Vec<&str> = stderr
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.contains('%') && !l.starts_with("Cloning into"))
        .collect();
    if said.is_empty() {
        "git could not clone it, and did not say why".into()
    } else {
        said.join("\n")
    }
}

#[cfg(test)]
#[path = "test/clone_repo/test.rs"]
mod tests;
