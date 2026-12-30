//! The vendored makepad gate: **a patch that leaves must leave loudly.**
//!
//! # The disease this module cures
//!
//! `vendor/makepad-platform` is not a pristine copy of a dependency. It is
//! `makepad-platform 1.0.0` **plus five changes of ours**, and until
//! 02/12/2026 nothing in the tree said so. They arrived in a single commit,
//! `1733f11 "CrawRAD: the source, in the open"`, together with 174 other
//! files, so `git log` answered "when did this change?" with "when the
//! repository was born", for all of it, and `git blame` pointed every line of
//! someone else's framework at us.
//!
//! What that copy was carrying, recovered only by diffing it against the
//! published crate:
//!
//! | what | what was wrong without it |
//! |---|---|
//! | window icon | the class registered the stock Windows logo, so every makepad app wore it whatever icon the `.exe` embedded |
//! | `WM_CHAR` surrogate pair | each UTF-16 code unit was converted alone, and neither half of a surrogate pair is a character, so anything past U+FFFF — emoji above all — arrived broken |
//! | elided lifetimes | `Entry<K, V>` and `SplitUrl` trip `elided_lifetimes_in_paths`, which breaks any consumer that denies its warnings |
//! | Alt+Enter (#396) | DXGI's own full-screen toggle changed the swap chain under the renderer and the next `Present(..).unwrap()` died on `DXGI_ERROR_INVALID_CALL`: one accidental keystroke killed the app |
//! | shader cache (#733) | `D3DCompile` at every start was 13.5 s to the first frame; cached blobs make it 1.5 s from the second start |
//! | WARP fallback (#90) | a machine whose adapter cannot give Direct3D 11 panicked with no message, and a release build has no console to print one in: the window simply never appeared |
//!
//! Three of those six are an upstream `.unwrap()` killing the application.
//!
//! # Why a gate and not a note
//!
//! The source of truth is now the fork (`ModernRustWorks/makepad`, branch
//! `crawrad/1.0.0`), and this directory is materialized from it. That buys
//! real history, and it buys a real failure mode with it: a future
//! materialization, or a rebase onto a newer upstream tag, can drop one of
//! these patches **and everything still compiles**. No test turns red. The
//! loss shows up as Alt+Enter killing someone's app again, or as a customer
//! whose machine has no usable GPU watching a window that never opens — months
//! later, with nothing connecting it to the commit that did it.
//!
//! A rule in prose is a request. This module is the same rule as a test.
//!
//! # The rule
//!
//! Each entry in [`PATCHES`] names a file under `vendor/makepad-platform/src`
//! and a marker that must appear in it. A missing marker fails the gate and
//! names what was lost and where it came from. The stamp file
//! `vendor/makepad-platform/CRAWRAD-FORK.toml` must also be present and name
//! the fork commit the tree was materialized from, so "which version of the
//! fork is this?" has an answer that does not require diffing.
//!
//! The gate deliberately does **not** fetch the fork or shell out to git: a
//! test that needs the network is a test that gets skipped. It checks what is
//! on disk, which is what ships.

use std::path::Path;

/// One patch this tree must carry: where it lives, a marker unique to it, and
/// what breaks without it.
pub(super) struct Patch {
    pub file: &'static str,
    pub marker: &'static str,
    pub breaks: &'static str,
}

