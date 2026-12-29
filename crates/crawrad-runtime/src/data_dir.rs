//! Where an installed program keeps the data of the person using it: its own
//! folder may be read-only, as `Program Files` is.

use crawrad_note::note;
use std::path::PathBuf;

#[note("data-dir-data-dir")]
pub fn data_dir(program: &str) -> PathBuf {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    let home = |rest: &[&str]| {
        var("HOME").map(|h| {
            rest.iter()
                .fold(PathBuf::from(h), |path, part| path.join(part))
        })
    };
    // A page has no files, and asking for its temporary folder stops the program.
    if cfg!(target_family = "wasm") {
        return PathBuf::from(program);
    }
    let base = if cfg!(windows) {
        var("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "android") {
        own_folder_on_android()
    } else if cfg!(any(target_os = "macos", target_os = "ios")) {
        home(&["Library", "Application Support"])
    } else {
        var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| home(&[".local", "share"]))
    };
    base.unwrap_or_else(std::env::temp_dir).join(program)
}

/// The folder Android gives to this program and to no other. It is known by the user of
/// the phone and by the name of the package, which is how the process is called.
fn own_folder_on_android() -> Option<PathBuf> {
    let called = std::fs::read_to_string("/proc/self/cmdline").ok()?;
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    android_folder(&called, &status)
}

fn android_folder(called: &str, status: &str) -> Option<PathBuf> {
    // `rust.time_sheet:service`, and then its arguments, each one ended by a zero
    let package = called.split(['\0', ':']).next().filter(|p| !p.is_empty())?;
    let uid = status.lines().find_map(|line| line.strip_prefix("Uid:"))?;
    let uid: u32 = uid.split_whitespace().next()?.parse().ok()?;
    let user = uid / 100_000;
    Some(PathBuf::from(format!("/data/user/{user}/{package}/files")))
}

#[cfg(test)]
#[path = "test/data_dir/test.rs"]
mod tests;
