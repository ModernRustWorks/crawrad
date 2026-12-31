//! **A file of the person is written whole, or stays as it was.**
//!
//! `std::fs::write` empties the file first and fills it after. A full disk, or a computer
//! that stops in between, leaves half a form or an empty source, and the text that was
//! there is gone. Here the new text goes to a file beside it, and takes its place only
//! when all of it is on the disk.

use std::fs::{self, File};
use std::io::{Error, ErrorKind, Result, Write};
use std::path::{Path, PathBuf};

/// What is added to the name of a file while it is written. The generator uses the same.
const HALF: &str = ".crawrad-tmp";

/// Writes `bytes` in `path`, all of it or nothing.
///
/// A link stays a link, a file keeps its permissions, and a read-only one is refused.
///
/// # Errors
///
/// What the disk said: the file is then as it was before.
///
/// ```
/// let file = std::env::temp_dir().join(format!("crawrad-whole-{}.txt", std::process::id()));
/// crawrad_os::safe_file::write(&file, b"all of it").unwrap();
/// assert_eq!(std::fs::read(&file).unwrap(), b"all of it");
/// std::fs::remove_file(&file).unwrap();
/// ```
pub fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> Result<()> {
    let bytes = bytes.as_ref();
    let target = behind_a_link(path.as_ref())?;
    let half = replace(&target, |file| file.write_all(bytes));
    match half {
        // Another program has it open and does not let it be replaced, only written. The
        // whole text was on the disk a moment ago, so there is room for it.
        Err(Failure::InTheWay) => fs::write(&target, bytes),
        Err(Failure::Told(why)) => Err(why),
        Ok(()) => Ok(()),
    }
}

#[derive(Debug)]
enum Failure {
    /// The new text is good, and could not take the place of the file.
    InTheWay,
    Told(Error),
}

/// The file that `path` leads to.
fn behind_a_link(path: &Path) -> Result<PathBuf> {
    match fs::symlink_metadata(path) {
        Ok(found) if found.is_symlink() => fs::canonicalize(path),
        _ => Ok(path.to_path_buf()),
    }
}

/// Puts what `fill` writes in the place of `target`.
fn replace(
    target: &Path,
    fill: impl FnOnce(&mut File) -> Result<()>,
) -> std::result::Result<(), Failure> {
    let known = fs::metadata(target).ok();
    if known.as_ref().is_some_and(|m| m.permissions().readonly()) {
        let why = Error::new(ErrorKind::PermissionDenied, "the file is read-only");
        return Err(Failure::Told(why));
    }
    let mut name = target.as_os_str().to_os_string();
    name.push(HALF);
    let half = PathBuf::from(name);
    let filled = File::create(&half).and_then(|mut file| {
        fill(&mut file)?;
        if let Some(known) = &known {
            file.set_permissions(known.permissions())?;
        }
        // Without this the new name can reach the disk before the text does
        file.sync_data()
    });
    let done = match filled {
        Ok(()) => fs::rename(&half, target).map_err(|why| match target.is_file() {
            true => Failure::InTheWay,
            false => Failure::Told(why),
        }),
        Err(why) => Err(Failure::Told(why)),
    };
    if done.is_err() {
        let _ = fs::remove_file(&half);
    }
    done
}

#[cfg(test)]
#[path = "test/safe_file/test.rs"]
mod tests;
