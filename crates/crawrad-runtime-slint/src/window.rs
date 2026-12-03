//! Window placement and state management for Slint applications.

/// Represents the window state of a form.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FormWindowState {
    #[default]
    Normal,
    Minimized,
    Maximized,
    FullScreen,
}

impl FormWindowState {
    pub fn from_property(prop: &str) -> Self {
        match prop {
            "wsMaximized" => Self::Maximized,
            "wsMinimized" => Self::Minimized,
            "wsFullScreen" => Self::FullScreen,
            _ => Self::Normal,
        }
    }
}

/// Computes centered window coordinates given monitor dimensions and form dimensions.
pub fn calculate_screen_center(
    monitor_w: f32,
    monitor_h: f32,
    form_w: f32,
    form_h: f32,
) -> (f32, f32) {
    let x = ((monitor_w - form_w) * 0.5).max(0.0);
    let y = ((monitor_h - form_h) * 0.5).max(0.0);
    (x, y)
}

/// Stack size reserved for the Slint UI thread on Windows (16 MiB).
///
/// Windows defaults the main thread to a 1 MiB stack, while Slint's
/// `slint::slint!` macro builds an entire component tree by value inside
/// `Inner*::new()` (`let mut _self = Self::default(); VRc::new(_self)`).
/// In unoptimized debug builds, forms with dozens of widgets and bound
/// properties overflow 1 MiB before the first frame (issue #80).
///
/// On Windows, `std::thread::Builder::stack_size` reserves virtual address
/// space (`STACK_SIZE_PARAM_IS_A_RESERVATION`) and commits physical pages
/// lazily as touched, so 16 MiB carries negligible memory overhead when unused.
pub const UI_THREAD_STACK_BYTES: usize = 16 * 1024 * 1024;

/// Runs a Slint application entry point with a UI thread stack large enough
/// for unoptimized debug builds.
///
/// On Windows, spawns a dedicated UI thread with [`UI_THREAD_STACK_BYTES`] of
/// stack space; Slint's winit backend enables `with_any_thread(true)` on
/// Windows, so window creation and the message pump run natively on that thread.
///
/// On non-Windows targets (Linux and macOS, whose default main-thread stack is
/// 8 MiB and where macOS AppKit requires the event loop on the main thread),
/// runs inline on the calling thread.
pub fn run_with_ui_stack<F>(entry: F)
where
    F: FnOnce() + Send + 'static,
{
    #[cfg(windows)]
    {
        let handle = std::thread::Builder::new()
            .name("slint-ui".to_string())
            .stack_size(UI_THREAD_STACK_BYTES)
            .spawn(entry)
            .expect("failed to spawn Slint UI thread");
        if let Err(payload) = handle.join() {
            std::panic::resume_unwind(payload);
        }
    }
    #[cfg(not(windows))]
    {
        entry();
    }
}
