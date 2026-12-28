//! **The agent's own terminals** (#258): ACP `terminal/create`,
//! `terminal/output`, `terminal/wait_for_exit`, `terminal/kill`,
//! `terminal/release`, as the v1 protocol defines them.
//!
//! The agent asks for a command to run and reads what it wrote. The IDE
//! also SHOWS every one of them in the Terminal tab's session list, so
//! nothing an agent runs is hidden from the person. One registry, shared
//! by the ACP client that answers the agent and the IDE that draws.

use std::collections::BTreeMap;
use std::io::Read;
use std::process::{Child, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How long the end of a command waits for what it wrote to be read.
const LAST_WORDS: Duration = Duration::from_secs(1);

/// How a command ended: an exit code, or the signal that stopped it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exit {
    pub code: Option<i32>,
    pub signal: Option<String>,
}

/// **Keeps the last `limit` bytes**, cut at a character boundary, as the
/// protocol asks: "truncates from the beginning ... at a character
/// boundary". Answers whether anything was dropped.
pub fn keep_tail(buf: &mut Vec<u8>, limit: Option<usize>) -> bool {
    let Some(limit) = limit else {
        return false;
    };
    if buf.len() <= limit {
        return false;
    }
    let mut cut = buf.len() - limit;
    // a UTF-8 continuation byte is 10xxxxxx: step past it to a char start
    while cut < buf.len() && buf[cut] & 0xC0 == 0x80 {
        cut += 1;
    }
    buf.drain(..cut);
    true
}

struct Running {
    command: String,
    /// `None` for a terminal the agent ran itself and only reports.
    child: Option<Child>,
    output: Arc<Mutex<(Vec<u8>, bool)>>,
    limit: Option<usize>,
    exit: Option<Exit>,
    released: bool,
}

impl Running {
    fn poll(&mut self) -> Option<Exit> {
        if self.exit.is_none()
            && let Some(child) = self.child.as_mut()
            && let Ok(Some(status)) = child.try_wait()
        {
            self.exit = Some(Exit {
                code: status.code(),
                signal: None,
            });
        }
        self.exit.clone()
    }
}

/// **The terminals the agent opened**, by id; cloned, it is the same set.
/// `Default` is the process's own set ([`AgentTerminals::shared`]): the
/// Terminal tab must see what every ACP client started.
#[derive(Clone)]
pub struct AgentTerminals {
    inner: Arc<Mutex<(u64, BTreeMap<String, Running>)>>,
}

impl Default for AgentTerminals {
    fn default() -> Self {
        AgentTerminals::shared()
    }
}

impl std::fmt::Debug for AgentTerminals {
    /// The count only: what an agent runs is not a log's business.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let n = self.inner.lock().map_or(0, |g| g.1.len());
        write!(f, "AgentTerminals({n})")
    }
}

/// One agent terminal as the session list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRow {
    pub id: String,
    pub command: String,
    pub done: bool,
}

impl AgentTerminals {
    /// **The process's own set**: every ACP client writes here and the
    /// Terminal tab reads here, however many clients the IDE has made.
    /// A set of its own, shared with nobody: for tests.
    pub fn isolated() -> AgentTerminals {
        AgentTerminals {
            inner: Arc::default(),
        }
    }

    pub fn shared() -> AgentTerminals {
        static SHARED: std::sync::OnceLock<AgentTerminals> = std::sync::OnceLock::new();
        SHARED.get_or_init(AgentTerminals::isolated).clone()
    }

