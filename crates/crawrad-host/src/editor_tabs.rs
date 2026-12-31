//! **THE EDITOR TAB STRIP** — one tab per open file, without a window.
//!
//! # What the owner asked for
//!
//! > *"we need tabs for each .RS opened in the editor"*
//!
//! He pointed at a modern editor, where the strip above the editor carries one tab per
//! open document and disambiguates two files with the same name by showing a
//! slice of their folder (`inspector.rs  …\ide_app`).
//!
//! # The DESIGN tab is not in this list, and that is the whole shape
//!
//! The first tab of this IDE is the canvas, and it is permanent: it cannot be
//! closed, it is not a file, and it has no path to disambiguate. Putting it in
//! the same `Vec` as the files would mean every index here is off by one and
//! every `close` would need a guard against zero.
//!
//! So the canvas is `EditorTabs::active` being `None`, and a file is
//! `Some(i)`. The type makes the invalid state — *"the Design tab was
//! closed"* — unrepresentable instead of guarded against.
//!
//! # Why it lives here and not in a shell
//!
//! Both shells need it and neither owns it, and the rule *what appears in one
//! must appear in the other* has already cost this house the seven divergences
//! seen earlier. This file draws nothing and knows no framework, so it is
//! tested with no window at all — which is how the label arithmetic below can
//! be measured instead of eyeballed.

use crawrad_note::note;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[note("editor-tabs-label")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label {
    /// The file name, always — `inspector.rs`.
    pub name: String,
    /// The slice of folder that tells two same-named files apart.
    ///
    /// `None` when the name is already unique among the open tabs, which is
    /// the common case and the one that has to stay quiet: a hint on every tab
    /// would double the width of the strip to solve a problem that is not
    /// there.
    pub hint: Option<String>,
}

impl Label {
    #[note("editor-tabs-label-one-line")]
    pub fn one_line(&self) -> String {
        match &self.hint {
            Some(h) => format!("{}  {h}", self.name),
            None => self.name.clone(),
        }
    }
}

#[note("editor-tabs-editortabs")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EditorTabs {
    files: Vec<PathBuf>,
    /// `None` is the Design tab — see the module header.
    active: Option<usize>,
    /// The last code tab that was in front, so closing the last form returns to it.
    last_active: Option<usize>,
    /// Each file's caret (0-based line, byte) when it last left the front.
    carets: std::collections::BTreeMap<PathBuf, (usize, usize)>,
    /// Active module unit file when viewing a form's code, without adding to `files`.
    module_unit: Option<PathBuf>,
    /// The file of the other editor, when there are two side by side. The one
    /// in front is always `active_file`: the strip acts on the editor that has
    /// the focus.
    beside: Option<PathBuf>,
    /// The editor in front is the one on the right.
    right: bool,
}

impl EditorTabs {
    /// The file of the editor beside the one in front, when there are two.
    pub fn beside(&self) -> Option<&Path> {
        self.beside.as_deref()
    }

    /// Whether the editor in front is the one on the right.
    pub fn right_in_front(&self) -> bool {
        self.right
    }

    /// Two editors when there was one, both on the file in front and with the
    /// right one in front; one when there were two, and it is the one in front.
    pub fn split(&mut self) {
        if self.beside.take().is_none() {
            self.beside = self.active_file().map(Path::to_path_buf);
            self.right = self.beside.is_some();
        }
    }

    /// Two editors, as a project was left: `file` beside the one in front.
    pub fn set_beside(&mut self, file: PathBuf, right_in_front: bool) {
        self.beside = Some(file);
        self.right = right_in_front;
    }

    /// The other editor comes to the front; `false` when there is only one.
    pub fn cross(&mut self) -> bool {
        let Some(front) = self.active_file().map(Path::to_path_buf) else {
            return false;
        };
        let Some(other) = self.beside.replace(front) else {
            self.beside = None;
            return false;
        };
        self.right = !self.right;
        self.open(other);
        true
    }

    #[note("editor-tabs-editortabs-files")]
    pub fn files(&self) -> &[PathBuf] {
        &self.files
    }

    #[note("editor-tabs-editortabs-len")]
    pub fn len(&self) -> usize {
        self.files.len()
    }

    #[note("editor-tabs-editortabs-is-empty")]
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    #[note("editor-tabs-editortabs-active-index")]
    pub fn active_index(&self) -> Option<usize> {
        self.active
    }

    #[note("editor-tabs-editortabs-active-file")]
    pub fn active_file(&self) -> Option<&Path> {
        match self.active {
            Some(i) => self.files.get(i).map(PathBuf::as_path),
            None => self.module_unit.as_deref(),
        }
    }

    pub fn module_unit(&self) -> Option<&Path> {
        self.module_unit.as_deref()
    }

    #[note("editor-tabs-editortabs-position")]
    pub fn position(&self, path: &Path) -> Option<usize> {
        self.files.iter().position(|p| p == path)
    }

    #[note("editor-tabs-editortabs-open")]
    pub fn open(&mut self, path: impl Into<PathBuf>) -> usize {
        let path = path.into();
        if crawrad_project::source::is_module_path(&path) {
            let unit = if path.extension().is_some_and(|e| e == "rs") {
                path
            } else {
                crawrad_project::source::unit_path(&path)
            };
            if let Some(pos) = self.position(&unit) {
                self.files.remove(pos);
            }
            self.active = None;
            self.module_unit = Some(unit);
            return 0;
        }
        self.module_unit = None;
        let i = match self.position(&path) {
            Some(i) => i,
            None => {
                self.files.push(path);
                self.files.len() - 1
            }
        };
        self.active = Some(i);
        self.last_active = Some(i);
        i
    }

