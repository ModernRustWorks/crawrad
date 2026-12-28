//! The name the Explorer asks for before New File, New Folder and Rename touch the disk.
//!
//! The dialog only draws this: what it says, where the name leads and why it cannot
//! lead there all live here, so they are tested without a window.

use std::path::{Component, Path, PathBuf};

/// What the name is for, with the folder it lands in (or the item being renamed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameAsk {
    NewFile(PathBuf),
    NewFolder(PathBuf),
    Rename(PathBuf),
    /// Not a name: the same dialog asks before deleting, with no field.
    Delete(PathBuf),
}

/// What one round of the dialog's events came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Still open: nothing happened, the text changed, or the name was refused.
    Open,
    Closed,
    /// Done on disk: the path made, and what the status line says.
    Done(PathBuf, String),
}

/// The open prompt: the question, what was typed, and the last refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamePrompt {
    pub ask: NameAsk,
    pub text: String,
    pub message: String,
    /// The field still has to take the keyboard and select its text.
    pub focus: bool,
}

impl NamePrompt {
    pub fn new(ask: NameAsk) -> Self {
        let ask = match ask {
            NameAsk::NewFile(f) => NameAsk::NewFile(tidy(&f)),
            NameAsk::NewFolder(f) => NameAsk::NewFolder(tidy(&f)),
            NameAsk::Rename(p) => NameAsk::Rename(tidy(&p)),
            NameAsk::Delete(p) => NameAsk::Delete(tidy(&p)),
        };
        let text = match &ask {
            NameAsk::NewFile(_) => "new_file.rs".to_string(),
            NameAsk::NewFolder(_) => "new_folder".to_string(),
            NameAsk::Rename(p) | NameAsk::Delete(p) => file_name(p),
        };
        let focus = !matches!(ask, NameAsk::Delete(_));
        Self {
            ask,
            text,
            message: String::new(),
            focus,
        }
    }

