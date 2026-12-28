//! **Which file, or which folder?** The one place the IDE asks it.
//!
//! A person gets the window of the system. An agent never does: nothing shows that window
//! to it, and the IDE would stop behind it. It says the path with what it asks for, and a
//! question that came without one is refused, saying how to answer it.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use crawrad_runtime::file_dialog::{
    FileDialogRequest, PICTURE_FILTER, pick_folder, pick_open, pick_save, picture_from_file,
};

/// Who did what the question comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Asker {
    Person,
    /// With the path it gave, until a question takes it.
    Agent(Option<PathBuf>),
}

thread_local! {
    static ASKER: RefCell<Asker> = const { RefCell::new(Asker::Person) };
    static REFUSED: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// From here on an agent drives the window; `path` answers its next question.
pub fn by_agent(path: Option<PathBuf>) {
    REFUSED.with(|why| why.take());
    ASKER.with(|asker| asker.replace(Asker::Agent(path)));
}

/// The mouse or the keyboard was used: a person is there to answer.
pub fn by_person() {
    ASKER.with(|asker| asker.replace(Asker::Person));
}

/// Why the last question of an agent had no answer, once.
pub fn refusal() -> Option<String> {
    REFUSED.with(|why| why.take())
}

/// A folder that exists.
pub fn folder(title: &str) -> Option<PathBuf> {
    let there = |path: &Path| path.is_dir();
    asked(title, "a folder that exists", there, || {
        pick_folder(&request(title, ""))
    })
}

/// A file that exists. `filter` is in the classic form: `"Icon|*.ico;*.png"`.
pub fn file(title: &str, filter: &str) -> Option<PathBuf> {
    file_from(None, title, filter)
}

/// The same, with the window opening in the folder `start`.
pub fn file_from(start: Option<&Path>, title: &str, filter: &str) -> Option<PathBuf> {
    let there = |path: &Path| path.is_file();
    let initial_dir = start.map(|dir| dir.display().to_string());
    let request = FileDialogRequest {
        initial_dir: initial_dir.unwrap_or_default(),
        ..request(title, filter)
    };
    asked(title, "a file that exists", there, || {
        pick_open(&request)?.into_iter().next()
    })
}

/// The picture in `file`, asked for when there is none; why it is not one, if it is not.
pub fn picture(file: Option<PathBuf>) -> Option<Result<crawrad_ir::Picture, String>> {
    let path = file.or_else(|| self::file("Pick a picture", PICTURE_FILTER))?;
    Some(picture_from_file(&path))
}

/// Where to write a file, `name` unless the person says another.
pub fn new_file(title: &str, filter: &str, name: &str) -> Option<PathBuf> {
    let there = |path: &Path| path.parent().is_some_and(Path::is_dir);
    let ending = name.rsplit_once('.').map_or("", |(_, ending)| ending);
    asked(title, "a file in a folder that exists", there, || {
        pick_save(&FileDialogRequest {
            file_name: name.into(),
            default_ext: ending.into(),
            ..request(title, filter)
        })
    })
}

fn request(title: &str, filter: &str) -> FileDialogRequest {
    FileDialogRequest {
        title: title.into(),
        filter: filter.into(),
        ..Default::default()
    }
}

fn asked(
    title: &str,
    wanted: &str,
    fits: impl Fn(&Path) -> bool,
    window: impl FnOnce() -> Option<PathBuf>,
) -> Option<PathBuf> {
    let given = ASKER.with(|asker| match &mut *asker.borrow_mut() {
        Asker::Person => None,
        Asker::Agent(path) => Some(path.take()),
    });
    let refuse = |why: String| REFUSED.with(|kept| kept.replace(Some(why)));
    match given {
        None => window(),
        Some(Some(path)) if fits(&path) => Some(path),
        Some(Some(path)) => {
            refuse(format!("'{}' is not {wanted}", path.display()));
            None
        }
        Some(None) => {
            refuse(format!(
                "'{title}' asks in a window of the system, which an agent does not see: \
                 give `path`, {wanted}"
            ));
            None
        }
    }
}

#[cfg(test)]
#[path = "test/ask_path/test.rs"]
mod test;
