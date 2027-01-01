//! **A process and everything it starts, ended together.**
//!
//! Killing a process on Windows kills that one process: its children live on
//! with a dead parent. rust-analyzer starts `cargo check` (flycheck), `cargo
//! check` starts `rustc`; killing rust-analyzer left them **orphaned**, holding
//! the project's build lock and the pipes the IDE was reading.
//!
//! The Windows answer is a *job object*: a process assigned to a job stays in
//! it, and so does every process it starts afterwards. Ending the job ends
//! all of them. The job here is also *kill on close*: if the IDE dies without
//! calling [`ProcessTree::end`], Windows ends the tree when the last handle
//! closes — the IDE's own exit closes it.
//!
//! On other platforms the tree is only the process (`end` kills it); their
//! orphans are a separate matter.

use crawrad_note::note;
use std::process::Child;

#[note("tree-processtree")]
#[derive(Debug)]
pub struct ProcessTree {
    /// The job handle, as an integer so the type stays `Send + Sync`.
    #[cfg(windows)]
    job: isize,
    #[cfg(not(windows))]
    pid: u32,
}

#[cfg(windows)]
mod win {
    pub use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    pub use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JobObjectBasicAccountingInformation, JobObjectExtendedLimitInformation,
        QueryInformationJobObject, SetInformationJobObject, TerminateJobObject,
    };
    pub use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_SET_QUOTA, PROCESS_TERMINATE,
    };
}

/// Whether the process `pid` started another that still runs. A tree does not tell: what
/// the PowerShell of the Microsoft Store starts is never in the tree of who started it.
/// The console host Windows gives to a program with no console is not counted.
#[cfg(windows)]
pub fn has_children(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp as list;
    // SAFETY: a list of the processes of now, ours until it is closed below.
    let all = unsafe { list::CreateToolhelp32Snapshot(list::TH32CS_SNAPPROCESS, 0) };
    if all == INVALID_HANDLE_VALUE {
        return false;
    }
    // SAFETY: zeroed is a valid value of this plain C struct.
    let mut one: list::PROCESSENTRY32W = unsafe { std::mem::zeroed() };
    one.dwSize = std::mem::size_of_val(&one) as u32;
    // SAFETY: the list is open and `one` says its own size, here and in the loop.
    let mut more = unsafe { list::Process32FirstW(all, &raw mut one) } != 0;
    let mut found = false;
    while more && !found {
        let name = one.szExeFile.split(|unit| *unit == 0).next().unwrap_or(&[]);
        let host = String::from_utf16_lossy(name).eq_ignore_ascii_case("conhost.exe");
        found = one.th32ParentProcessID == pid && one.th32ProcessID != pid && !host;
        // SAFETY: as above.
        more = unsafe { list::Process32NextW(all, &raw mut one) } != 0;
    }
    // SAFETY: opened above, closed once.
    unsafe { CloseHandle(all) };
    found
}

impl ProcessTree {
    #[note("tree-processtree-adopt")]
    #[cfg(target_os = "windows")]
    pub fn adopt(child: &Child) -> std::io::Result<Self> {
        use std::os::windows::io::AsRawHandle;
        use win::*;
        let tree = Self::new_job()?;
        // SAFETY: `job` is ours; the process handle belongs to `child`, alive
        // for the call.
        match unsafe {
            AssignProcessToJobObject(tree.job as HANDLE, child.as_raw_handle() as HANDLE)
        } {
            0 => Err(std::io::Error::last_os_error()),
            _ => Ok(tree),
        }
    }

    /// As [`ProcessTree::adopt`], for a command that runs to its end: only
    /// [`ProcessTree::end`] kills. What the command leaves running on purpose, as a build
    /// cache does, goes on when the tree is dropped.
    #[cfg(target_os = "windows")]
    pub(crate) fn follow(child: &Child) -> std::io::Result<Self> {
        use std::os::windows::io::AsRawHandle;
        use win::*;
        let tree = Self::bare_job()?;
        // SAFETY: as in `adopt`.
        match unsafe {
            AssignProcessToJobObject(tree.job as HANDLE, child.as_raw_handle() as HANDLE)
        } {
            0 => Err(std::io::Error::last_os_error()),
            _ => Ok(tree),
        }
    }