/// Every change the vendored tree carries over the published crate.
///
/// A marker is chosen to be specific to the patch and unlikely to be written
/// for another reason: an API name the upstream file never calls, or a comment
/// line the patch itself introduced.
pub(super) const PATCHES: &[Patch] = &[
    Patch {
        file: "src/os/windows/d3d11.rs",
        marker: "DXGI_MWA_NO_ALT_ENTER",
        breaks: "Alt+Enter changes the swap chain and the next Present() kills the app (#396)",
    },
    Patch {
        file: "src/os/windows/d3d11.rs",
        marker: "D3D_DRIVER_TYPE_WARP",
        breaks: "a machine without a Direct3D 11 GPU cannot open the app at all (#90)",
    },
    Patch {
        file: "src/os/windows/d3d11.rs",
        marker: "shader_cache::load",
        breaks: "every start recompiles every shader: 13.5 s to first frame instead of 1.5 s (#733)",
    },
    Patch {
        file: "src/os/windows/shader_cache.rs",
        marker: "pub fn store",
        breaks: "the compiled shader cache has no store side, so nothing is ever reused (#733)",
    },
    Patch {
        file: "src/shader_progress.rs",
        marker: "pub fn progress",
        breaks: "the splash cannot tell how much shader work is left",
    },
    Patch {
        file: "src/os/windows/win32_app.rs",
        marker: "PCWSTR(1 as _)",
        breaks: "the window wears the stock Windows logo instead of the app's own icon",
    },
    Patch {
        file: "src/os/windows/win32_app.rs",
        marker: "fn hold_back",
        breaks: "a resize or a one-shot timer that comes while a file dialog is open is lost",
    },
    Patch {
        file: "src/os/windows/win32_window.rs",
        marker: "pending_high_surrogate",
        breaks: "a character past U+FFFF (emoji) arrives broken from WM_CHAR",
    },
    Patch {
        file: "src/os/apple/macos/macos_window.rs",
        marker: "fn is_zoomed",
        breaks: "maximized is full screen on macOS, and hides the program that is run (#565)",
    },
    Patch {
        file: "src/os/apple/macos/macos_app.rs",
        marker: "the window opened behind",
        breaks: "a program run from the IDE opens behind it on macOS (#565)",
    },
    Patch {
        file: "src/component_map.rs",
        marker: "Entry<'_, K, V>",
        breaks: "an elided lifetime in a path breaks any consumer that denies its warnings",
    },
    Patch {
        file: "src/os/web/web.rs",
        marker: "pub fn set_back_depth",
        breaks: "the browser's Back button leaves the page instead of closing the screen (#313)",
    },
    Patch {
        file: "src/os/web/web.js",
        marker: "export class BackHistory",
        breaks: "the browser's Back button leaves the page instead of closing the screen (#313)",
    },
    Patch {
        file: "src/os/web/web.rs",
        marker: "to_wasm.u32_offset = block_end",
        breaks: "of several browser events sent together, only the first arrives (#313)",
    },
    Patch {
        file: "src/os/web/web.js",
        marker: "export class PhoneKeyboard",
        breaks: "nothing can be typed in the browser of a phone (#313)",
    },
    Patch {
        file: "src/os/web/web.js",
        marker: "timer.timer_id == args.id",
        breaks: "no timer ever stops in the browser: a finished slide keeps firing 60 times a second (#313)",
    },
    Patch {
        file: "src/os/web/web.rs",
        marker: "Cx::time_now() - self.os.start_time",
        breaks: "the clock stands at zero in the browser: slides and toasts never advance (#313)",
    },
    Patch {
        file: "src/os/web/web_gl.js",
        marker: "function needs_webgl2",
        breaks: "a browser without OES_standard_derivatives shows an almost empty page (#313)",
    },
    Patch {
        file: "src/os/web/web_gl.rs",
        marker: "vao.shader_id != sh.os_shader_id",
        breaks: "a reopened screen loses pieces in the browser, drawn with another shader's layout (#313)",
    },
    Patch {
        file: "src/cx_api.rs",
        marker: "pub fn release_closed_screens",
        breaks: "Back with a drop-down open leaves the whole app deaf to the pointer (#313)",
    },
    Patch {
        file: "src/os/windows/d3d11.rs",
        marker: "CRAWRAD: device lost",
        breaks: "a graphics driver restart (TDR) kills the IDE and its unsaved work (#363)",
    },
    Patch {
        file: "src/os/mod.rs",
        marker: "fn beside_program",
        breaks: "a published program finds its fonts only when started from its own folder",
    },
    Patch {
        file: "src/os/windows/d3d11.rs",
        marker: "self.buffer = None;",
        breaks: "a program that draws a different number of shapes each frame grows by 7 MB a second (#513)",
    },
    Patch {
        file: "src/os/windows/win32_window.rs",
        marker: "WM_GETMINMAXINFO if window.smallest_size",
        breaks: "a form's MinWidth and MinHeight are ignored on Windows (#508)",
    },
    Patch {
        file: "src/os/apple/macos/macos_window.rs",
        marker: "setContentMinSize",
        breaks: "a form's MinWidth and MinHeight are ignored on macOS (#508)",
    },
    Patch {
        file: "src/os/linux/x11/xlib_window.rs",
        marker: "XSetWMNormalHints",
        breaks: "a form's MinWidth and MinHeight are ignored on Linux (#508)",
    },
    Patch {
        file: "src/os/windows/windows.rs",
        marker: "the loop waits for a message",
        breaks: "after every event the app spins until the next 8 ms tick (#535)",
    },
    Patch {
        file: "src/live_cx.rs",
        marker: "does not watch the source of its screens",
        breaks: "a finished program reads all its source files ten times a second (#535)",
    },
    Patch {
        file: "src/os/windows/win32_window.rs",
        marker: "Ctrl+Backspace sends DEL",
        breaks: "Ctrl+Backspace writes a box into a text field (#556)",
    },
    Patch {
        file: "src/const_table.rs",
        marker: "four in each uniform vector",
        breaks: "a program with a grid does not open on a phone (#587)",
    },
    Patch {
        file: "src/os/linux/opengl.rs",
        marker: "as many numbers as the shader declares",
        breaks: "what is behind a new screen shows through it on a phone (#588)",
    },
    Patch {
        file: "src/os/linux/android/android_jni.rs",
        marker: "only the screen is changed for another one",
        breaks: "the program goes black when the phone changes to dark mode (#590)",
    },
];

