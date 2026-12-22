//! Moving a file or a folder to the system's Recycle Bin or Trash (#347).
//!
//! `std` only removes for good. Each system keeps deleted items its own way:
//! the shell on Windows, `NSFileManager` on macOS, and the freedesktop Trash
//! folders on Linux. When the system refuses, the item stays where it is:
//! nothing here falls back to deleting it.

use crawrad_note::note;
use std::io;
use std::path::Path;

/// What this system calls the place, for a sentence: "the Recycle Bin".
pub const PLACE: &str = if cfg!(target_os = "windows") {
    "the Recycle Bin"
} else {
    "the Trash"
};

#[note("trash-move-to-trash")]
pub fn move_to_trash(item: &Path) -> io::Result<()> {
    // Asked first: the systems answer a missing item with a code, not a reason.
    std::fs::symlink_metadata(item)?;
    system::discard(&std::path::absolute(item)?)
}

#[cfg(target_os = "windows")]
mod system {
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use windows_sys::Win32::UI::Shell::{
        FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT,
        FOF_WANTNUKEWARNING, SHFILEOPSTRUCTW, SHFileOperationW,
    };

    pub fn discard(item: &Path) -> io::Result<()> {
        // The list of names ends with an empty one: two zeros.
        let from: Vec<u16> = item.as_os_str().encode_wide().chain([0, 0]).collect();
        // SAFETY: every field of `SHFILEOPSTRUCTW` accepts zero (no owner
        // window, no destination, no title).
        let mut job: SHFILEOPSTRUCTW = unsafe { core::mem::zeroed() };
        job.wFunc = FO_DELETE;
        job.pFrom = from.as_ptr();
        // The nuke warning is what keeps this honest: on a drive with no bin
        // the shell would delete for good, and it asks first.
        job.fFlags =
            (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT | FOF_WANTNUKEWARNING)
                as u16;
        // SAFETY: `job` and the list it points to outlive the call, which
        // returns only when the operation is over.
        let code = unsafe { SHFileOperationW(&mut job) };
        if code != 0 {
            return Err(io::Error::other(format!(
                "the Recycle Bin refused it (code {code})"
            )));
        }
        if job.fAnyOperationsAborted != 0 {
            return Err(io::Error::other(
                "the move to the Recycle Bin was cancelled",
            ));
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
mod system {
    use std::ffi::{CStr, CString, c_char, c_void};
    use std::io;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    type Id = *mut c_void;

    #[link(name = "Foundation", kind = "framework")]
    unsafe extern "C" {}

    #[link(name = "objc")]
    unsafe extern "C" {
        fn objc_getClass(name: *const c_char) -> Id;
        fn sel_registerName(name: *const c_char) -> Id;
        fn objc_msgSend();
        fn objc_autoreleasePoolPush() -> *mut c_void;
        fn objc_autoreleasePoolPop(pool: *mut c_void);
    }

    /// Sends a message that takes at most one pointer and answers with one.
    ///
    /// # Safety
    ///
    /// `to` answers `name`, whose one argument, if any, is a pointer like `arg`.
    unsafe fn send(to: Id, name: &CStr, arg: *const c_void) -> *mut c_void {
        // SAFETY: the C calling convention passes an argument the method does
        // not take in a register it does not read.
        unsafe {
            let call: unsafe extern "C" fn(Id, Id, *const c_void) -> *mut c_void =
                core::mem::transmute(objc_msgSend as *const ());
            call(to, sel_registerName(name.as_ptr()), arg)
        }
    }

    pub fn discard(item: &Path) -> io::Result<()> {
        let path = CString::new(item.as_os_str().as_bytes())?;
        // SAFETY: the classes and methods are Foundation's, linked above; every
        // object is autoreleased into the pool, popped after the last use.
        unsafe {
            let pool = objc_autoreleasePoolPush();
            let text = send(
                objc_getClass(c"NSString".as_ptr()),
                c"stringWithUTF8String:",
                path.as_ptr().cast(),
            );
            let url = send(objc_getClass(c"NSURL".as_ptr()), c"fileURLWithPath:", text);
            let files = send(
                objc_getClass(c"NSFileManager".as_ptr()),
                c"defaultManager",
                core::ptr::null(),
            );
            let mut error: Id = core::ptr::null_mut();
            let trash: unsafe extern "C" fn(Id, Id, Id, *mut Id, *mut Id) -> i8 =
                core::mem::transmute(objc_msgSend as *const ());
            let moved = trash(
                files,
                sel_registerName(c"trashItemAtURL:resultingItemURL:error:".as_ptr()),
                url,
                core::ptr::null_mut(),
                &mut error,
            );
            let answer = if moved != 0 {
                Ok(())
            } else {
                Err(io::Error::other(reason(error)))
            };
            objc_autoreleasePoolPop(pool);
            answer
        }
    }

    /// The system's own words for the failure.
    ///
    /// # Safety
    ///
    /// `error` is null or a live `NSError`.
    unsafe fn reason(error: Id) -> String {
        let unknown = "the Trash refused it".to_string();
        if error.is_null() {
            return unknown;
        }
        // SAFETY: an `NSError` answers `localizedDescription` with an
        // `NSString`, whose `UTF8String` lives as long as the pool.
        unsafe {
            let text = send(error, c"localizedDescription", core::ptr::null());
            let bytes = send(text, c"UTF8String", core::ptr::null()) as *const c_char;
            if bytes.is_null() {
                unknown
            } else {
                CStr::from_ptr(bytes).to_string_lossy().into_owned()
            }
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
mod system {
    use std::io;
    use std::path::{Path, PathBuf};

    /// The home Trash, or the one at the top of the item's own disk: a rename
    /// does not cross disks (the freedesktop.org Trash specification 1.0).
    pub fn discard(item: &Path) -> io::Result<()> {
        let home = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::home_dir().map(|h| h.join(".local/share")));
        if let Some(data) = home {
            match super::freedesktop::put(item, &data.join("Trash"), item) {
                Err(e) if e.kind() == io::ErrorKind::CrossesDevices => {}
                answer => return answer,
            }
        }
        let (top, user) = disk_top(item)?;
        let inside = item.strip_prefix(&top).unwrap_or(item);
        super::freedesktop::put(item, &top.join(format!(".Trash-{user}")), inside)
    }

    #[cfg(unix)]
    fn disk_top(item: &Path) -> io::Result<(PathBuf, u32)> {
        use std::os::unix::fs::MetadataExt;
        let user = std::fs::metadata("/proc/self")?.uid();
        let disk = std::fs::symlink_metadata(item)?.dev();
        let mut top = item.to_path_buf();
        while let Some(above) = top.parent() {
            if std::fs::metadata(above)?.dev() != disk {
                break;
            }
            top = above.to_path_buf();
        }
        Ok((top, user))
    }

    #[cfg(not(unix))]
    fn disk_top(_item: &Path) -> io::Result<(PathBuf, u32)> {
        Err(io::Error::other("this system has no Trash"))
    }
}

/// The freedesktop Trash folder: the item under `files/`, and where it came
/// from under `info/`. Compiled everywhere so that every machine tests it.
#[cfg(any(test, not(any(target_os = "windows", target_os = "macos"))))]
mod freedesktop {
    use std::io::{self, Write};
    use std::path::Path;

    /// Moves `item` into `trash`, recording `origin` as its place.
    pub fn put(item: &Path, trash: &Path, origin: &Path) -> io::Result<()> {
        let (files, info) = (trash.join("files"), trash.join("info"));
        std::fs::create_dir_all(&files)?;
        std::fs::create_dir_all(&info)?;
        let name = item
            .file_name()
            .ok_or_else(|| io::Error::other("a disk's root cannot go to the Trash"))?
            .to_string_lossy();
        for n in 1..10_000 {
            let own = if n == 1 {
                name.to_string()
            } else {
                format!("{name}.{n}")
            };
            let note = info.join(format!("{own}.trashinfo"));
            // The info file is created first and only if new: it is what
            // reserves the name.
            let mut file = match std::fs::File::create_new(&note) {
                Ok(file) => file,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            };
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let moved = write!(
                file,
                "[Trash Info]\nPath={}\nDeletionDate={}\n",
                escaped(origin),
                date(secs)
            )
            .and_then(|()| std::fs::rename(item, files.join(&own)));
            if moved.is_err() {
                let _ = std::fs::remove_file(&note);
            }
            return moved;
        }
        Err(io::Error::other(
            "the Trash is full of items with this name",
        ))
    }

    /// The path as the specification writes it: a URL's escapes, `/` kept.
    pub fn escaped(path: &Path) -> String {
        path.to_string_lossy()
            .bytes()
            .map(|b| match b {
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                    char::from(b).to_string()
                }
                _ => format!("%{b:02X}"),
            })
            .collect()
    }

    /// `YYYY-MM-DDThh:mm:ss` of a Unix time (civil-from-days).
    pub fn date(secs: u64) -> String {
        let (days, rest) = (secs / 86_400, secs % 86_400);
        let z = days + 719_468;
        let era = z / 146_097;
        let doe = z % 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + u64::from(month <= 2);
        format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}",
            rest / 3600,
            rest / 60 % 60,
            rest % 60
        )
    }
}

#[cfg(test)]
#[path = "test/trash/test.rs"]
mod tests;