    /// As on Windows; the tree is only the process.
    #[cfg(not(target_os = "windows"))]
    pub(crate) fn follow(child: &Child) -> std::io::Result<Self> {
        Self::adopt(child)
    }

    /// An anonymous job, with no limit.
    #[cfg(target_os = "windows")]
    fn bare_job() -> std::io::Result<Self> {
        use win::*;
        // SAFETY: no attributes and no name: an anonymous job owned by us.
        let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if job.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Self { job: job as isize })
    }

    /// An anonymous job that kills what is in it when its handle closes.
    #[cfg(target_os = "windows")]
    fn new_job() -> std::io::Result<Self> {
        use win::*;
        let tree = Self::bare_job()?;
        // SAFETY: zeroed is a valid value of this plain C struct.
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: `job` is ours and open; the pointer and size describe
        // `limits`, which outlives the call.
        let set = unsafe {
            SetInformationJobObject(
                tree.job as HANDLE,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                std::mem::size_of_val(&limits) as u32,
            )
        };
        match set {
            0 => Err(std::io::Error::last_os_error()),
            _ => Ok(tree),
        }
    }

    #[note("tree-processtree-adopt-pid")]
    #[cfg(target_os = "windows")]
    pub fn adopt_pid(pid: u32) -> std::io::Result<Self> {
        use win::*;
        // SAFETY: a handle asked for by pid, closed below whatever happens.
        let process = unsafe { OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, 0, pid) };
        if process.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: the job is ours and `process` is open until the close.
        let adopted = Self::new_job().and_then(|tree| {
            match unsafe { AssignProcessToJobObject(tree.job as HANDLE, process) } {
                0 => Err(std::io::Error::last_os_error()),
                _ => Ok(tree),
            }
        });
        // SAFETY: opened above, closed once.
        unsafe { CloseHandle(process) };
        adopted
    }

    #[note("tree-processtree-adopt-pid-2")]
    #[cfg(not(target_os = "windows"))]
    pub fn adopt_pid(pid: u32) -> std::io::Result<Self> {
        Ok(Self { pid })
    }

    #[note("tree-processtree-adopt-2")]
    #[cfg(not(target_os = "windows"))]
    pub fn adopt(child: &Child) -> std::io::Result<Self> {
        Ok(Self { pid: child.id() })
    }

    #[note("tree-processtree-alive")]
    #[cfg(target_os = "windows")]
    pub fn alive(&self) -> u32 {
        use win::*;
        // SAFETY: zeroed is a valid value of this plain C struct.
        let mut info: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: the job is open while `self` lives; pointer and size
        // describe `info`.
        let ok = unsafe {
            QueryInformationJobObject(
                self.job as HANDLE,
                JobObjectBasicAccountingInformation,
                (&raw mut info).cast(),
                std::mem::size_of_val(&info) as u32,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 { 0 } else { info.ActiveProcesses }
    }

    #[note("tree-processtree-alive-2")]
    #[cfg(not(target_os = "windows"))]
    pub fn alive(&self) -> u32 {
        u32::from(std::path::Path::new(&format!("/proc/{}", self.pid)).exists())
    }

    #[note("tree-processtree-end")]
    #[cfg(target_os = "windows")]
    pub fn end(&self) {
        // SAFETY: the job is open while `self` lives.
        unsafe { win::TerminateJobObject(self.job as win::HANDLE, 1) };
    }

    #[note("tree-processtree-end-2")]
    #[cfg(not(target_os = "windows"))]
    pub fn end(&self) {
        let _ = crate::process::no_console("kill")
            .args(["-9", &self.pid.to_string()])
            .status();
    }
}

#[cfg(windows)]
impl Drop for ProcessTree {
    fn drop(&mut self) {
        // SAFETY: the handle is ours and closed once. Kill-on-close ends
        // whatever is still in the tree, unless it only follows.
        unsafe { win::CloseHandle(self.job as win::HANDLE) };
    }
}

#[cfg(test)]
#[path = "test/tree/test.rs"]
mod tests;
