use super::{android_folder, data_dir};
use std::path::PathBuf;

const STATUS: &str = "Name:\tMain\nUid:\t10234\t10234\t10234\t10234\nGid:\t10234\n";

#[test]
fn a_program_of_a_phone_keeps_its_data_in_the_folder_android_gave_it() {
    let folder = PathBuf::from("/data/user/0/rust.time_sheet/files");
    for called in ["rust.time_sheet\0", "rust.time_sheet:sync\0-x\0"] {
        assert_eq!(android_folder(called, STATUS), Some(folder.clone()));
    }
}

#[test]
fn the_second_person_of_a_phone_has_a_folder_of_their_own() {
    let status = STATUS.replace("10234", "1010234");
    let folder = android_folder("rust.time_sheet\0", &status);
    assert_eq!(
        folder,
        Some(PathBuf::from("/data/user/10/rust.time_sheet/files"))
    );
}

#[test]
fn what_the_system_does_not_say_is_not_made_up() {
    assert_eq!(android_folder("", STATUS), None);
    assert_eq!(android_folder("rust.time_sheet\0", "Name:\tMain\n"), None);
}

#[test]
fn the_folder_ends_in_the_name_of_the_program() {
    assert!(data_dir("Home Budget").ends_with("Home Budget"));
}
