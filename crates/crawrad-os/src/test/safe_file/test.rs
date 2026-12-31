//! What is left of a file when writing it fails.

use super::*;

/// A folder of the test, with `form.txt` in it.
fn with_a_file(name: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("crawrad-whole-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("form.txt");
    fs::write(&file, "the work of a week").unwrap();
    (dir, file)
}

/// Only `form.txt` is in the folder.
fn nothing_is_left(dir: &Path) -> bool {
    fs::read_dir(dir).unwrap().count() == 1
}

#[test]
fn a_disk_that_fills_up_leaves_the_file_as_it_was() {
    let (dir, file) = with_a_file("full");
    let failed = replace(&file, |half| {
        half.write_all(b"the work of")?;
        Err(Error::from(ErrorKind::StorageFull))
    });
    let Err(Failure::Told(why)) = failed else {
        panic!("it says why: {failed:?}");
    };
    assert_eq!(why.kind(), ErrorKind::StorageFull);
    assert_eq!(fs::read_to_string(&file).unwrap(), "the work of a week");
    assert!(nothing_is_left(&dir));
    // And the next save, with room again, goes in
    write(&file, "more work").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "more work");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_read_only_file_is_refused_with_its_reason() {
    let (dir, file) = with_a_file("read-only");
    let free = fs::metadata(&file).unwrap().permissions();
    let mut shut = free.clone();
    shut.set_readonly(true);
    fs::set_permissions(&file, shut).unwrap();
    let why = write(&file, "other").unwrap_err();
    assert_eq!(why.kind(), ErrorKind::PermissionDenied);
    assert!(why.to_string().contains("read-only"), "{why}");
    assert_eq!(fs::read_to_string(&file).unwrap(), "the work of a week");
    assert!(nothing_is_left(&dir));
    fs::set_permissions(&file, free).unwrap();
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_folder_that_does_not_exist_is_told_and_not_made() {
    let (dir, _) = with_a_file("nowhere");
    let lost = dir.join("gone").join("form.txt");
    assert_eq!(write(&lost, "x").unwrap_err().kind(), ErrorKind::NotFound);
    assert!(!dir.join("gone").exists());
    fs::remove_dir_all(dir).unwrap();
}

/// A name that is a folder is an error, and the folder stays.
#[test]
fn a_folder_in_the_place_of_the_file_is_told() {
    let (dir, _) = with_a_file("folder");
    fs::create_dir(dir.join("sub")).unwrap();
    assert!(write(dir.join("sub"), "x").is_err());
    assert!(dir.join("sub").is_dir());
    assert!(!dir.join("sub.crawrad-tmp").exists());
    fs::remove_dir_all(dir).unwrap();
}

/// Some programs keep a file open and let others write it, but not replace it.
#[cfg(windows)]
#[test]
fn a_file_open_in_another_program_is_still_saved() {
    use std::os::windows::fs::OpenOptionsExt;
    const READ_AND_WRITE: u32 = 0x1 | 0x2;
    let (dir, file) = with_a_file("open");
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(READ_AND_WRITE)
        .open(&file)
        .unwrap();
    write(&file, "saved all the same").unwrap();
    drop(held);
    assert_eq!(fs::read_to_string(&file).unwrap(), "saved all the same");
    assert!(nothing_is_left(&dir));
    fs::remove_dir_all(dir).unwrap();
}

/// One that lets nobody write is an error, and the text stays.
#[cfg(windows)]
#[test]
fn a_file_locked_by_another_program_is_told() {
    use std::os::windows::fs::OpenOptionsExt;
    let (dir, file) = with_a_file("locked");
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(0x1)
        .open(&file)
        .unwrap();
    assert!(write(&file, "other").is_err());
    drop(held);
    assert_eq!(fs::read_to_string(&file).unwrap(), "the work of a week");
    assert!(nothing_is_left(&dir));
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn a_link_stays_a_link_and_a_script_stays_one_that_runs() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, file) = with_a_file("link");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    let link = dir.join("link.txt");
    std::os::unix::fs::symlink(&file, &link).unwrap();
    write(&link, "through it").unwrap();
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(fs::read_to_string(&file).unwrap(), "through it");
    let mode = fs::metadata(&file).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o755);
    fs::remove_dir_all(dir).unwrap();
}
