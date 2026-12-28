//! The gate over the editor tab strip.

use super::*;
use std::path::Path;

fn tabs(paths: &[&str]) -> EditorTabs {
    let mut t = EditorTabs::default();
    for p in paths {
        t.open(PathBuf::from(p));
    }
    t
}

fn one_line(t: &EditorTabs) -> Vec<String> {
    t.labels().iter().map(|l| l.one_line()).collect()
}

/// **A fresh strip is the Design tab alone, and it is in front.**
#[test]
fn a_fresh_strip_shows_the_canvas() {
    let t = EditorTabs::default();
    assert!(t.is_empty());
    assert_eq!(t.active_index(), None, "None IS the Design tab");
    assert_eq!(t.active_file(), None);
}

/// **Opening a file puts it in front; reopening it focuses instead of doubling.**
///
/// The mutation this refuses is the `push` with no lookup. It would draw two
/// tabs over one file — two buffers to keep in step, and the second is always
/// the stale one.
#[test]
fn reopening_a_file_focuses_it_instead_of_duplicating() {
    let mut t = tabs(&["a/one.rs", "a/two.rs"]);
    assert_eq!(t.len(), 2);
    assert_eq!(t.active_file(), Some(Path::new("a/two.rs")));

    let i = t.open(PathBuf::from("a/one.rs"));
    assert_eq!(i, 0, "it is the tab that was already there");
    assert_eq!(t.len(), 2, "no second tab over the same file");
    assert_eq!(t.active_file(), Some(Path::new("a/one.rs")));
}

/// **Closing the front tab hands the front to the RIGHT.**
#[test]
fn closing_the_front_tab_walks_forward() {
    let mut t = tabs(&["a/one.rs", "a/two.rs", "a/three.rs"]);
    t.activate(0);
    t.close(0);
    assert_eq!(
        t.active_file(),
        Some(Path::new("a/two.rs")),
        "the neighbour to the right takes the front, so closing several in a \
         row walks forward instead of bouncing to the start"
    );
}

/// **The LAST tab hands the front to the left, and the last of all to the canvas.**
#[test]
fn closing_the_last_tab_falls_back_left_and_then_to_the_canvas() {
    let mut t = tabs(&["a/one.rs", "a/two.rs"]);
    t.activate(1);
    t.close(1);
    assert_eq!(t.active_file(), Some(Path::new("a/one.rs")));

    t.close(0);
    assert_eq!(t.active_index(), None, "nothing left but the canvas");
    assert!(t.is_empty());
}

/// **Closing a tab BEFORE the active one keeps the same file in front.**
///
/// This is the off-by-one the type could not prevent: the indices after the
/// removed one shift down, so an untouched `active` would suddenly point at
/// the neighbour. The test asserts the FILE, not the index, because the index
/// is exactly what is allowed to change.
#[test]
fn closing_a_tab_before_the_active_one_does_not_move_the_front() {
    let mut t = tabs(&["a/one.rs", "a/two.rs", "a/three.rs"]);
    t.activate(2);
    t.close(0);
    assert_eq!(
        t.active_file(),
        Some(Path::new("a/three.rs")),
        "closing a tab to the LEFT must not change which file is being read"
    );
    assert_eq!(t.active_index(), Some(1), "but its index did move");
}

/// **Closing a tab AFTER the active one changes nothing at all.**
#[test]
fn closing_a_tab_after_the_active_one_changes_nothing() {
    let mut t = tabs(&["a/one.rs", "a/two.rs", "a/three.rs"]);
    t.activate(0);
    t.close(2);
    assert_eq!(t.active_index(), Some(0));
    assert_eq!(t.active_file(), Some(Path::new("a/one.rs")));
}

/// **Closing while the canvas is in front leaves the canvas in front.**
#[test]
fn closing_from_the_canvas_keeps_the_canvas() {
    let mut t = tabs(&["a/one.rs", "a/two.rs"]);
    t.show_design();
    t.close(0);
    assert_eq!(t.active_index(), None);
    assert_eq!(t.len(), 1);
}

/// **An index past the end does nothing — it does not panic and does not move.**
#[test]
fn an_index_past_the_end_is_ignored() {
    let mut t = tabs(&["a/one.rs"]);
    t.activate(7);
    assert_eq!(
        t.active_index(),
        Some(0),
        "a bad index must not move the front"
    );
    t.close(7);
    assert_eq!(t.len(), 1, "and must not remove anything");
}

/// **A name nobody shares carries no hint.**
///
/// The quiet case is the common one, and the mutation this refuses is hinting
/// on every tab: it would double the width of a strip that exists to be
/// glanced at.
#[test]
fn a_unique_name_says_only_its_name() {
    let t = tabs(&[
        "crates/crawrad-ide/src/ide_app.rs",
        "crates/crawrad-ir/src/lib.rs",
    ]);
    let labels = t.labels();
    assert!(labels.iter().all(|l| l.hint.is_none()));
    assert_eq!(one_line(&t), vec!["ide_app.rs", "lib.rs"]);
}

