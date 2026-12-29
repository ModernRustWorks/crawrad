//! Where a file lives: its package, and the project around it, asked of the
//! disk once.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crawrad_note::note;

use crate::workspace::{MANIFEST, document_member};

/// How many files are remembered: the form and the code in front, and a few of
/// the tabs behind them.
const KEPT: usize = 8;

/// The package of a file and the project it belongs to, remembered.
///
/// Many parts of the IDE ask this at every key and every click. Answering reads
/// the manifest of the project and looks at each package in it, too much to do
/// again while neither manifest changed.
#[note("project-place-places")]
#[derive(Debug, Default)]
pub struct Places {
    seen: RefCell<Vec<Seen>>,
}

#[derive(Debug)]
struct Seen {
    file: PathBuf,
    member: PathBuf,
    root: PathBuf,
    written: [Option<SystemTime>; 2],
}

impl Places {
    /// The package of `file`, and the folder of the project around it.
    ///
    /// Both are `None` for a file in no package.
    #[note("project-place-places-of")]
    pub fn of(&self, file: &Path) -> (Option<PathBuf>, Option<PathBuf>) {
        let mut seen = self.seen.borrow_mut();
        if let Some(i) = seen.iter().position(|s| s.file == file) {
            let known = seen.remove(i);
            if known.written == written(&known.member) {
                let answer = (Some(known.member.clone()), Some(known.root.clone()));
                seen.push(known);
                return answer;
            }
        }
        let Some(member) = document_member(file) else {
            return (None, None);
        };
        let written = written(&member);
        let root = crate::explorer::group_of_member(&member);
        if seen.len() == KEPT {
            seen.remove(0);
        }
        seen.push(Seen {
            file: file.to_path_buf(),
            member: member.clone(),
            root: root.clone(),
            written,
        });
        (Some(member), Some(root))
    }
}

/// When the manifest of the package was written, and the one of the folder
/// around it: the two that say where the package belongs.
fn written(member: &Path) -> [Option<SystemTime>; 2] {
    let of = |folder: &Path| folder.join(MANIFEST).metadata().ok()?.modified().ok();
    [of(member), member.parent().and_then(of)]
}

#[cfg(test)]
#[path = "test/project_place/test.rs"]
mod tests;
