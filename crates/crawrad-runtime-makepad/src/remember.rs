//! **A program opens as its window was left** (`RememberWindow`).
//!
//! [`WindowMemory`] follows the main window's events: it keeps where the window
//! was, how big, and whether it was maximized, in a small text file in the
//! person's own folder, and puts the window back the next time.
//!
//! The first time there is no file, and the window opens as the form was
//! designed. Where the system does not say which monitors there are (macOS and
//! Linux), the size and the maximize come back and the system chooses the place,
//! so a window never opens on a monitor that is gone.

use std::path::{Path, PathBuf};

use crawrad_note::note;
use crawrad_os::ScreenRect;
use makepad_widgets::makepad_platform::event::WindowGeom;
use makepad_widgets::*;

/// The first line of the file.
const HEADER: &str = "crawrad-window 1";
/// A minimized window is parked far off every monitor by Windows.
const PARKED: f64 = -30_000.0;
/// How much of the title bar has to be on the monitor to be dragged by.
const GRIP: f64 = 120.0;

/// Where a window was, how big, and whether it was maximized.
#[note("remember-kept")]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Kept {
    /// The top left corner, in the pixels of the screen.
    pub at: (f64, f64),
    /// The size a restored window has, in the units of the form.
    pub size: (f64, f64),
    pub maximized: bool,
}

impl Kept {
    /// The text of the file.
    #[note("remember-kept-write")]
    pub fn write(&self) -> String {
        format!(
            "{HEADER}\nat {} {}\nsize {} {}\nmaximized {}\n",
            self.at.0, self.at.1, self.size.0, self.size.1, self.maximized
        )
    }

    /// What a file says, or nothing when it is not one of ours, or is broken.
    #[note("remember-kept-read")]
    pub fn read(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        (lines.next()? == HEADER).then_some(())?;
        let mut kept = Self::default();
        for line in lines {
            let words: Vec<&str> = line.split_whitespace().collect();
            match words[..] {
                ["at", x, y] => kept.at = pair(x, y)?,
                ["size", w, h] => kept.size = pair(w, h)?,
                ["maximized", m] => kept.maximized = m == "true",
                _ => {}
            }
        }
        (kept.size.0 >= 1.0 && kept.size.1 >= 1.0).then_some(kept)
    }
}

fn pair(a: &str, b: &str) -> Option<(f64, f64)> {
    let number = |t: &str| t.parse::<f64>().ok().filter(|n| n.is_finite());
    Some((number(a)?, number(b)?))
}

/// Where a program keeps its window: `window.txt` in its folder of the person.
///
/// Nowhere in a browser or on a phone, where the window is the system's.
#[note("remember-place")]
pub fn place(app: &str) -> Option<PathBuf> {
    let var = |key| std::env::var_os(key).filter(|v| !v.is_empty());
    let base = if cfg!(windows) {
        PathBuf::from(var("APPDATA")?)
    } else if cfg!(target_os = "macos") {
        PathBuf::from(var("HOME")?).join("Library/Application Support")
    } else if cfg!(target_os = "linux") {
        var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| Some(PathBuf::from(var("HOME")?).join(".config")))?
    } else {
        return None;
    };
    Some(base.join(app).join("window.txt"))
}

/// Where a window kept as `window` opens on a monitor whose work area is `work`.
///
/// The same place while its title bar can be reached; otherwise inside the
/// monitor, and no bigger than it.
#[note("remember-reachable")]
pub fn reachable(window: ScreenRect, work: ScreenRect) -> ScreenRect {
    let shown = window.right().min(work.right()) - window.x.max(work.x);
    let title_seen = window.y >= work.y - 16.0 && window.y <= work.bottom() - 32.0;
    if title_seen && shown >= GRIP.min(window.width) {
        return window;
    }
    let (width, height) = (window.width.min(work.width), window.height.min(work.height));
    ScreenRect {
        x: window.x.clamp(work.x, work.right() - width),
        y: window.y.clamp(work.y, work.bottom() - height),
        width,
        height,
    }
}

