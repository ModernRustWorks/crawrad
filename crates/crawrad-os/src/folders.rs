//! Folders of this user where the IDE keeps what it installs by itself.

use crawrad_note::note;
use std::path::PathBuf;

#[note("folders-tools-dir")]
pub fn tools_dir() -> PathBuf {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    let base = if cfg!(windows) {
        var("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| var("USERPROFILE").map(|p| PathBuf::from(p).join("AppData").join("Local")))
    } else {
        var("HOME").map(|p| PathBuf::from(p).join(".local").join("share"))
    };
    base.unwrap_or_default().join("CrawRAD")
}

#[note("folders-debugger-dir")]
pub fn debugger_dir() -> PathBuf {
    tools_dir().join("lldb")
}