    #[note("editor-tabs-editortabs-activate")]
    pub fn activate(&mut self, i: usize) {
        if i < self.files.len() {
            self.active = Some(i);
            self.last_active = Some(i);
            self.module_unit = None;
        }
    }

    /// Brings the last active code tab back to the front, if any code file is open.
    #[note("editor-tabs-editortabs-activate-last")]
    pub fn activate_last(&mut self) -> bool {
        if self.active.is_some() {
            self.module_unit = None;
            return true;
        }
        let idx = self
            .last_active
            .filter(|&i| i < self.files.len())
            .or_else(|| self.files.len().checked_sub(1));
        if let Some(i) = idx {
            self.active = Some(i);
            self.last_active = Some(i);
            self.module_unit = None;
            true
        } else {
            false
        }
    }

    /// Which tab comes to the front after the form in front changed: the
    /// Design tab while a form is open, else the last code tab. `true` when
    /// it is a code tab.
    #[note("editor-tabs-editortabs-front-after-form")]
    pub fn front_after_form(&mut self, form_open: bool) -> bool {
        if !form_open && self.activate_last() {
            return true;
        }
        self.show_design();
        false
    }

    #[note("editor-tabs-editortabs-remember-caret")]
    pub fn remember_caret(&mut self, file: &Path, line: usize, byte: usize) {
        if self.position(file).is_some() || self.module_unit.as_deref() == Some(file) {
            self.carets.insert(file.to_path_buf(), (line, byte));
        }
    }

    #[note("editor-tabs-editortabs-caret-of")]
    pub fn caret_of(&self, file: &Path) -> Option<(usize, usize)> {
        self.carets.get(file).copied()
    }

    #[note("editor-tabs-editortabs-show-design")]
    pub fn show_design(&mut self) {
        self.active = None;
        self.module_unit = None;
    }

    #[note("editor-tabs-editortabs-close")]
    pub fn close(&mut self, i: usize) {
        if i >= self.files.len() {
            return;
        }
        let gone = self.files.remove(i);
        self.carets.remove(&gone);
        self.beside.take_if(|b| *b == gone);
        self.active = match self.active {
            None => None,
            Some(a) if a < i => Some(a),
            Some(a) if a > i => Some(a - 1),
            // The one in front went away.
            Some(_) if i < self.files.len() => Some(i),
            Some(_) if i > 0 => Some(i - 1),
            Some(_) => None,
        };
        self.last_active = match self.last_active {
            None => None,
            Some(a) if a < i => Some(a),
            Some(a) if a > i => Some(a - 1),
            Some(_) if i < self.files.len() => Some(i),
            Some(_) if i > 0 => Some(i - 1),
            Some(_) => None,
        };
    }

    #[note("editor-tabs-editortabs-retain")]
    pub fn retain(&mut self, keep: impl Fn(&std::path::Path) -> bool) {
        for i in (0..self.files.len()).rev() {
            if !keep(&self.files[i]) {
                self.close(i);
            }
        }
    }

    #[note("editor-tabs-editortabs-close-all")]
    pub fn close_all(&mut self) {
        self.files.clear();
        self.beside = None;
        self.active = None;
        self.last_active = None;
        self.module_unit = None;
    }

    #[note("editor-tabs-editortabs-labels")]
    pub fn labels(&self) -> Vec<Label> {
        labels_for(&self.files)
    }
}

#[note("editor-tabs-labels-for")]
pub fn labels_for(paths: &[PathBuf]) -> Vec<Label> {
    let names: Vec<String> = paths.iter().map(|p| file_name_of(p)).collect();
    let mut same: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, name) in names.iter().enumerate() {
        same.entry(name).or_default().push(i);
    }
    let mut hints: Vec<Option<String>> = vec![None; paths.len()];
    for mut group in same.into_values().filter(|g| g.len() > 1) {
        let depth = |i: &usize| parts_of(&paths[*i]).len();
        let deepest = group.iter().map(depth).max().unwrap_or(1);
        // Each folder more tells some apart. Those still equal at the end are the same
        // path: saying nothing beats saying a hint that hints at nothing.
        let mut k = 1;
        while k <= deepest && !group.is_empty() {
            let tails: Vec<String> = group.iter().map(|i| tail(&paths[*i], k)).collect();
            let mut times: HashMap<&str, usize> = HashMap::new();
            for t in &tails {
                *times.entry(t).or_default() += 1;
            }
            let alone = |t: &String| times[t.as_str()] == 1;
            for (i, t) in group.iter().zip(&tails).filter(|(_, t)| alone(t)) {
                hints[*i] = Some(format!("…/{t}"));
            }
            group.retain(|i| hints[*i].is_none());
            k += 1;
        }
    }
    let label = |(name, hint)| Label { name, hint };
    names.iter().cloned().zip(hints).map(label).collect()
}

#[note("editor-tabs-parts-of")]
fn parts_of(p: &Path) -> Vec<String> {
    p.to_string_lossy()
        .split(['/', '\\'])
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

#[note("editor-tabs-file-name-of")]
fn file_name_of(p: &Path) -> String {
    parts_of(p)
        .pop()
        .unwrap_or_else(|| p.to_string_lossy().into_owned())
}

#[note("editor-tabs-tail")]
fn tail(p: &Path, k: usize) -> String {
    let mut parts = parts_of(p);
    parts.pop(); // the file itself
    let start = parts.len().saturating_sub(k);
    parts[start..].join("/")
}

#[cfg(test)]
#[path = "test/editor_tabs/test.rs"]
mod test;
