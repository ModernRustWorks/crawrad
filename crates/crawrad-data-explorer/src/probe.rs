//! Out-of-process database probe abstraction.

use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Maximum time the IDE waits for a single `crawrad-dbprobe` invocation.
pub const PROBE_TIME_LIMIT: Duration = Duration::from_secs(10);

/// Boundary to `crawrad-dbprobe`, mocked by tests.
pub trait Probe: Send + Sync {
    /// Invokes the probe with `args` and returns its stdout JSON on success.
    fn call(&self, args: &[&str]) -> Result<String, String>;
}

/// Runs `crawrad-dbprobe` as a child process without opening a console window.
#[derive(Debug, Clone)]
pub struct ProcessProbe {
    /// Path to the `crawrad-dbprobe` executable.
    pub exe: PathBuf,
}

impl ProcessProbe {
    /// Creates a [`ProcessProbe`] pointing at `exe`.
    pub fn new(exe: impl Into<PathBuf>) -> Self {
        Self { exe: exe.into() }
    }
}

impl Probe for ProcessProbe {
    fn call(&self, args: &[&str]) -> Result<String, String> {
        let mut child = crawrad_os::process::no_console(&self.exe)
            .args(args)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| format!("could not start crawrad-dbprobe: {e}"))?;
        // Drain stdout on its own thread: a page of rows can outgrow the pipe
        // buffer, and a child blocked on a full pipe never exits.
        let mut stdout = child.stdout.take().ok_or("crawrad-dbprobe has no stdout")?;
        let reader = std::thread::spawn(move || {
            let mut bytes = Vec::new();
            std::io::Read::read_to_end(&mut stdout, &mut bytes).map(|_| bytes)
        });
        let start = Instant::now();
        while child.try_wait().map_err(|e| e.to_string())?.is_none() {
            if start.elapsed() > PROBE_TIME_LIMIT {
                // Best effort: the child may have exited between the check and the kill.
                child.kill().ok();
                child.wait().ok();
                return Err(format!(
                    "crawrad-dbprobe took longer than {} s",
                    PROBE_TIME_LIMIT.as_secs()
                ));
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let bytes = reader
            .join()
            .map_err(|_| "crawrad-dbprobe reader panicked".to_string())?
            .map_err(|e| e.to_string())?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}

/// Locates `crawrad-dbprobe` next to the current IDE executable.
pub fn probe_next_to_the_ide() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let probe = exe
        .parent()?
        .join(format!("crawrad-dbprobe{}", std::env::consts::EXE_SUFFIX));
    probe.exists().then_some(probe)
}