/// **Two files with the same name get the folder that tells them apart.**
///
/// This is the owner's screenshot: `inspector.rs  …\ide_app` next to the
/// other `inspector.rs`.
#[test]
fn a_repeated_name_gets_one_folder() {
    let t = tabs(&[
        "crates/crawrad-ide/src/inspector.rs",
        "crates/crawrad-ide/src/ide_app/inspector.rs",
    ]);
    assert_eq!(
        one_line(&t),
        vec!["inspector.rs  …/src", "inspector.rs  …/ide_app"]
    );
}

/// **One folder is not always enough, and then it takes two.**
///
/// Both files sit in a folder called `src`, so `…/src` would name them both.
/// The rule is the SHORTEST run that separates them, not a fixed one.
#[test]
fn it_climbs_until_the_names_really_differ() {
    let t = tabs(&[
        "crates/crawrad-ir/src/lib.rs",
        "crates/crawrad-doc/src/lib.rs",
    ]);
    assert_eq!(
        one_line(&t),
        vec!["lib.rs  …/crawrad-ir/src", "lib.rs  …/crawrad-doc/src"],
        "one folder said `src` for both; two is the shortest that separates"
    );
}

/// **A third file joins the group and only the group pays.**
///
/// The tab with a unique name stays short while the two that collide grow —
/// disambiguation is per group, not per strip.
#[test]
fn only_the_colliding_group_gets_a_hint() {
    let t = tabs(&["a/x/lib.rs", "a/y/lib.rs", "a/z/main.rs"]);
    assert_eq!(one_line(&t), vec!["lib.rs  …/x", "lib.rs  …/y", "main.rs"]);
}

/// **Windows paths are shown with forward slashes.**
///
/// The hint is read, never parsed back into a path. A backslash in the middle
/// of a label reads like an escape.
#[test]
fn the_hint_uses_forward_slashes_on_every_platform() {
    let t = tabs(&[r"c:\proj\alpha\lib.rs", r"c:\proj\beta\lib.rs"]);
    for line in one_line(&t) {
        assert!(
            !line.contains('\\'),
            "a backslash reached the label: {line}"
        );
    }
}

/// **A path with no folder above it still gets a name.**
#[test]
fn a_bare_file_name_survives() {
    let t = tabs(&["main.rs"]);
    assert_eq!(one_line(&t), vec!["main.rs"]);
}

/// **Two identical paths cannot be separated, and the labels say nothing false.**
///
/// `open` never builds this, but `labels_for` is public and pure. The loop
/// that climbs folders has to stop, and the honest stop is no hint at all —
/// a hint that hints at nothing is worse than none.
#[test]
fn identical_paths_get_no_invented_hint() {
    let same = PathBuf::from("a/b/lib.rs");
    let labels = labels_for(&[same.clone(), same]);
    assert_eq!(labels.len(), 2);
    assert!(
        labels
            .iter()
            .all(|l| l.hint.is_none() && l.name == "lib.rs"),
        "no run of folders separates a path from itself: {labels:?}"
    );
}

/// **`close_all` leaves the canvas and nothing else.**
#[test]
fn close_all_leaves_the_canvas() {
    let mut t = tabs(&["a/one.rs", "a/two.rs"]);
    t.close_all();
    assert!(t.is_empty());
    assert_eq!(t.active_index(), None);
}

/// Each tab keeps its caret while it is open; a file that is not open
/// is not remembered, and closing a tab forgets its caret.
#[test]
fn a_tab_keeps_its_caret_until_it_closes() {
    let mut tabs = EditorTabs::default();
    let a = PathBuf::from("a.rs");
    tabs.remember_caret(&a, 3, 1);
    assert_eq!(tabs.caret_of(&a), None);
    tabs.open(a.clone());
    tabs.remember_caret(&a, 3, 1);
    assert_eq!(tabs.caret_of(&a), Some((3, 1)));
    tabs.close(0);
    tabs.open(a.clone());
    assert_eq!(tabs.caret_of(&a), None);
}

/// **`retain` closes what it is told to, and the front follows each close.**
#[test]
fn retain_closes_the_rest_and_keeps_the_front_honest() {
    let mut t = tabs(&["a/one.rs", "a/two.rs", "a/three.rs"]);
    t.activate(2);
    t.retain(|p| p != Path::new("a/two.rs"));
    let left: Vec<_> = t.files().iter().map(|p| p.display().to_string()).collect();
    assert_eq!(left, ["a/one.rs", "a/three.rs"]);
    assert_eq!(t.active_file(), Some(Path::new("a/three.rs")));
    t.retain(|_| false);
    assert!(t.is_empty() && t.active_index().is_none());
}

