use std::path::PathBuf;

use crate::flow_doc::FlowDoc;

const PONG_FLOW: &str = include_str!("../../../../../examples/game/pong/pong/pong.crawflow");

fn temp_flow_file(name: &str, body: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "crawrad_flow_doc_test_{}_{}",
        std::process::id(),
        name
    ));
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("game.crawflow");
    std::fs::write(&path, body).expect("write temp crawflow");
    path
}

#[test]
fn open_selects_start_scene_and_resolves_scene_path() {
    let path = temp_flow_file("open", PONG_FLOW);
    let mut doc = FlowDoc::open(&path).expect("open pong flow");
    assert_eq!(doc.selected, Some(0));

    doc.select(1);
    assert_eq!(doc.selected, Some(1));

    doc.select(99);
    assert_eq!(doc.selected, Some(1));

    let expected = path.parent().unwrap().join("src/game/playing.rs");
    assert_eq!(doc.scene_path(1), Some(expected));
    assert_eq!(doc.scene_path(99), None);

    let pic = doc.picture();
    assert_eq!(pic.panel_title(), "Playing Scene");

    let desc = doc.describe();
    assert_eq!(desc["start"], "Title");
    assert_eq!(desc["selected"], "Playing");
    assert_eq!(desc["scenes"].as_array().unwrap().len(), 3);
    assert_eq!(desc["transitions"].as_array().unwrap().len(), 4);

    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn open_error_names_the_file() {
    let missing = PathBuf::from("nonexistent_dir_xyz/missing_game.crawflow");
    let err = FlowDoc::open(&missing).expect_err("missing file should fail");
    assert!(err.contains("missing_game.crawflow"), "{err}");
}
