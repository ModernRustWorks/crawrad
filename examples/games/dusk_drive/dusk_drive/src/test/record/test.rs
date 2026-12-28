use super::*;

#[test]
fn the_best_is_read_back_and_a_broken_file_is_zero() {
    let folder = std::env::temp_dir().join(format!("dusk-drive-{}", std::process::id()));
    let place = folder.join("deeper").join("best.txt");
    assert_eq!(read(&place), 0);
    keep(&place, 12_340);
    assert_eq!(read(&place), 12_340);
    std::fs::write(&place, "not a number").expect("written");
    assert_eq!(read(&place), 0);
    std::fs::remove_dir_all(folder).expect("removed");
}
