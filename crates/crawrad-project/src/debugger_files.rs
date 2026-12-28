//! The debugger CrawRAD publishes, and how it reaches a machine.
//!
//! `debugger.json` is the one list of its files: `tools/bundle/bundle.py` reads it to
//! put them in the package, and Check Environment to install them when they are not
//! there. Each file is published on its own, compressed with gzip, and is only
//! accepted with the SHA-256 written in the list.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::environment::Host;
use crate::environment_install::{InstallError, InstallEvent, cancelled, failed};

/// The only place files are taken from.
const TRUSTED: &str = "https://github.com/ModernRustWorks/crawrad/releases/download/";

/// A file the project publishes: where it is, and how to know it arrived whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishedFile {
    /// The compressed file.
    pub url: String,
    /// The name it has once installed.
    pub file: String,
    /// SHA-256 of the compressed file, in lowercase hexadecimal.
    pub sha256: String,
    /// Length of the compressed file, in bytes.
    pub size: u64,
}

#[derive(Deserialize)]
struct List {
    release: String,
    hosts: BTreeMap<String, Vec<Entry>>,
}

#[derive(Deserialize)]
struct Entry {
    file: String,
    sha256: String,
    size: u64,
}

fn host_name(host: Host) -> &'static str {
    match host {
        Host::WindowsX64 => "windows-x64",
        Host::WindowsArm64 => "windows-arm64",
        Host::LinuxX64 => "linux-x64",
        Host::LinuxArm64 => "linux-arm64",
        Host::MacX64 => "macos-x64",
        Host::MacArm64 => "macos-arm64",
    }
}

/// The debugger's files for `host`; empty when none is published for it.
///
/// # Examples
///
/// ```rust
/// use crawrad_project::debugger_files::published_for;
/// use crawrad_project::environment::Host;
///
/// let files = published_for(Host::WindowsX64);
/// assert!(files.iter().any(|f| f.file == "lldb-dap.exe"));
/// ```
pub fn published_for(host: Host) -> Vec<PublishedFile> {
    let Ok(mut list) = serde_json::from_str::<List>(include_str!("../debugger.json")) else {
        return Vec::new();
    };
    let name = host_name(host);
    let release = list.release;
    let entries = list.hosts.remove(name).unwrap_or_default();
    let published = |e: Entry| PublishedFile {
        url: format!("{release}{name}-{}.gz", e.file),
        file: e.file,
        sha256: e.sha256,
        size: e.size,
    };
    entries.into_iter().map(published).collect()
}

/// Gives the contents of a URL.
pub type Fetch<'a> = dyn FnMut(&str) -> Result<Box<dyn Read>, String> + 'a;

/// Downloads `files`, checks each one and puts them in `folder`.
///
/// The folder is only replaced when every file arrived whole: a download that stops in
/// the middle leaves what was there before.
///
/// # Errors
///
/// [`InstallError::UntrustedUrl`] for a file from another place, [`InstallError::Cancelled`]
/// when `cancel` is set, and [`InstallError::StepFailed`] for everything else.
pub fn install(
    step: usize,
    files: &[PublishedFile],
    folder: &Path,
    fetch: &mut Fetch<'_>,
    cancel: &AtomicBool,
    on_event: &mut dyn FnMut(InstallEvent),
) -> Result<(), InstallError> {
    if let Some(other) = files.iter().find(|f| !f.url.starts_with(TRUSTED)) {
        return Err(InstallError::UntrustedUrl(other.url.clone()));
    }
    let title = "Downloading the debugger".to_string();
    on_event(InstallEvent::Started { step, title });

    let mut fresh = folder.as_os_str().to_owned();
    fresh.push(".new");
    let fresh = PathBuf::from(fresh);
    let _ = std::fs::remove_dir_all(&fresh);
    let result = download(step, files, &fresh, fetch, cancel, on_event).and_then(|complete| {
        if complete {
            replace(&fresh, folder).map(|()| true)
        } else {
            Ok(false)
        }
    });
    if !matches!(result, Ok(true)) {
        let _ = std::fs::remove_dir_all(&fresh);
    }
    match result {
        Ok(true) => {
            let message = String::new();
            on_event(InstallEvent::Finished {
                step,
                ok: true,
                message,
            });
            Ok(())
        }
        Ok(false) => Err(cancelled(step, on_event)),
        Err(message) => Err(failed(step, message, on_event)),
    }
}

/// `Ok(false)` when it was cancelled.
fn download(
    step: usize,
    files: &[PublishedFile],
    fresh: &Path,
    fetch: &mut Fetch<'_>,
    cancel: &AtomicBool,
    on_event: &mut dyn FnMut(InstallEvent),
) -> Result<bool, String> {
    std::fs::create_dir_all(fresh)
        .map_err(|e| format!("failed to create the folder {}: {e}", fresh.display()))?;
    let total = Some(files.iter().map(|f| f.size).sum());
    let mut done = 0;
    for file in files {
        let failed = |e: String| format!("{} was not installed: {e}", file.file);
        if Path::new(&file.file).components().count() != 1 {
            return Err(failed("its name is a path".to_string()));
        }
        let mut packed = Vec::new();
        // One byte over the size in the list is already another file.
        let mut source = fetch(&file.url).map_err(failed)?.take(file.size + 1);
        let mut block = vec![0; 256 * 1024];
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Ok(false);
            }
            let n = source.read(&mut block).map_err(|e| failed(e.to_string()))?;
            if n == 0 {
                break;
            }
            packed.extend_from_slice(&block[..n]);
            done += n as u64;
            on_event(InstallEvent::Progress { step, done, total });
        }
        let sum: String = Sha256::digest(&packed)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if sum != file.sha256 {
            return Err(failed("what arrived is not the published file".to_string()));
        }
        write_unpacked(&packed, &fresh.join(&file.file)).map_err(|e| failed(e.to_string()))?;
    }
    Ok(true)
}

fn write_unpacked(packed: &[u8], path: &Path) -> std::io::Result<()> {
    let mut out = std::fs::File::create(path)?;
    std::io::copy(&mut flate2::read::GzDecoder::new(packed), &mut out)?;
    out.flush()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

fn replace(fresh: &Path, folder: &Path) -> Result<(), String> {
    let told = |e: std::io::Error| format!("failed to write to {}: {e}", folder.display());
    if folder.exists() {
        std::fs::remove_dir_all(folder).map_err(told)?;
    }
    std::fs::rename(fresh, folder).map_err(told)
}

#[cfg(test)]
#[path = "test/debugger_files/test.rs"]
mod test;
