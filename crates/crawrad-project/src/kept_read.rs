//! What was read from a list of files, kept while none of them changes.
//!
//! The texts of a large project come from every form and every source. Reading them
//! again for each question made `strings.set` take almost two seconds (#537).

use std::path::PathBuf;
use std::time::SystemTime;

/// A file and what says it changed: when it was written, and its size.
type Stamp = (PathBuf, Option<(SystemTime, u64)>);

/// The last thing read from a list of files.
#[derive(Debug, Default)]
pub struct KeptRead<T> {
    last: Option<(Vec<Stamp>, T)>,
}

impl<T: Clone> KeptRead<T> {
    /// One with nothing read yet.
    pub const fn new() -> Self {
        Self { last: None }
    }

    /// What `read` makes of `files`: the one kept when the files are the same as last
    /// time and none was written since.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crawrad_project::kept_read::KeptRead;
    ///
    /// let mut kept = KeptRead::default();
    /// assert_eq!(kept.of(Vec::new(), |_| 1), 1);
    /// assert_eq!(kept.of(Vec::new(), |_| 2), 1);
    /// ```
    pub fn of(&mut self, files: Vec<PathBuf>, read: impl FnOnce(&[PathBuf]) -> T) -> T {
        // Stamped before it is read: a write in between is seen next time
        let now: Vec<Stamp> = files
            .iter()
            .map(|file| {
                let about = std::fs::metadata(file).ok();
                let stamp = about.and_then(|about| Some((about.modified().ok()?, about.len())));
                (file.clone(), stamp)
            })
            .collect();
        match &self.last {
            Some((stamps, value)) if *stamps == now => value.clone(),
            _ => {
                let value = read(&files);
                self.last = Some((now, value.clone()));
                value
            }
        }
    }
}

#[cfg(test)]
#[path = "test/kept_read/test.rs"]
mod tests;
