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

#[test]
fn edits_write_disk_refuse_safely_and_round_trip_undo_redo() {
    use crawrad_flow_view::FlowEdit;

    let path = temp_flow_file("edit_round_trip", PONG_FLOW);
    let mut doc = FlowDoc::open(&path).expect("open pong flow");

    // AddScene selects the new scene and writes to disk.
    doc.edit(FlowEdit::AddScene).expect("add scene");
    assert_eq!(doc.selected, Some(3));
    let on_disk = std::fs::read_to_string(&path).unwrap();
    assert!(on_disk.contains("Scene2"));
    assert!(on_disk.ends_with('\n'));
    // It lands in view: at the left, under every other box — not in a far column.
    let pic = doc.picture();
    let new_box = pic.nodes[3].rect;
    let lowest = pic.nodes[..3]
        .iter()
        .map(|n| n.rect.y + n.rect.h)
        .fold(0.0, f64::max);
    assert_eq!(new_box.x, 120.0);
    assert!(
        new_box.y > lowest,
        "new box at y={} overlaps the others",
        new_box.y
    );
    doc.undo().expect("undo add");
    assert_eq!(doc.flow.scenes.len(), 3, "add and place are one undo step");
    doc.redo().expect("redo add");
    doc.select(3);

    // Rename keeps selection on the renamed scene.
    doc.edit(FlowEdit::Rename(3, "Bonus".to_string()))
        .expect("rename");
    assert_eq!(doc.selected, Some(3));
    assert_eq!(doc.flow.scenes[3].name, "Bonus");

    // Move updates `at` and shows in describe().
    doc.edit(FlowEdit::Move(3, 500.0, 120.0)).expect("move");
    let desc = doc.describe();
    assert_eq!(desc["scenes"][3]["at"], serde_json::json!([500.0, 120.0]));
    assert!(desc["scenes"][3]["rect"]["w"].as_f64().unwrap() > 0.0);

    // MakeStart changes start.
    doc.edit(FlowEdit::MakeStart(3)).expect("make start");
    assert_eq!(doc.flow.start, "Bonus");

    // Remove of start is refused and leaves file and doc untouched.
    let before_doc = doc.clone();
    let before_disk = std::fs::read_to_string(&path).unwrap();
    let err = doc.edit(FlowEdit::Remove(3)).unwrap_err();
    assert!(err.contains("make another scene the start first"), "{err}");
    assert_eq!(doc.flow, before_doc.flow);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before_disk);

    // Remove non-start succeeds.
    doc.edit(FlowEdit::MakeStart(0)).expect("restore start");
    doc.edit(FlowEdit::Remove(3)).expect("remove Bonus");
    assert_eq!(doc.flow.scenes.len(), 3);

    // Undo then redo round-trips.
    assert!(doc.undo().expect("undo remove"));
    assert_eq!(doc.flow.scenes.len(), 4);
    assert!(doc.redo().expect("redo remove"));
    assert_eq!(doc.flow.scenes.len(), 3);

    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}