    pub fn title(&self) -> &'static str {
        match self.ask {
            NameAsk::NewFile(_) => "New File",
            NameAsk::NewFolder(_) => "New Folder",
            NameAsk::Rename(_) => "Rename",
            NameAsk::Delete(_) => "Delete",
        }
    }

    /// Whether the dialog shows the name field: Delete only asks yes or no.
    pub fn takes_name(&self) -> bool {
        !matches!(self.ask, NameAsk::Delete(_))
    }

    /// The line above the field.
    pub fn what(&self) -> String {
        match &self.ask {
            NameAsk::NewFile(f) => format!("File name, inside {}", f.display()),
            NameAsk::NewFolder(f) => format!("Folder name, inside {}", f.display()),
            NameAsk::Rename(p) => format!("Rename `{}` to", file_name(p)),
            NameAsk::Delete(p) if p.is_dir() => {
                format!("Delete the folder `{}` and everything in it?", file_name(p))
            }
            NameAsk::Delete(p) if crate::form_file::is_form(p) => {
                format!("Delete the form `{}` and its code?", file_name(p))
            }
            NameAsk::Delete(p) => format!("Delete `{}`?", file_name(p)),
        }
    }

    pub fn primary(&self) -> &'static str {
        match self.ask {
            NameAsk::Rename(_) => "Rename",
            NameAsk::Delete(_) => "Delete",
            _ => "Create",
        }
    }

    /// The line under the field: the last refusal, else how the name is read.
    pub fn hint(&self) -> String {
        if !self.message.is_empty() {
            return self.message.clone();
        }
        match self.ask {
            NameAsk::NewFile(_) => {
                "A path like `driving/scenery.rs` creates its folders too".into()
            }
            NameAsk::NewFolder(_) => "A path like `assets/sounds` creates both folders".into(),
            NameAsk::Rename(ref p) if crate::form_file::is_form(p) => {
                "The form's code and its modules get the new name too".into()
            }
            NameAsk::Rename(_) => "The item stays in its folder".into(),
            NameAsk::Delete(_) => format!("It goes to {}", crawrad_os::trash::PLACE),
        }
    }

    /// Where the typed name leads, or why it cannot lead anywhere.
    pub fn destination(&self) -> Result<PathBuf, String> {
        if let NameAsk::Delete(p) = &self.ask {
            return Ok(p.clone());
        }
        let name = self.text.trim();
        if name.is_empty() {
            return Err("Type a name".into());
        }
        let rel = Path::new(name);
        if !rel.components().all(|c| matches!(c, Component::Normal(_))) {
            return Err(
                "The name stays inside this folder: no `..`, no drive, no leading `/`".into(),
            );
        }
        let base = match &self.ask {
            NameAsk::NewFile(f) | NameAsk::NewFolder(f) => f.clone(),
            NameAsk::Rename(p) if rel.components().count() == 1 => {
                p.parent().map(Path::to_path_buf).unwrap_or_default()
            }
            NameAsk::Rename(_) => return Err("Rename takes a name, not a path".into()),
            NameAsk::Delete(_) => unreachable!("answered above"),
        };
        let dest = tidy(&base.join(rel));
        if dest.exists() {
            return Err(format!("`{name}` already exists here"));
        }
        Ok(dest)
    }

    /// Does it on disk, and returns the path made (or renamed to).
    pub fn apply(&self) -> Result<PathBuf, String> {
        let dest = self.destination()?;
        let io = |e: std::io::Error| e.to_string();
        match &self.ask {
            NameAsk::NewFile(_) => {
                if let Some(folder) = dest.parent() {
                    std::fs::create_dir_all(folder).map_err(io)?;
                }
                std::fs::write(&dest, "").map_err(io)?;
            }
            NameAsk::NewFolder(_) => std::fs::create_dir_all(&dest).map_err(io)?,
            NameAsk::Rename(from) if crate::form_file::is_form(from) => {
                return crate::form_file::rename(from, &dest);
            }
            NameAsk::Rename(from) => std::fs::rename(from, &dest).map_err(io)?,
            NameAsk::Delete(p) => {
                for file in crawrad_ir::form_files::form_files(p) {
                    discard(&file).map_err(io)?;
                }
            }
        }
        Ok(dest)
    }

    /// The paths that are no longer there once this is done: what is open on them
    /// has to close. A form takes the code beside it along.
    pub fn left_behind(&self) -> Vec<PathBuf> {
        match &self.ask {
            NameAsk::Rename(p) if crate::form_file::is_form(p) => {
                vec![p.clone(), p.with_extension("rs")]
            }
            NameAsk::Rename(p) => vec![p.clone()],
            NameAsk::Delete(p) => crawrad_ir::form_files::form_files(p),
            NameAsk::NewFile(_) | NameAsk::NewFolder(_) => Vec::new(),
        }
    }

    /// Title, line above the field, line under it, and the primary button.
    pub fn labels(&self) -> [String; 4] {
        let (title, primary) = (self.title().to_string(), self.primary().to_string());
        [title, self.what(), self.hint(), primary]
    }

    /// One round of the dialog's events: what was typed, Escape or Cancel, Enter or the button.
    pub fn answer(&mut self, typed: Option<String>, cancel: bool, submit: bool) -> Answer {
        if let Some(text) = typed {
            (self.text, self.message) = (text, String::new());
        }
        if cancel {
            return Answer::Closed;
        }
        if !submit {
            return Answer::Open;
        }
        match self.apply() {
            Ok(made) => Answer::Done(made.clone(), self.done(&made)),
            Err(why) => {
                self.message = why;
                Answer::Open
            }
        }
    }

    /// The status line once it is done.
    pub fn done(&self, path: &Path) -> String {
        let verb = match self.ask {
            NameAsk::Rename(_) => "Renamed to",
            NameAsk::Delete(_) => "Deleted",
            _ => "Created",
        };
        format!("{verb} {}", path.display())
    }
}

/// The same path with one kind of separator: `a\b/c` becomes `a\b\c` on Windows.
fn tidy(p: &Path) -> PathBuf {
    p.components().collect()
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The tests of this crate run on the developer's machine: they delete for
/// real, and leave the Recycle Bin alone.
fn discard(item: &Path) -> std::io::Result<()> {
    if cfg!(not(test)) {
        crawrad_os::trash::move_to_trash(item)
    } else if item.is_dir() {
        std::fs::remove_dir_all(item)
    } else {
        std::fs::remove_file(item)
    }
}

#[cfg(test)]
#[path = "test/name_prompt/test.rs"]
mod test;