/// The same for `vendor/makepad-draw`.
pub(super) const DRAW_PATCHES: &[Patch] = &[
    Patch {
        file: "src/text/layouter.rs",
        marker: "a position is measured from the text",
        breaks: "the caret, the selection and the click of a right-aligned field miss its text (#549)",
    },
    Patch {
        file: "src/text/layouter.rs",
        marker: "the space between two lines stays at the end of the first",
        breaks: "a line of a text that wraps starts with a space, and is not under the one above",
    },
];

/// The same for `vendor/makepad-widgets`.
pub(super) const WIDGETS_PATCHES: &[Patch] = &[
    Patch {
        file: "src/text_input.rs",
        marker: "the keys that go further than one letter",
        breaks: "Home, End and the word keys do nothing in a text field (#556)",
    },
    Patch {
        file: "src/window.rs",
        marker: "the content goes under the system's title bar",
        breaks: "on macOS the system's buttons cover what is at the top left of a program (#565)",
    },
    Patch {
        file: "src/portal_list.rs",
        marker: "a list shorter than its window is one view",
        breaks: "a list whose rows all fit shows a scroll bar (#575)",
    },
];

/// The stamp that says which fork commit this tree was materialized from.
pub(super) const STAMP: &str = "CRAWRAD-FORK.toml";

/// What the gate found missing. Empty means the tree still carries everything.
#[derive(Debug, Default)]
pub(super) struct Scan {
    /// `file: marker -- what breaks`, one per patch that is gone.
    pub lost: Vec<String>,
    /// Set when the stamp is absent, or present without a `commit`.
    pub stamp: Option<String>,
}

/// Reads the vendored tree at `vendor_dir` and reports what is missing.
///
/// A file that cannot be read counts as a lost patch rather than as a pass:
/// the whole point is that silence is the failure mode being guarded against.
pub(super) fn scan(vendor_dir: &Path, patches: &[Patch]) -> Scan {
    let mut scan = Scan::default();

    match std::fs::read_to_string(vendor_dir.join(STAMP)) {
        Ok(stamp) => {
            let named = stamp
                .lines()
                .map(str::trim)
                .filter(|l| !l.starts_with('#'))
                .any(|l| l.starts_with("commit") && l.contains('"') && !l.contains("\"\""));
            if !named {
                scan.stamp = Some(format!("{STAMP} names no `commit`"));
            }
        }
        Err(_) => scan.stamp = Some(format!("{STAMP} is missing")),
    }

    for patch in patches {
        let present = std::fs::read_to_string(vendor_dir.join(patch.file))
            .map(|source| source.contains(patch.marker))
            .unwrap_or(false);
        if !present {
            scan.lost.push(format!(
                "{}: `{}` -- without it, {}",
                patch.file, patch.marker, patch.breaks
            ));
        }
    }

    scan
}

#[cfg(test)]
#[path = "test/vendored_makepad_gate/test.rs"]
mod test;