/// **A module unit does not push a loose tab, and carries the active file in Code view.**
#[test]
fn opening_a_module_unit_does_not_add_a_loose_tab() {
    let tmp = std::env::temp_dir().join("crawrad_test_editor_tabs_module");
    let _ = std::fs::remove_dir_all(&tmp);
    let _ = std::fs::create_dir_all(&tmp);
    let unit = tmp.join("form_main.rs");
    let form = tmp.join("form_main.crawform");
    std::fs::write(&unit, "fn main() {}\n").unwrap();
    std::fs::write(&form, "form content\n").unwrap();

    let mut t = EditorTabs::default();
    let idx = t.open(unit.clone());
    assert_eq!(idx, 0);
    assert_eq!(t.len(), 0, "module unit must not be added to loose files");
    assert_eq!(
        t.active_index(),
        None,
        "canvas/module mode leaves active_index None"
    );
    assert_eq!(t.active_file(), Some(unit.as_path()));
    assert_eq!(t.module_unit(), Some(unit.as_path()));

    // Caret is remembered for module unit as well
    t.remember_caret(&unit, 12, 4);
    assert_eq!(t.caret_of(&unit), Some((12, 4)));

    // Returning to design clears the active module unit
    t.show_design();
    assert_eq!(t.active_file(), None);
    assert_eq!(t.module_unit(), None);

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn activate_last_restores_the_last_active_code_tab() {
    let mut t = EditorTabs::default();
    assert!(!t.activate_last());

    t.open("a/one.rs");
    t.open("a/two.rs");
    t.activate(0);
    t.show_design();
    assert_eq!(t.active_index(), None);

    assert!(t.activate_last());
    assert_eq!(t.active_file(), Some(Path::new("a/one.rs")));
}

/// **Closing the last form leaves the open code in front (#365).** With a
/// form still open, the Design tab comes forward as before.
#[test]
fn front_after_form_keeps_the_code_when_no_form_is_left() {
    let mut t = EditorTabs::default();
    assert!(!t.front_after_form(false), "no code open: Design");
    t.open("README.md");
    t.open("src/main.rs");
    t.activate(0);
    assert!(!t.front_after_form(true), "a form is open: Design");
    assert_eq!(t.active_index(), None);
    assert!(t.front_after_form(false));
    assert_eq!(
        t.active_index(),
        Some(0),
        "the last code tab, not the newest"
    );
}

/// **The open-files list is the tabs, not the unsaved buffers (#365).** A
/// saved tab is listed; the file in front is the active one, not the form.
#[test]
fn open_files_lists_every_tab_and_flags_the_one_in_front() {
    use crate::{HostModel, ViewCenter};
    let mut host = HostModel::default();
    host.set_active_file(Some(PathBuf::from("src/form_main.crawform")));
    let mut t = tabs(&["README.md", "src/main.rs"]);
    t.activate(0);
    host.set_buffer(PathBuf::from("src/main.rs"), "fn main() {}".into());
    host.set_center(ViewCenter::Code);
    let json = host.open_files_json(&t);
    let rows = json["open_files"].as_array().expect("a list");
    let row = |p: &str| rows.iter().find(|r| r["path"] == p).expect(p).clone();
    assert_eq!(json["count"], 3);
    assert_eq!(row("README.md")["is_active"], true);
    assert_eq!(row("README.md")["is_dirty"], false);
    assert_eq!(row("src/main.rs")["is_dirty"], true);
    assert_eq!(row("src/form_main.crawform")["is_active"], false);
    host.set_center(ViewCenter::Design);
    let json = host.open_files_json(&t);
    let form = json["open_files"]
        .as_array()
        .expect("a list")
        .iter()
        .find(|r| r["path"] == "src/form_main.crawform")
        .expect("the form")
        .clone();
    assert_eq!(form["is_active"], true, "Design in front: the form is");
}

#[test]
fn the_strip_acts_on_the_editor_in_front() {
    let mut tabs = EditorTabs::default();
    tabs.split();
    assert_eq!(tabs.beside(), None, "nothing open, nothing to split");
    assert!(!tabs.cross());

    tabs.open("a.txt");
    tabs.split();
    assert_eq!(tabs.beside(), Some(Path::new("a.txt")));
    assert!(tabs.right_in_front());

    // The other one stays while this one goes to another file.
    tabs.open("b.txt");
    assert_eq!(tabs.beside(), Some(Path::new("a.txt")));
    assert!(tabs.cross());
    assert_eq!(tabs.active_file(), Some(Path::new("a.txt")));
    assert_eq!(tabs.beside(), Some(Path::new("b.txt")));
    assert!(!tabs.right_in_front());

    // Back to one: the one in front stays.
    tabs.split();
    assert_eq!(tabs.active_file(), Some(Path::new("a.txt")));
    assert_eq!(tabs.beside(), None);
    assert_eq!(tabs.len(), 2);
}

#[test]
fn closing_the_file_beside_leaves_one_editor() {
    let mut tabs = EditorTabs::default();
    tabs.open("a.txt");
    tabs.split();
    tabs.open("b.txt");
    tabs.close(0);
    assert_eq!(tabs.beside(), None);
    assert_eq!(tabs.active_file(), Some(Path::new("b.txt")));

    tabs.split();
    tabs.close_all();
    assert_eq!(tabs.beside(), None);
}
