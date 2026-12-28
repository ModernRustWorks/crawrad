//! What goes to the Trash leaves its place whole, and can be put back.

use super::*;

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("crawrad-trash-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_missing_item_is_an_error_and_not_a_success() {
    let gone = scratch("missing").join("nothing.rs");
    assert_eq!(
        move_to_trash(&gone).unwrap_err().kind(),
        std::io::ErrorKind::NotFound
    );
}

/// The real one. On Windows it is asked for by name, so that every local run
/// of the suite does not leave a file in the developer's Recycle Bin.
#[test]
#[cfg_attr(windows, ignore = "leaves two items in the real Recycle Bin")]
fn a_file_and_a_folder_leave_the_disk_for_the_systems_trash() {
    let dir = scratch("real");
    let file = dir.join("crawrad trash test \u{e7}.txt");
    std::fs::write(&file, "x").unwrap();
    move_to_trash(&file).unwrap();
    assert!(!file.exists());
    let folder = dir.join("crawrad-trash-test-folder");
    std::fs::create_dir_all(folder.join("deep")).unwrap();
    move_to_trash(&folder).unwrap();
    assert!(!folder.exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_freedesktop_trash_keeps_the_item_and_where_it_came_from() {
    let dir = scratch("freedesktop");
    let trash = dir.join("Trash");
    let item = dir.join("a b.rs");
    for text in ["one", "two"] {
        std::fs::write(&item, text).unwrap();
        freedesktop::put(&item, &trash, std::path::Path::new("/home/me/a b.rs")).unwrap();
        assert!(!item.exists());
    }
    let read = |p: &str| std::fs::read_to_string(trash.join(p)).unwrap();
    // Two of the same name live side by side.
    assert_eq!(read("files/a b.rs"), "one");
    assert_eq!(read("files/a b.rs.2"), "two");
    let info = read("info/a b.rs.2.trashinfo");
    assert!(info.starts_with("[Trash Info]\nPath=/home/me/a%20b.rs\nDeletionDate=20"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_failed_move_leaves_no_record_behind() {
    let dir = scratch("failed");
    let trash = dir.join("Trash");
    let missing = dir.join("missing.rs");
    assert!(freedesktop::put(&missing, &trash, &missing).is_err());
    assert_eq!(std::fs::read_dir(trash.join("info")).unwrap().count(), 0);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_deletion_date_is_the_calendars() {
    assert_eq!(freedesktop::date(0), "1970-01-01T00:00:00");
    assert_eq!(freedesktop::date(951_782_400), "2000-02-29T00:00:00");
    assert_eq!(freedesktop::date(1_798_761_599), "2026-12-31T23:59:59");
}
