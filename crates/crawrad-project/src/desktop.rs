//! The project desktop: how the IDE looked when a project was left —
//! the window, the docks, the open tabs and the caret of each — kept in
//! `<project>/.crawrad/desktop.txt` and given back when the project opens again.
//!
//! The file is plain lines, so a hand edit or a merge conflict reads back as
//! well as it can: an unknown line is skipped, a tab whose file is gone is
//! dropped, and only a missing or foreign header throws the file away.

use crawrad_note::note;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

thread_local! {
    static CONFIG_DIR_OVERRIDE: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

/// Sets a thread-local override for the configuration directory where the dock layout is located.
/// When set to `Some(path)`, [`dock_layout_file_path`] resolves relative to `path`.
/// When set to `None`, path resolution falls back to the real IDE configuration folder.
pub fn set_config_folder_override(dir: Option<PathBuf>) {
    CONFIG_DIR_OVERRIDE.with(|cell| {
        *cell.borrow_mut() = dir;
    });
}

#[note("desktop-header")]
pub const HEADER: &str = "crawrad-desktop 1";

pub const DOCK_LAYOUT_FILE: &str = "makepad-dock-layout.ron";
/// The folder, under the IDE's own configuration, that holds one file
/// per project's desktop.
pub const DESKTOPS: &str = "desktops";
pub const DISCARDED: &str =
    "the saved panel layout could not be read whole and was discarded — showing the default";
pub const DOCK_WIDTH: f64 = 300.0;
pub const CHAT_WIDTH: f64 = 390.0;
/// The height the bottom panel is born at, counted from the bottom edge,
/// because a drop at an edge otherwise splits the editor in half.
pub const PROBLEMS_HEIGHT: f64 = 200.0;

pub fn dock_layout_file_path() -> Option<PathBuf> {
    if let Some(dir) = CONFIG_DIR_OVERRIDE.with(|cell| cell.borrow().clone()) {
        return Some(dir.join(DOCK_LAYOUT_FILE));
    }
    if let Some(env_dir) = std::env::var_os("CRAWRAD_CONFIG_DIR").filter(|s| !s.is_empty()) {
        return Some(PathBuf::from(env_dir).join(DOCK_LAYOUT_FILE));
    }
    Some(crate::workspace::config_folder()?.join(DOCK_LAYOUT_FILE))
}

#[note("desktop-windowplace")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowPlace {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub maximized: bool,
}

impl WindowPlace {
    #[note("desktop-windowplace-new")]
    pub fn new([x, y, width, height]: [f64; 4], maximized: bool) -> Self {
        Self {
            x,
            y,
            width,
            height,
            maximized,
        }
    }
}

#[note("desktop-tabplace")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabPlace {
    pub file: PathBuf,
    pub line: usize,
    pub byte: usize,
}

#[note("desktop-desktop")]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Desktop {
    pub window: Option<WindowPlace>,
    pub tabs: Vec<TabPlace>,
    /// The tab in front, an index into `tabs`; `None` is the designer.
    pub active: Option<usize>,
    /// The second editor: its file, whether the one in front is on the right,
    /// and the left one's share of the width, in thousandths.
    pub beside: Option<(PathBuf, bool, u16)>,
    /// The dock arrangement, in the dock's own text format, last in the file.
    pub dock: String,
}

impl Desktop {
    #[note("desktop-desktop-new")]
    pub fn new(window: WindowPlace, dock: String) -> Self {
        let window = Some(window);
        Self {
            window,
            dock,
            ..Self::default()
        }
    }

    /// Where a project's desktop used to be kept: inside the project.
    ///
    /// It is read once more so an existing one is not lost, and then
    /// removed. Nothing is written here any more.
    #[note("desktop-desktop-file-in")]
    pub fn file_in(root: &Path) -> PathBuf {
        root.join(".crawrad").join("desktop.txt")
    }