    /// Starts `command` with `args` in `cwd`; answers its id. It returns at
    /// once: the command keeps running.
    pub fn create(
        &self,
        command: &str,
        args: &[String],
        cwd: Option<&str>,
        env: &[(String, String)],
        limit: Option<usize>,
    ) -> Result<String, String> {
        // no console window per command beside the IDE, as every child of ours
        let mut cmd = crawrad_os::process::no_console(command);
        cmd.args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(dir) = cwd {
            cmd.current_dir(dir);
        }
        cmd.envs(env.iter().map(|(k, v)| (k, v)));
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("`{command}` could not be started: {e}"))?;
        let output = Arc::new(Mutex::new((Vec::new(), false)));
        for pipe in [
            child
                .stdout
                .take()
                .map(|p| Box::new(p) as Box<dyn Read + Send>),
            child
                .stderr
                .take()
                .map(|p| Box::new(p) as Box<dyn Read + Send>),
        ]
        .into_iter()
        .flatten()
        {
            let output = Arc::clone(&output);
            std::thread::spawn(move || drain(pipe, &output, limit));
        }
        let line = std::iter::once(command).chain(args.iter().map(String::as_str));
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| "agent terminals poisoned".to_string())?;
        guard.0 += 1;
        let id = format!("term-{}", guard.0);
        let running = Running {
            command: line.collect::<Vec<_>>().join(" "),
            child: Some(child),
            output,
            limit,
            exit: None,
            released: false,
        };
        guard.1.insert(id.clone(), running);
        Ok(id)
    }

    /// What it wrote so far, whether the start was dropped, and how it
    /// ended if it has. `None` for an id that is not (or no longer) one.
    pub fn output(&self, id: &str) -> Option<(String, bool, Option<Exit>)> {
        let mut guard = self.inner.lock().ok()?;
        let running = guard.1.get_mut(id).filter(|r| !r.released)?;
        let exit = running.poll();
        let out = running.output.lock().ok()?;
        Some((String::from_utf8_lossy(&out.0).into_owned(), out.1, exit))
    }

    /// Waits until it exits and what it wrote was read. Blocking: call it off the
    /// reader thread.
    pub fn wait_for_exit(&self, id: &str) -> Option<Exit> {
        let mut ended = None;
        loop {
            {
                let mut guard = self.inner.lock().ok()?;
                let running = guard.1.get_mut(id).filter(|r| !r.released)?;
                if let Some(exit) = running.poll() {
                    let since = *ended.get_or_insert_with(Instant::now);
                    // Each reader holds the output until the end of its pipe. A command
                    // left running behind keeps the pipe open: that is not waited for.
                    let read = Arc::strong_count(&running.output) == 1;
                    if read || since.elapsed() >= LAST_WORDS {
                        return Some(exit);
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(30));
        }
    }

    /// Stops the command; the terminal stays readable. False: no such id.
    pub fn kill(&self, id: &str) -> bool {
        let Ok(mut guard) = self.inner.lock() else {
            return false;
        };
        let Some(running) = guard.1.get_mut(id).filter(|r| !r.released) else {
            return false;
        };
        if let Some(child) = running.child.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
        running.poll();
        true
    }

    /// Kills it if running; the id stops answering the agent. The person
    /// still sees its output until they close the row.
    pub fn release(&self, id: &str) -> bool {
        let killed = self.kill(id);
        if let Ok(mut guard) = self.inner.lock()
            && let Some(running) = guard.1.get_mut(id)
        {
            running.released = true;
        }
        killed
    }

    /// **A terminal the agent ran ITSELF** and only reports -- Claude's
    /// adapter runs its own Bash and sends the output in `_meta` -- shown
    /// the same way, with no process of ours behind it.
    pub fn display(&self, id: &str, command: &str) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.1.entry(id.to_string()).or_insert_with(|| Running {
                command: command.to_string(),
                child: None,
                output: Arc::default(),
                limit: None,
                exit: None,
                released: false,
            });
        }
    }

    /// The command line of a reported terminal, once the agent sends it:
    /// its first report can carry only the tool's name.
    pub fn display_command(&self, id: &str, command: &str) {
        if let Ok(mut guard) = self.inner.lock()
            && let Some(running) = guard.1.get_mut(id)
        {
            running.command = command.to_string();
        }
    }

    /// What a reported terminal wrote: the whole of it, or the next piece.
    pub fn display_output(&self, id: &str, data: &str, append: bool) {
        let Ok(guard) = self.inner.lock() else {
            return;
        };
        if let Some(running) = guard.1.get(id)
            && let Ok(mut out) = running.output.lock()
        {
            if !append {
                out.0.clear();
            }
            out.0.extend_from_slice(data.as_bytes());
        }
    }

    /// How a reported terminal ended.
    pub fn display_exit(&self, id: &str, code: Option<i32>, signal: Option<String>) {
        if let Ok(mut guard) = self.inner.lock()
            && let Some(running) = guard.1.get_mut(id)
        {
            running.exit = Some(Exit { code, signal });
        }
    }

    /// Every agent terminal, for the session list.
    pub fn rows(&self) -> Vec<AgentRow> {
        let Ok(mut guard) = self.inner.lock() else {
            return Vec::new();
        };
        guard
            .1
            .iter_mut()
            .map(|(id, r)| AgentRow {
                id: id.clone(),
                command: r.command.clone(),
                done: r.poll().is_some(),
            })
            .collect()
    }

    /// What it wrote, for the person to read -- released or not.
    pub fn text(&self, id: &str) -> Option<String> {
        let guard = self.inner.lock().ok()?;
        let out = guard.1.get(id)?.output.lock().ok()?;
        Some(String::from_utf8_lossy(&out.0).into_owned())
    }

    /// Closes the row: kills what still runs and forgets it.
    pub fn forget(&self, id: &str) {
        self.kill(id);
        if let Ok(mut guard) = self.inner.lock() {
            guard.1.remove(id);
        }
    }

    /// The byte limit the agent set, for tests and the record.
    pub fn limit(&self, id: &str) -> Option<usize> {
        self.inner.lock().ok()?.1.get(id)?.limit
    }
}

