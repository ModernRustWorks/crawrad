//! A `.crawflow` of a member — a game flow diagram.

use std::path::{Path, PathBuf};

use crawrad_actions::Args;

use super::super::icon::{FORM, RowIcon};
use super::super::row::{Activation, ExplorerRow};
use crawrad_note::note;

/// One game flow of a member.
#[note("explorer-rows-rows-flow-flow")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flow {
    path: PathBuf,
    name: String,
}

impl Flow {
    pub fn new(path: &Path, name: impl Into<String>) -> Self {
        Self {
            path: path.to_path_buf(),
            name: name.into(),
        }
    }
}

impl ExplorerRow for Flow {
    fn template(&self) -> &'static str {
        "Form"
    }

    fn text(&self) -> &str {
        &self.name
    }

    fn icon(&self) -> Option<RowIcon> {
        Some(FORM)
    }

    fn indent(&self) -> usize {
        super::CHILD
    }

    fn activation(&self) -> Activation {
        Activation::Run(
            "editor.open",
            Args::text("path", self.path.to_string_lossy()),
        )
    }

    fn item_target(&self) -> Option<(PathBuf, bool)> {
        Some((self.path.clone(), false))
    }
}