/// The memory of the main window of a program.
#[note("remember-windowmemory")]
#[derive(Debug, Default)]
pub struct WindowMemory {
    window: Option<WindowId>,
    now: Kept,
}

impl WindowMemory {
    /// Follows one event of the program named `app`; called with every one.
    ///
    /// The first news of the window puts it back as it was left, and only then
    /// the answer is `true`: what the form asks for its first opening
    /// (`WindowState`, `Position`) is not to be done.
    #[note("remember-windowmemory-follow")]
    pub fn follow(&mut self, cx: &mut Cx, event: &Event, app: &str) -> bool {
        match event {
            Event::WindowGeomChange(e) => {
                let first = self.window.is_none();
                if *self.window.get_or_insert(e.window_id) != e.window_id {
                    return false;
                }
                self.see(&e.new_geom);
                let kept = first.then(|| read(&place(app)?)).flatten();
                if let Some(kept) = kept {
                    self.now = kept;
                    put_back(cx, e.window_id, &e.new_geom, kept);
                }
                return kept.is_some();
            }
            Event::WindowCloseRequested(e) if self.window == Some(e.window_id) => self.keep(app),
            Event::WindowClosed(e) if self.window == Some(e.window_id) => self.keep(app),
            Event::Shutdown if self.window.is_some() => self.keep(app),
            _ => {}
        }
        false
    }

    /// The window as `geom` tells it. Maximized, the place and the size to go
    /// back to stay the ones it had before; minimized, nothing changes.
    fn see(&mut self, geom: &WindowGeom) {
        let size = if cfg!(target_os = "macos") {
            geom.outer_size
        } else {
            geom.inner_size
        };
        if geom.position.x <= PARKED || size.x < 1.0 || size.y < 1.0 {
            return;
        }
        self.now.maximized = geom.is_fullscreen;
        if !geom.is_fullscreen {
            self.now.at = (geom.position.x, geom.position.y);
            self.now.size = (size.x, size.y);
        }
    }

    /// Writes the file. A window only dragged sends no news, so its place is
    /// asked of the system here.
    fn keep(&mut self, app: &str) {
        let dragged = crawrad_os::main_window_rect().filter(|r| r.x > PARKED);
        if let Some(r) = dragged.filter(|_| !self.now.maximized) {
            self.now.at = (r.x, r.y);
        }
        if self.now.size.0 >= 1.0
            && let Some(file) = place(app)
        {
            write(&file, self.now);
        }
    }
}

fn read(file: &Path) -> Option<Kept> {
    Kept::read(&std::fs::read_to_string(file).ok()?)
}

/// A program that cannot keep its window runs all the same.
fn write(file: &Path, kept: Kept) {
    if let Some(folder) = file.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let _ = std::fs::write(file, kept.write());
}

/// Asks the platform for the window as it was. The operations are taken from
/// the last to the first: it moves, takes its size, and only then maximizes, so
/// that Restore goes back to the size it had.
fn put_back(cx: &mut Cx, window: WindowId, geom: &WindowGeom, kept: Kept) {
    let dpi = if geom.dpi_factor > 0.0 {
        geom.dpi_factor
    } else {
        1.0
    };
    let was = ScreenRect::of_window([kept.at.0, kept.at.1], [kept.size.0, kept.size.1], dpi);
    let centre = (was.x + was.width / 2.0, was.y + was.height / 2.0);
    let on = crawrad_os::monitor_at(centre).map(|m| reachable(was, m.work));
    let size = on.map_or(dvec2(kept.size.0, kept.size.1), |r| {
        dvec2(r.width / dpi, r.height / dpi)
    });
    if kept.maximized {
        cx.push_unique_platform_op(CxOsOp::MaximizeWindow(window));
    }
    cx.push_unique_platform_op(CxOsOp::ResizeWindow(window, size));
    if let Some(r) = on {
        let at = dvec2(r.x / dpi, r.y / dpi);
        cx.push_unique_platform_op(CxOsOp::RepositionWindow(window, at));
    }
}

#[cfg(test)]
#[path = "test/remember/test.rs"]
mod tests;
