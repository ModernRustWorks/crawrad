//! Unsaved work in and out of the recovery copies: the files of the editor and the
//! forms, so that a crash of the IDE costs neither. Where the copies are kept is
//! [`crawrad_project::recover`].

use std::path::{Path, PathBuf};

use crawrad_ir::Document;
use crawrad_project::form_file;

use crate::HostModel;

/// What came back from the recovery copies.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Recovered {
    /// The files that are now unsaved edits, for the editor to open.
    pub files: Vec<PathBuf>,
    /// How many forms are open again, unsaved.
    pub forms: usize,
    /// The copies that are not a form that can be read, and why.
    pub refused: Vec<(PathBuf, String)>,
}

impl Recovered {
    /// What the status bar says.
    pub fn said(&self) -> String {
        let mut said = copies_were(self.files.len() + self.forms, "recovered");
        for (file, why) in &self.refused {
            said.push_str(&format!("; {} was not: {why}", file.display()));
        }
        said
    }

    /// The copies to keep, since what is in them did not come back.
    pub fn left(&self) -> impl Iterator<Item = &Path> {
        self.refused.iter().map(|(file, _)| file.as_path())
    }
}

/// "1 recovery copy discarded", "2 recovery copies recovered".
pub fn copies_were(count: usize, done: &str) -> String {
    let copies = if count == 1 { "copy" } else { "copies" };
    format!("{count} recovery {copies} {done}")
}

impl HostModel {
    /// Whether anything is not on disk: an edited file or a changed form.
    pub fn has_unsaved_work(&self) -> bool {
        self.is_dirty() || self.any_form_dirty()
    }

    /// All that is not on disk, as saving would write it: the edited files and the
    /// changed forms.
    pub fn unsaved_texts(&self) -> Vec<(PathBuf, String)> {
        let files = self.editor_edits();
        let mut all: Vec<_> = files.map(|(f, t)| (f.into(), t.to_string())).collect();
        for (i, form) in self.forms.iter().enumerate() {
            let path = match self.active_file() {
                Some(active) if self.front == Some(i) => Some(active),
                _ => form.path.as_deref(),
            };
            if let Some(path) = path.filter(|_| self.is_form_dirty(i))
                && let Ok(text) = form.doc.own_ir().to_json()
            {
                all.push((path.to_path_buf(), text));
            }
        }
        all
    }

    /// Brings recovery copies back as unsaved work; the files on disk stay as they are.
    pub fn recover(&mut self, copies: Vec<(PathBuf, String)>) -> Recovered {
        let mut back = Recovered::default();
        for (path, text) in copies {
            if !form_file::is_form(&path) {
                self.set_buffer(path.clone(), text);
                back.files.push(path);
                continue;
            }
            match Document::from_json(&text) {
                Ok(ir) => {
                    self.open_design(&path, ir, false);
                    back.forms += 1;
                }
                Err(why) => back.refused.push((path, why.to_string())),
            }
        }
        back
    }

    /// Brings the form of the file `path` to the front, in a tab of its own. `saved`
    /// says whether `ir` is what the file has.
    pub fn open_design(&mut self, path: &Path, ir: Document, saved: bool) {
        let doc = form_file::design_doc(path, ir);
        let born = doc.ir().node(&doc.ir().root).and_then(|n| n.rect());
        // One that is not saved has no revision that was ever on disk
        let on_disk = if saved { doc.revision() } else { u64::MAX };
        self.open_form(doc, Some(path.to_path_buf()));
        self.set_saved_revision(on_disk);
        self.set_previous_rect(born);
    }
}

#[cfg(test)]
#[path = "test/recovery/test.rs"]
mod test;
