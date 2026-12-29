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
    let base = if cfg!(windows) {
        var("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        home(&["Library", "Application Support"])
    } else {
        var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| home(&[".local", "share"]))
    };
    base.unwrap_or_else(std::env::temp_dir).join(program)
}
