use super::*;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crawrad_place_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("one").join("src")).unwrap();
    std::fs::write(
        dir.join("one").join(MANIFEST),
        "[package]\nname = \"one\"\n",
    )
    .unwrap();
    std::fs::write(dir.join("one/src/main.rs"), "fn main() {}\n").unwrap();
    dir
}

/// A package that joins a project while its file is open is seen in it, though
/// the answer from before was remembered.
#[test]
fn a_place_is_asked_again_when_a_manifest_changes() {
    let dir = folder("joins");
    let (one, file) = (dir.join("one"), dir.join("one").join("src").join("main.rs"));
    let places = Places::default();
    let alone = (Some(one.clone()), Some(one.clone()));
    assert_eq!(places.of(&file), alone);
    assert_eq!(places.of(&file), alone, "the same, remembered");
    assert_eq!(places.seen.borrow().len(), 1);

    let workspace = "[workspace]\nmembers = [\"one\"]\n";
    std::fs::write(dir.join(MANIFEST), workspace).unwrap();
    assert_eq!(places.of(&file), (Some(one), Some(dir.clone())));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A file in no package has no place, and the list never grows without end.
#[test]
fn only_a_few_files_are_remembered() {
    let dir = folder("few");
    let places = Places::default();
    assert_eq!(places.of(Path::new("loose.txt")), (None, None));
    for i in 0..KEPT + 3 {
        places.of(&dir.join("one").join("src").join(format!("f{i}.rs")));
    }
    assert_eq!(places.seen.borrow().len(), KEPT);
    let _ = std::fs::remove_dir_all(&dir);
}
