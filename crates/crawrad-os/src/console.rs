//! Attaching to the console that STARTED this process, instead of owning one.
//!
//! A visual IDE is not a console application. The Windows subsystem of an
//! executable is decided at link time and acted on by the operating system
//! BEFORE a single line of the program runs: a `console` binary gets a
//! terminal window the instant the process is created. That is why the
//! terminal always appeared first and the splash only afterwards -- nothing in
//! CrawRAD opened it, and nothing in CrawRAD could have closed it in time.
//!
//! Worse, that window is a visible top-level window of this very process, and
//! the splash closes as soon as it sees one, taking it for the application it
//! covers. So the debug build never showed a splash at all (issue #107).
//!
//! The binary is therefore a `windows` subsystem binary in every profile. What
//! this module gives back is the one thing that was worth having: when the IDE
//! IS started from a terminal (`cargo run`), it attaches to that terminal, so
//! output still lands where the person who typed the command is looking.
//! Started from a shortcut or Explorer, there is no parent console, nothing is
//! attached, and no window is created.

/// Attaches this process to its parent's console, when it has one.
///
/// Does nothing when there is no parent console -- a double-click must never
/// conjure a terminal.
#[cfg(target_os = "windows")]
pub fn attach_to_parent() {
    windows_impl::attach_to_parent();
}

/// No-op: consoles are a Windows subsystem concern.
///
/// Written as its own `const fn` rather than an empty branch inside one
/// function, so that nothing has to be silenced here: an empty body IS
/// const-able, and this crate's gate refuses a silenced lint.
#[cfg(not(target_os = "windows"))]
pub const fn attach_to_parent() {}

/// **Lets a Ctrl+C reach the children this process starts.**
///
/// A Windows process can have Ctrl+C ignored, and **the flag is inherited by
/// every child it creates**. When the terminal panel's shell inherits it,
/// writing the `ETX` byte into the pseudo-console still raises the event --
/// and every process in the pty ignores it. Measured here on 09/12/2026: a
/// `ping -n 30` kept printing for the full thirty seconds, and the command
/// typed after the interrupt only ran when the ping ended of its own accord.
///
/// Clearing the flag before the shell is started is what makes the panel's
/// Ctrl+C reach a `cargo run` it launched.
///
/// It costs this process nothing it wants: the IDE is a `windows` subsystem
/// binary with no console of its own, so default Ctrl+C handling has nothing
/// to act on here.
#[cfg(target_os = "windows")]
pub fn let_ctrl_c_reach_children() {
    windows_impl::let_ctrl_c_reach_children();
}

/// No-op: on Unix the signal goes to the foreground process group and no
/// flag is inherited.
#[cfg(not(target_os = "windows"))]
pub const fn let_ctrl_c_reach_children() {}

#[cfg(target_os = "windows")]
mod windows_impl {
    use std::ptr::null_mut;
    use windows_sys::Win32::Storage::FileSystem::{
        CREATE_ALWAYS, FILE_GENERIC_READ, FILE_GENERIC_WRITE, FILE_SHARE_READ, FILE_SHARE_WRITE,
        OPEN_EXISTING,
    };
    use windows_sys::Win32::System::Console::{
        ATTACH_PARENT_PROCESS, AttachConsole, STD_ERROR_HANDLE, STD_INPUT_HANDLE,
        STD_OUTPUT_HANDLE, SetStdHandle,
    };

    pub(super) fn attach_to_parent() {
        // SAFETY: `AttachConsole` takes a process id and returns zero when
        // there is no parent console to attach to, which is the normal case
        // for a double-click. Nothing is leaked on failure.
        let attached = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) } != 0;
        if !attached {
            return;
        }
        // Attaching gives the process a console, but the standard handles were
        // already decided when it started with none: they are invalid, and
        // `println!` would write nowhere. Reopening the console's own device
        // and installing it as the standard handles is what makes output
        // appear in the terminal the person typed into.
        redirect(STD_OUTPUT_HANDLE, w("CONOUT$"), FILE_GENERIC_WRITE);
        redirect(STD_ERROR_HANDLE, w("CONOUT$"), FILE_GENERIC_WRITE);
        redirect(STD_INPUT_HANDLE, w("CONIN$"), FILE_GENERIC_READ);
    }

    fn w(name: &str) -> Vec<u16> {
        name.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn redirect(which: u32, device: Vec<u16>, access: u32) {
        // SAFETY: `device` is a NUL-terminated UTF-16 name that outlives the
        // call; `CreateFileW` returns INVALID_HANDLE_VALUE on failure, which
        // is checked before the handle is installed.
        let handle = unsafe {
            windows_sys::Win32::Storage::FileSystem::CreateFileW(
                device.as_ptr(),
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null_mut(),
                OPEN_EXISTING,
                0,
                null_mut(),
            )
        };
        let _ = CREATE_ALWAYS;
        if handle.is_null() || handle == (-1isize) as _ {
            return;
        }
        // SAFETY: `handle` is a valid console handle this process owns.
        unsafe { SetStdHandle(which, handle) };
    }

    /// Clears an inherited "Ctrl+C is ignored" flag, so a child does not
    /// inherit it in turn.
    pub(super) fn let_ctrl_c_reach_children() {
        // SAFETY: `SetConsoleCtrlHandler(None, 0)` removes the "ignore"
        // setting and restores default handling. Passing a null handler with
        // `add = 0` is the documented way to do it, takes no pointer of ours,
        // and cannot fail in a way that matters: a process with no console
        // has nothing to restore.
        unsafe {
            windows_sys::Win32::System::Console::SetConsoleCtrlHandler(None, 0);
        }
    }
}

/// The group of processes the terminal behind `screen` listens to: the shell's own while it
/// waits at its prompt, another one's while it runs something.
#[cfg(unix)]
pub fn foreground_group(screen: &std::fs::File) -> Option<u32> {
    use std::os::fd::AsRawFd as _;
    // SAFETY: the descriptor is open while `screen` is borrowed, and the call only reads.
    let group = unsafe { libc::tcgetpgrp(screen.as_raw_fd()) };
    u32::try_from(group).ok()
}
