//! **A form whose `Position` is `poScreenCenter` opens centred**.
//!
//! Makepad 1.0 opens a window where the system puts it (`CW_USEDEFAULT`,
//! `makepad-platform-1.0.0/src/os/windows/win32_window.rs:336`) and publishes
//! no screen size: `DisplayContext.screen_size` is the window's, and
//! `WindowGeom` carries the window's position and sizes only
//! (`src/event/window.rs:12-21`). The monitor comes from `crawrad-os`, the one
//! crate that may ask the system, taken without its default features — the
//! generated app compiles `monitor_at` and nothing else of it.
//!
//! The units are Makepad's own: `WindowGeom.position` is in physical pixels
//! (`GetWindowRect`, `win32_window.rs:906-911`), `outer_size` is logical
//! (`:923-929`), and `RepositionWindow` takes a logical point that it
//! multiplies by the DPI factor (`:932-946`).

use crawrad_note::note;
use crawrad_os::ScreenRect;
use makepad_widgets::*;

#[note("window-centred-in")]
pub fn centred_in(work: ScreenRect, outer: DVec2, dpi: f64) -> DVec2 {
    let dpi = if dpi > 0.0 { dpi } else { 1.0 };
    let (w, h) = (outer.x * dpi, outer.y * dpi);
    let x = work.x + ((work.width - w) / 2.0).max(0.0);
    let y = work.y + ((work.height - h) / 2.0).max(0.0);
    dvec2(x / dpi, y / dpi)
}

#[note("window-centre")]
pub fn centre(cx: &mut Cx, e: &WindowGeomChangeEvent) -> bool {
    let g = &e.new_geom;
    let Some(monitor) = crawrad_os::monitor_at((g.position.x, g.position.y)) else {
        return false;
    };
    let at = centred_in(monitor.work, g.outer_size, g.dpi_factor);
    cx.push_unique_platform_op(CxOsOp::RepositionWindow(e.window_id, at));
    true
}

pub fn on_screen(geom: &makepad_widgets::makepad_platform::event::WindowGeom) -> ScreenRect {
    let (p, s) = (geom.position, geom.outer_size);
    ScreenRect::of_window([p.x, p.y], [s.x, s.y], geom.dpi_factor)
}

pub fn centre_in_physical_pixels(
    geom: &makepad_widgets::makepad_platform::event::WindowGeom,
) -> (f64, f64) {
    let r = placed(geom);
    (r.x + r.width / 2.0, r.y + r.height / 2.0)
}

/// Where the window is now, in physical pixels.
///
/// The system says it. `geom` answers only when the system cannot: under an interface
/// zoom its `dpi_factor` is the zoomed one and its `outer_size` is not, so the two
/// multiplied are not the window, and a maximized IDE looked restored.
pub fn placed(geom: &makepad_widgets::makepad_platform::event::WindowGeom) -> ScreenRect {
    crawrad_os::main_window_rect().unwrap_or_else(|| on_screen(geom))
}

/// Whether a window fills the work area, 2 px of DPI rounding allowed.
fn covers(window: ScreenRect, work: ScreenRect) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() <= 2.0;
    near(window.x, work.x)
        && near(window.y, work.y)
        && near(window.width, work.width)
        && near(window.height, work.height)
}

/// A window moved or sized from OUTSIDE its title-bar button — dragged, snapped,
/// Win+arrow, another program: its new "maximized" state, when it changed.
///
/// Maximized means covering the work area of the monitor under the window's
/// centre (2 px of DPI rounding allowed). Maximized from outside, Restore goes
/// back to the rectangle the window had just before; restored, there is
/// nothing to go back to.
#[note("window-followed")]
pub fn followed(event: &Event, maximized: &mut bool, restore_to: &mut Option<ScreenRect>) -> bool {
    let Event::WindowGeomChange(change) = event else {
        return false;
    };
    let now = placed(&change.new_geom);
    let Some(area) = crawrad_os::monitor_at(centre_in_physical_pixels(&change.new_geom)) else {
        return false;
    };
    let covers = covers(now, area.work);
    if covers == *maximized {
        return false;
    }
    *maximized = covers;
    *restore_to = covers.then(|| on_screen(&change.old_geom));
    true
}

/// Whether a press at `at` is outside `popup`, which is on screen: what is
/// hidden, or was not laid out yet, is not pressed around.
pub fn pressed_outside(cx: &Cx, popup: &ViewRef, at: DVec2) -> bool {
    let rect = popup.area().rect(cx);
    popup.visible() && rect.size.x > 10.0 && rect.size.y > 10.0 && !rect.contains(at)
}

#[cfg(test)]
#[path = "test/window/test.rs"]
mod tests;

/// Maximized, the window covers the monitor's WORK area: not the taskbar,
/// and not the frame overhang Windows adds to a borderless window, which
/// pushed the caption's Close button off the screen (#405). Installs, once,
/// the same handling the IDE's window has (`crawrad_os::prepare_main_window`);
/// the system's own maximize — the caption button, a double-click, Win+Up —
/// then lands in the work area. `false` until the window exists.
#[note("window-keep-off-taskbar")]
pub fn keep_off_taskbar() -> bool {
    use std::sync::atomic::{AtomicBool, Ordering};
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.load(Ordering::SeqCst) {
        return true;
    }
    let done = crawrad_os::prepare_main_window();
    DONE.store(done, Ordering::SeqCst);
    done
}