    /// **Where a project's desktop is kept**, outside the project.
    ///
    /// Window place, open tabs and dock arrangement are state of this
    /// machine and this person, not of the work. Written into the project
    /// they turn up as an untracked change in everyone's Source Control
    /// panel, travel into commits by accident, and are wiped by a
    /// `git clean`. The dock layout was already kept here; this is the rest
    /// of the same thing, in the same place.
    ///
    /// The name carries the project's own, for a person reading the folder,
    /// and a hash of its path, because two projects may share a name. Two
    /// spellings of one path therefore keep two desktops: the cost is a
    /// forgotten layout, never a wrong one.
    #[note("desktop-desktop-file-for")]
    pub fn file_for(root: &Path) -> Option<PathBuf> {
        Some(desktops_folder()?.join(format!("{}.txt", key_of(root))))
    }

    /// **Takes this project's desktop out of the project**, once.
    ///
    /// Called whenever a project opens, whether or not desktops are being
    /// saved: a person who turns the setting off must still get their
    /// repository back. Anything that fails is left alone -- this is
    /// housekeeping, and it never stands between a person and their project.
    #[note("desktop-desktop-leave-project")]
    pub fn leave_project(root: &Path) {
        let old = Self::file_in(root);
        if !old.is_file() {
            return;
        }
        // Only when there is nothing newer outside: a desktop saved since
        // the move is the one that matters.
        if let (Some(new), Ok(text)) = (Self::file_for(root), std::fs::read_to_string(&old))
            && !new.is_file()
            && let Some(dir) = new.parent()
            && std::fs::create_dir_all(dir).is_ok()
        {
            let _ = crawrad_os::safe_file::write(&new, text);
        }
        let _ = std::fs::remove_file(&old);
        // And the folder that held it, if it held nothing else. A project
        // may keep its own notes under `.crawrad`, and `remove_dir` refuses
        // a folder that is not empty, which is exactly the answer wanted.
        if let Some(dir) = old.parent() {
            let _ = std::fs::remove_dir(dir);
        }
    }

    #[note("desktop-desktop-with-tabs")]
    pub fn with_tabs(
        mut self,
        root: &Path,
        files: &[PathBuf],
        active: Option<usize>,
        caret: impl Fn(&Path) -> Option<(usize, usize)>,
    ) -> Self {
        self.tabs.clear();
        self.active = None;
        for (i, f) in files.iter().enumerate() {
            let Ok(rel) = f.strip_prefix(root) else {
                continue;
            };
            if active == Some(i) {
                self.active = Some(self.tabs.len());
            }
            let (line, byte) = caret(f).unwrap_or_default();
            let file = rel.to_path_buf();
            self.tabs.push(TabPlace { file, line, byte });
        }
        self
    }

    /// The second editor, when its file is inside `root`.
    pub fn with_beside(mut self, root: &Path, file: Option<&Path>, right: bool, left: u16) -> Self {
        let rel = file.and_then(|f| f.strip_prefix(root).ok());
        self.beside = rel.map(|f| (f.to_path_buf(), right, left));
        self
    }

    #[note("desktop-desktop-encode")]
    pub fn encode(&self) -> String {
        let mut s = format!("{HEADER}\n");
        if let Some(w) = self.window {
            let max = u8::from(w.maximized);
            s += &format!("window {} {} {} {} {max}\n", w.x, w.y, w.width, w.height);
        }
        for t in &self.tabs {
            let file = t.file.to_string_lossy().replace('\\', "/");
            s += &format!("tab {} {} {file}\n", t.line, t.byte);
        }
        if let Some(a) = self.active {
            s += &format!("active {a}\n");
        }
        if let Some((file, right, left)) = &self.beside {
            let file = file.to_string_lossy().replace('\\', "/");
            s += &format!("beside {} {left} {file}\n", u8::from(*right));
        }
        s + "dock\n" + &self.dock
    }