fn drain(mut pipe: Box<dyn Read + Send>, output: &Mutex<(Vec<u8>, bool)>, limit: Option<usize>) {
    let mut chunk = [0u8; 4096];
    while let Ok(n) = pipe.read(&mut chunk) {
        if n == 0 {
            break;
        }
        if let Ok(mut out) = output.lock() {
            out.0.extend_from_slice(&chunk[..n]);
            let cut = keep_tail(&mut out.0, limit);
            out.1 |= cut;
        }
    }
}

#[cfg(test)]
#[path = "test/agent/test.rs"]
mod tests;

/// **What an agent terminal shows the person**: the last `lines` lines of
/// its output, its control sequences taken out -- the protocol says a
/// client SHOULD neutralise them, and a raw `ESC[2J` would be noise.
pub fn screen_of_text(text: &str, lines: usize) -> crawrad_term_screen::TermScreen {
    let mut clean = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\u{1b}' => {
                // ESC [ ... final byte (0x40..=0x7E), or ESC and one more
                if chars.peek() == Some(&'[') {
                    chars.next();
                    for n in chars.by_ref() {
                        if ('\u{40}'..='\u{7e}').contains(&n) {
                            break;
                        }
                    }
                } else {
                    chars.next();
                }
            }
            '\n' | '\t' => clean.push(c),
            '\r' => {}
            c if c.is_control() => {}
            c => clean.push(c),
        }
    }
    let all: Vec<&str> = clean.lines().collect();
    let shown = &all[all.len().saturating_sub(lines.max(1))..];
    let ink = crawrad_term_screen::TermInk::Foreground;
    let paper = crawrad_term_screen::TermInk::Background;
    let rows = shown
        .iter()
        .map(|l| {
            let run = crawrad_term_screen::TermRun {
                text: l.to_string(),
                ink,
                paper,
                bold: false,
                dim: false,
                underline: false,
            };
            vec![run]
        })
        .collect();
    crawrad_term_screen::TermScreen {
        rows,
        cursor: None,
        history: 0,
        selected: vec![],
    }
}
