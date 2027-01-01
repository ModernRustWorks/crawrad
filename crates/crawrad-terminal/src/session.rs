use crawrad_note::note;
#[note("session-shelltype")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellType {
    Cmd,
    Pwsh,
    Wsl,
    GitBash,
}

impl ShellType {
    /// The shell this machine surely has: the one a new terminal opens with.
    ///
    /// Off Windows PowerShell is a rare guest, and a new terminal that asked for it
    /// opened on an error.
    ///
    /// # Examples
    ///
    /// ```
    /// use crawrad_terminal::ShellType;
    /// let own = if cfg!(windows) { "pwsh" } else { "bash" };
    /// assert_eq!(ShellType::here().display_name(), own);
    /// ```
    pub fn here() -> Self {
        if cfg!(windows) {
            Self::Pwsh
        } else {
            Self::GitBash
        }
    }

    pub const ALL: &'static [Self] = &[Self::Cmd, Self::Pwsh, Self::Wsl, Self::GitBash];
    /// The shells in the order the terminal's menu offers them (#257).
    pub const MENU: [Self; 4] = [Self::Pwsh, Self::Cmd, Self::Wsl, Self::GitBash];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Cmd => "cmd",
            Self::Pwsh => "pwsh",
            Self::Wsl => "wsl",
            Self::GitBash if cfg!(windows) => "git-bash",
            Self::GitBash => "bash",
        }
    }

    /// **The program this shell actually is, on THIS machine.**
    ///
    /// The first version named only Windows binaries, so on Linux and
    /// macOS the panel offered four shells and every one of them failed to
    /// start -- caught by the CI of #168, which runs the terminal's gates
    /// on all three platforms. `cmd` has no counterpart off Windows, and
    /// the honest substitute is the system shell.
    #[note("session-shelltype-executable")]
    pub fn executable(self) -> &'static str {
        match (self, cfg!(windows)) {
            (Self::Cmd, true) => "cmd.exe",
            (Self::Cmd, false) => "sh",
            // PowerShell 7 when installed: 5.1 refuses `a && b`, the
            // one-liner every cargo instruction is written as.
            (Self::Pwsh, true) if pwsh_7_installed() => "pwsh.exe",
            (Self::Pwsh, true) => "powershell.exe",
            (Self::Pwsh, false) => "pwsh",
            (Self::Wsl, _) => "wsl.exe",
            (Self::GitBash, true) => "bash.exe",
            (Self::GitBash, false) => "bash",
        }
    }

    pub fn default_args(self) -> &'static [&'static str] {
        match self {
            Self::Cmd => &[],
            Self::Pwsh => &["-NoExit"],
            Self::Wsl => &[],
            Self::GitBash => &["-l", "-i"],
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Cmd => "⌘",
            Self::Pwsh => "⚡",
            Self::Wsl => "🐧",
            Self::GitBash => "🌿",
        }
    }

    /// **Where this shell should start**, given the folder in Windows form.
    ///
    /// WSL and Git Bash do not take `D:\\work\\app`: one wants
    /// `/mnt/d/work/app`, the other `/d/work/app`. The panel used to hand
    /// them `/mnt/d/CrawRAD` and `/d/CrawRAD` -- a mockup's paths, written
    /// in as literals -- so both opened in the IDE's own source folder
    /// whatever project was open. A path that is not a drive path is passed
    /// through: there is nothing to translate.
    ///
    /// # Examples
    ///
    /// ```
    /// use crawrad_terminal::ShellType;
    /// let here = r"D:\work\app";
    /// assert_eq!(ShellType::Pwsh.cwd_for(here), here);
    /// assert_eq!(ShellType::Wsl.cwd_for(here), "/mnt/d/work/app");
    /// assert_eq!(ShellType::GitBash.cwd_for(here), "/d/work/app");
    /// assert_eq!(ShellType::Wsl.cwd_for("/home/me"), "/home/me");
    /// ```
    pub fn cwd_for(self, windows: &str) -> String {
        let mut chars = windows.chars();
        let drive = match (chars.next(), chars.next()) {
            (Some(d), Some(':')) if d.is_ascii_alphabetic() => d.to_ascii_lowercase(),
            _ => return windows.to_string(),
        };
        let rest = windows[2..].replace('\\', "/");
        let rest = rest.trim_end_matches('/');
        match self {
            Self::Cmd | Self::Pwsh => windows.to_string(),
            Self::Wsl => format!("/mnt/{drive}{rest}"),
            Self::GitBash => format!("/{drive}{rest}"),
        }
    }
}

#[note("session-terminalsession")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalSession {
    pub id: String,
    pub title: String,
    pub shell: Option<ShellType>,
    pub cwd: String,
    pub timestamp: String,
    pub is_welcome: bool,
    pub buffer: Vec<String>,
}

impl TerminalSession {
    pub fn new_welcome() -> Self {
        Self {
            id: "welcome".to_string(),
            title: "Welcome".to_string(),
            shell: None,
            cwd: String::new(),
            timestamp: String::new(),
            is_welcome: true,
            buffer: Vec::new(),
        }
    }

    pub fn new_shell(shell: ShellType, cwd: impl Into<String>) -> Self {
        let cwd_str = cwd.into();
        let title = shell.display_name().to_string();
        let id = format!("{}-{}", title, fastrand_id());
        let timestamp = chrono_like_timestamp();
        let mut buffer = Vec::new();
        buffer.push(format!("Aefos Terminal — {} active", title));
        buffer.push(format!("Working Directory: {}", cwd_str));
        buffer.push(String::new());

        Self {
            id,
            title,
            shell: Some(shell),
            cwd: cwd_str,
            timestamp,
            is_welcome: false,
            buffer,
        }
    }

    pub fn append_output(&mut self, text: &str) {
        for line in text.lines() {
            self.buffer.push(line.to_string());
        }
    }
}

/// A session id no other session of this process has: it keys the
/// running shell, and two shells opened in the same tick used to share one
/// (nanoseconds % 9000) -- the second replaced the first, which died unseen.
fn fastrand_id() -> u32 {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

fn chrono_like_timestamp() -> String {
    // Generates a readable timestamp string without requiring chrono crate
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let hours = (secs / 3600) % 24;
    let minutes = (secs / 60) % 60;
    format!("{hours:02}:{minutes:02}")
}

#[cfg(test)]
#[path = "test/session/test.rs"]
mod tests;

/// Whether `pwsh.exe` (PowerShell 7) can be started: on `PATH`, where its
/// installer puts it.
fn pwsh_7_installed() -> bool {
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join("pwsh.exe").is_file()))
}
