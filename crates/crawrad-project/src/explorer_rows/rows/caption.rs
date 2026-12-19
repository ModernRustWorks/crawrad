//! The label of a group inside the panel — `Group`, `Forms`, `src/`.
//!
//! It is the one row with no icon on purpose. In the reference a section label
//! carries no drawing either: what an icon would say here (*this is a group*)
//! is already said by the label being a label.

use super::super::row::ExplorerRow;
use crawrad_note::note;
use std::path::PathBuf;

#[note("explorer-rows-rows-caption-caption")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caption {
    text: String,
    indent: usize,
    /// The folder a folder line stands for: a right-click acts on it.
    folder: Option<PathBuf>,
}

impl Caption {
    pub fn new(text: impl Into<String>, indent: usize) -> Self {
        Self {
            text: text.into(),
            indent,
            folder: None,
        }
    }

    /// The line stands for this folder, relative to the member.
    pub fn at(self, folder: PathBuf) -> Self {
        Self {
            folder: Some(folder),
            ..self
        }
    }
}

impl ExplorerRow for Caption {
    fn template(&self) -> &'static str {
        "Caption"
    }

    fn text(&self) -> &str {
        &self.text
    }

    fn indent(&self) -> usize {
        self.indent
    }

    fn item_target(&self) -> Option<(PathBuf, bool)> {
        self.folder.clone().map(|f| (f, true))
    }
}