    #[note("desktop-desktop-decode")]
    pub fn decode(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if lines.next()?.trim() != HEADER {
            return None;
        }
        let mut d = Self::default();
        while let Some(line) = lines.next() {
            let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
            match word {
                "window" => d.window = window_of(rest),
                "tab" => d.tabs.extend(tab_of(rest)),
                "beside" => {
                    d.beside = tab_of(rest).map(|t| (t.file, t.line == 1, t.byte.min(1000) as u16));
                }
                "active" => d.active = rest.trim().parse().ok(),
                "dock" => {
                    d.dock = lines.collect::<Vec<_>>().join("\n");
                    break;
                }
                _ => {}
            }
        }
        d.active = d.active.filter(|a| *a < d.tabs.len());
        Some(d)
    }

    #[note("desktop-desktop-read")]
    pub fn read(root: &Path) -> Option<Self> {
        Self::leave_project(root);
        let file = Self::file_for(root)?;
        let mut d = Self::decode(&std::fs::read_to_string(file).ok()?)?;
        let active = d.active.map(|a| d.tabs[a].clone());
        d.tabs.retain(|t| root.join(&t.file).is_file());
        d.beside = d.beside.filter(|(file, ..)| root.join(file).is_file());
        d.active = active.and_then(|t| d.tabs.iter().position(|x| *x == t));
        Some(d)
    }

    /// Keeps this project's desktop, outside the project.
    ///
    /// # Errors
    ///
    /// When the folder cannot be made or the file cannot be written. A
    /// machine with no configuration folder at all answers `NotFound`
    /// rather than quietly writing into the project, which is the mistake
    /// this move exists to undo.
    #[note("desktop-desktop-write")]
    pub fn write(&self, root: &Path) -> std::io::Result<()> {
        let file = Self::file_for(root).ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "there is no configuration folder to keep the desktop in",
            )
        })?;
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        crawrad_os::safe_file::write(file, self.encode())
    }
}

/// The folder every project's desktop is kept in.
fn desktops_folder() -> Option<PathBuf> {
    if let Some(dir) = CONFIG_DIR_OVERRIDE.with(|cell| cell.borrow().clone()) {
        return Some(dir.join(DESKTOPS));
    }
    if let Some(env_dir) = std::env::var_os("CRAWRAD_CONFIG_DIR").filter(|s| !s.is_empty()) {
        return Some(PathBuf::from(env_dir).join(DESKTOPS));
    }
    Some(crate::workspace::config_folder()?.join(DESKTOPS))
}

/// The file name a project's desktop is kept under.
///
/// The project's own name first, so the folder can be read by a person, and
/// then a hash of the path, because two projects may be called `app`.
fn key_of(root: &Path) -> String {
    let path = root.to_string_lossy().replace('\\', "/");
    let path = path.trim_end_matches('/');
    // Lowercased on Windows, where two spellings name one folder; left as
    // it is elsewhere, where they do not.
    let path = match cfg!(windows) {
        true => path.to_lowercase(),
        false => path.to_string(),
    };
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in path.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let name: String = root
        .file_name()
        .map(|n| {
            n.to_string_lossy()
                .chars()
                .map(
                    |c| match c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                        true => c,
                        false => '-',
                    },
                )
                .take(40)
                .collect()
        })
        .unwrap_or_default();
    match name.is_empty() {
        true => format!("{hash:016x}"),
        false => format!("{name}-{hash:016x}"),
    }
}

pub(crate) fn window_of(rest: &str) -> Option<WindowPlace> {
    let n: Vec<f64> = rest
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    match n[..] {
        [x, y, width, height, max] if width > 0.0 && height > 0.0 => Some(WindowPlace {
            x,
            y,
            width,
            height,
            maximized: max != 0.0,
        }),
        _ => None,
    }
}

fn tab_of(rest: &str) -> Option<TabPlace> {
    let mut parts = rest.splitn(3, ' ');
    let line = parts.next()?.parse().ok()?;
    let byte = parts.next()?.parse().ok()?;
    let file: PathBuf = parts.next()?.trim().split('/').collect();
    (!file.as_os_str().is_empty()).then_some(TabPlace { file, line, byte })
}

#[cfg(test)]
#[path = "test/desktop/test.rs"]
mod tests;
