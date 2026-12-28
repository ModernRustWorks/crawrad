use crawrad_flow_view::{FieldEdit, FlowEdit, FlowRect, PieceLook};

use crate::flow_doc::FlowDoc;

const FLOW: &str =
    r#"{ "version": 1, "start": "Title", "scenes": [{ "name": "Title" }, { "name": "Play" }] }"#;

/// The flow of a game in a folder of this test, with the scene `Play` open.
fn play(test: &str) -> (std::path::PathBuf, FlowDoc) {
    let id = std::process::id();
    let dir = std::env::temp_dir().join(format!("crawrad_flow_field_{id}_{test}"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("game.crawflow");
    std::fs::write(&path, FLOW).unwrap();
    let mut doc = FlowDoc::open(&path).unwrap();
    assert!(doc.field().is_none(), "the flow is what opens");
    doc.open_field(1).unwrap();
    (dir, doc)
}

#[test]
fn a_piece_is_added_shaped_and_removed_in_the_open_scene() {
    let (dir, mut doc) = play("edits");
    assert_eq!(doc.field().unwrap().scene, "Play");

    let add = |kind: &str, x| FieldEdit::Add(kind.to_string(), x, 40.0);
    doc.edit_field(add("box", 10.0)).unwrap();
    doc.edit_field(add("text", 200.0)).unwrap();
    let field = doc.field().unwrap();
    assert_eq!(field.pieces.len(), 2);
    assert_eq!(field.selected, Some(1), "a new piece is selected");
    assert!(matches!(field.pieces[1].look, PieceLook::Text { .. }));
    assert_eq!(field.pieces[0].rect.x, 10.0);

    let rect = FlowRect {
        x: 30.0,
        y: 50.0,
        w: 60.0,
        h: 20.0,
    };
    doc.edit_field(FieldEdit::Shape(0, rect)).unwrap();
    assert_eq!(doc.field().unwrap().selected_rect(), Some(rect));
    assert_eq!(doc.selected_piece().unwrap().name, "box1");

    doc.undo().unwrap();
    assert_eq!(doc.field().unwrap().pieces[0].rect.x, 10.0);
    doc.edit_field(FieldEdit::Remove(0)).unwrap();
    let field = doc.field().unwrap();
    assert_eq!((field.pieces.len(), field.selected), (1, None));
    let on_disk = std::fs::read_to_string(&doc.path).unwrap();
    assert!(on_disk.contains("text1") && !on_disk.contains("box1"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn undoing_a_new_piece_leaves_nothing_selected() {
    let (dir, mut doc) = play("undo");
    doc.edit_field(FieldEdit::Add("box".to_string(), 0.0, 0.0))
        .unwrap();
    doc.undo().unwrap();
    assert!(doc.selected_piece().is_none());
    assert_eq!(doc.field().unwrap().scene, "Play", "the scene stays open");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn what_is_not_there_is_refused_and_the_flow_comes_back() {
    let (dir, mut doc) = play("refused");
    assert!(doc.open_field(7).is_err());
    let rect = FlowRect::default();
    for edit in [
        FieldEdit::Remove(3),
        FieldEdit::Shape(3, rect),
        FieldEdit::Add("button".to_string(), 0.0, 0.0),
    ] {
        assert!(doc.edit_field(edit).is_err());
    }
    doc.edit_field(FieldEdit::Close).unwrap();
    assert!(doc.field().is_none());
    assert!(doc.edit_field(FieldEdit::Select(None)).is_err());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_canvas_opens_and_edits_a_scene_through_the_flow() {
    let (dir, mut doc) = play("canvas");
    doc.edit(FlowEdit::Field(FieldEdit::Close)).unwrap();
    assert!(doc.picture().field.is_none());
    doc.edit(FlowEdit::OpenField(0)).unwrap();
    let add = FieldEdit::Add("text".to_string(), 0.0, 0.0);
    doc.edit(FlowEdit::Field(add)).unwrap();
    let field = doc.picture().field.unwrap();
    assert_eq!((field.scene.as_str(), field.pieces.len()), ("Title", 1));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_piece_of_the_toolbox_is_in_hand_until_it_is_placed() {
    let (dir, mut doc) = play("toolbox");
    for (class, label) in crate::flow_piece::TOOLBOX {
        doc.take(class);
        let kind = doc.field().unwrap().placing.unwrap();
        assert_eq!(kind, label.to_lowercase());
        doc.edit_field(FieldEdit::Add(kind, 0.0, 0.0)).unwrap();
        assert_eq!(doc.field().unwrap().placing, None);
    }
    doc.take("Button");
    assert_eq!(doc.field().unwrap().placing, None);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_inspector_changes_one_thing_of_a_piece() {
    let (dir, mut doc) = play("inspector");
    doc.edit_field(FieldEdit::Add("text".to_string(), 0.0, 0.0))
        .unwrap();
    let change = |what: &str, to: &str| FieldEdit::Change(0, what.to_string(), to.to_string());
    for (what, to) in [
        ("name", "title"),
        ("x", "12,5"),
        ("size", "48"),
        ("text", "Options"),
        ("color", "#ff0000"),
        ("collides", "true"),
    ] {
        doc.edit_field(change(what, to)).unwrap();
    }
    let piece = doc.selected_piece().expect("it goes on selected").clone();
    assert_eq!((piece.name.as_str(), piece.rect.x), ("title", 12.5));
    assert!(piece.collides);
    let field = doc.field().unwrap();
    let PieceLook::Text { text, size, color } = &field.pieces[0].look else {
        panic!("a text stays a text");
    };
    assert_eq!(
        (text.as_str(), *size, color.as_str()),
        ("Options", 48.0, "#ff0000")
    );
    for (what, to) in [
        ("x", "left"),
        ("w", "0"),
        ("name", "My Title"),
        ("color", "red"),
    ] {
        assert!(doc.edit_field(change(what, to)).is_err(), "{what}");
    }
    assert_eq!(doc.field().unwrap(), field);
    let _ = std::fs::remove_dir_all(dir);
}
