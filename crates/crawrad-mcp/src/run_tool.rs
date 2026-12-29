//! The `build.*` and `run.*` tools' answers: a cargo run as the tool says it,
//! and the one program `run.start` keeps until `run.stop`. Pure of the window,
//! so it lives here; the shell only finds the folder and writes the audit line.

use std::path::{Path, PathBuf};
use std::process::Child;

use serde_json::{Value, json};

use crate::cargo_tool::{self, Ran};
use crate::protocol::ToolCallResult;
use crawrad_note::note;

#[note("run-tool-answer")]
pub type Answer = (ToolCallResult, &'static str);

#[note("run-tool-no-project")]
pub fn no_project() -> Answer {
    let said = "No active project root directory.";
    (ToolCallResult::error_text("no-project", said), "error")
}

#[note("run-tool-in-project")]
pub fn in_project(root: Option<PathBuf>, run: impl FnOnce(&Path) -> Ran) -> Answer {
    root.map_or_else(no_project, |root| answer(run(&root)))
}

#[note("run-tool-answer-2")]
pub fn answer(ran: Ran) -> Answer {
    match ran {
        Ok((answer, said, success)) => (
            ToolCallResult::success_json(answer, said),
            if success { "applied" } else { "error" },
        ),
        Err(e) => (ToolCallResult::error_text("spawn-error", e), "error"),
    }
}

struct RunningChild {
    child: Child,
    tree: Option<crawrad_os::tree::ProcessTree>,
}

impl RunningChild {
    fn pid_if_alive(&mut self) -> Option<u32> {
        matches!(self.child.try_wait(), Ok(None)).then(|| self.child.id())
    }

    fn stop_if_alive(mut self) -> Option<u32> {
        let pid = self.pid_if_alive()?;
        if let Some(tree) = self.tree.take() {
            tree.end();
        }
        #[cfg(unix)]
        {
            let script = format!("kill -9 -{pid}");
            let _ = crawrad_os::process::no_console("sh")
                .args(["-c", &script])
                .output();
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        Some(pid)
    }
}

/// Refusal answer when an application process is already running.
pub fn already_running(pid: u32) -> Answer {
    let said = format!("Application is already running with PID {pid}.");
    let data = json!({ "status": "already_running", "pid": pid });
    (ToolCallResult::success_json(data, said), "rejected")
}

/// Whether `name` launches the user's application.
pub fn is_run_launch(name: &str) -> bool {
    matches!(
        name,
        "run.start" | "project.run" | "project.run_without_debugging" | "project.run_language"
    )
}

#[note("run-tool-runslot")]
#[derive(Default)]
pub struct RunSlot(Option<RunningChild>);

impl RunSlot {
    #[note("run-tool-runslot-start")]
    pub fn start(&mut self, root: Option<PathBuf>, args: &Value) -> Answer {
        let Some(root) = root else {
            return no_project();
        };
        if let Some(pid) = self.running() {
            return already_running(pid);
        }
        self.spawn(cargo_tool::run_command(&root, args))
    }

    #[note("run-tool-runslot-spawn")]
    fn spawn(&mut self, mut cmd: std::process::Command) -> Answer {
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
        match cmd.spawn() {
            Ok(child) => {
                let pid = child.id();
                let tree = crawrad_os::tree::ProcessTree::adopt(&child).ok();
                self.0 = Some(RunningChild { child, tree });
                let said = format!("Application started with PID {pid}.");
                let data = json!({ "status": "started", "pid": pid });
                (ToolCallResult::success_json(data, said), "applied")
            }
            Err(e) => {
                let said = format!("Failed to spawn cargo run: {e}");
                (ToolCallResult::error_text("spawn-error", said), "error")
            }
        }
    }

    #[note("run-tool-runslot-running")]
    pub fn running(&mut self) -> Option<u32> {
        let running = self.0.as_mut()?;
        if let Some(pid) = running.pid_if_alive() {
            Some(pid)
        } else {
            self.0 = None;
            None
        }
    }

    fn stop_own(&mut self) -> Option<u32> {
        self.0.take()?.stop_if_alive()
    }

    #[note("run-tool-runslot-stop")]
    pub fn stop(&mut self) -> Answer {
        self.stop_or(|| None, false)
    }

    /// Stops this slot and consults `other` (e.g., an app started by `project.run`).
    /// `debugged` says that the program under the debugger was told to end.
    pub fn stop_or(&mut self, other: impl FnOnce() -> Option<u32>, debugged: bool) -> Answer {
        let own = self.stop_own();
        let ext = other();
        match own.or(ext) {
            Some(pid) => {
                let said = format!("Application process with PID {pid} stopped.");
                let data = json!({ "status": "stopped", "pid": pid });
                (ToolCallResult::success_json(data, said), "applied")
            }
            None if debugged => {
                let data = json!({ "status": "stopped", "debugged": true });
                let said = "The program running under the debugger was stopped.";
                (ToolCallResult::success_json(data, said), "applied")
            }
            None => {
                let data = json!({ "status": "not_running" });
                let said = "No application process was running.";
                (ToolCallResult::success_json(data, said), "applied")
            }
        }
    }
}

impl Drop for RunSlot {
    fn drop(&mut self) {
        let _ = self.stop_own();
    }
}

/// Runs `cargo check` in the project.
pub fn check_in_project(root: Option<PathBuf>) -> Answer {
    in_project(root, cargo_tool::check)
}

/// Runs `cargo build` in the project.
pub fn build_in_project(root: Option<PathBuf>, args: &Value) -> Answer {
    in_project(root, |d| cargo_tool::build(d, args))
}

/// Extracts diagnostics from the project.
pub fn diagnostics_in_project(root: Option<PathBuf>) -> Answer {
    in_project(root, cargo_tool::diagnostics)
}

/// Dispatches build verification, full build, and diagnostics tools. `root`
/// is where cargo runs: the folder of the project `project.info` calls the active
/// member, the one Run works on. In the workspace's folder cargo builds its
/// `default-members`, which may be another project: the answer was a success
/// while the project in front did not compile (#538).
pub fn dispatch_build(name: &str, root: Option<PathBuf>, args: &Value) -> Option<Answer> {
    match name {
        "build.check" => Some(check_in_project(root)),
        "build.build" => Some(build_in_project(root, args)),
        "build.get_diagnostics" => Some(diagnostics_in_project(root)),
        "project.build" => Some(in_project(root, |d| cargo_tool::run(d, args))),
        _ => None,
    }
}

/// Shapes the response for `debug.state`.
pub fn debug_state_answer(st: Value) -> Answer {
    (ToolCallResult::success_read_json(st), "applied")
}

/// Shapes the response for `debug.set_breakpoints`.
pub fn debug_set_breakpoints_answer(res: Result<Value, String>) -> Answer {
    match res {
        Ok(set) => (
            ToolCallResult::success_json(set, "breakpoints set"),
            "applied",
        ),
        Err(why) => (ToolCallResult::error_text("invalid-params", why), "error"),
    }
}

#[cfg(test)]
#[path = "test/run_tool/test.rs"]
mod tests;
