use std::path::PathBuf;

use serde_json::json;

use crate::flow_doc::{FlowDoc, NO_FLOW_OPEN};
use crate::flow_tool::run;

const PONG_FLOW: &str = include_str!("../../../../../examples/games/pong/pong/pong.crawflow");

fn temp_flow_file(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "crawrad_flow_tool_test_{}_{}",
        std::process::id(),
        name
    ));
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("game.crawflow");
    std::fs::write(&path, PONG_FLOW).expect("write temp crawflow");
    path
}

#[test]
fn ignores_non_flow_prefix_and_refuses_when_no_doc() {
    assert!(run(None, "android.setup", &json!({})).is_none());
    let err = run(None, "flow.add_scene", &json!({}))
        .unwrap()
        .unwrap_err();
    assert_eq!(err, NO_FLOW_OPEN);
}

#[test]
fn flow_tools_add_rename_move_transition_and_undo() {
    let path = temp_flow_file("ops");
    let mut doc = FlowDoc::open(&path).expect("open");

    let added = run(Some(&mut doc), "flow.add_scene", &json!({}))
        .unwrap()
        .unwrap();
    assert_eq!(added["selected"], "Scene2");

    // Simulate an existing old scene file to verify the rename note.
    let old_rs = path.parent().unwrap().join("src/game/scene2.rs");
    std::fs::create_dir_all(old_rs.parent().unwrap()).unwrap();
    std::fs::write(&old_rs, "// old").unwrap();

    let renamed = run(
        Some(&mut doc),
        "flow.rename_scene",
        &json!({ "scene": "Scene2", "name": "Bonus" }),
    )
    .unwrap()
    .unwrap();
    assert_eq!(renamed["selected"], "Bonus");
    assert!(
        renamed["note"]
            .as_str()
            .unwrap()
            .contains("src/game/bonus.rs")
    );

    let moved = run(
        Some(&mut doc),
        "flow.move_scene",
        &json!({ "scene": "Bonus", "x": 400.0, "y": 200.0 }),
    )
    .unwrap()
    .unwrap();
    assert_eq!(moved["scenes"][3]["at"], json!([400.0, 200.0]));

    let bad_tr = run(
        Some(&mut doc),
        "flow.add_transition",
        &json!({ "from": "Title", "to": "Bonus", "trigger": { "Bogus": 1 } }),
    )
    .unwrap()
    .unwrap_err();
    assert!(bad_tr.contains(r#"{"Key":"Space"}"#), "{bad_tr}");

    let tr_added = run(
        Some(&mut doc),
        "flow.add_transition",
        &json!({ "from": "Title", "to": "Bonus", "trigger": { "Timer": 2.5 } }),
    )
    .unwrap()
    .unwrap();
    assert_eq!(tr_added["transitions"].as_array().unwrap().len(), 5);

    let undone = run(Some(&mut doc), "flow.undo", &json!({}))
        .unwrap()
        .unwrap();
    assert_eq!(undone["transitions"].as_array().unwrap().len(), 4);

    let redone = run(Some(&mut doc), "flow.redo", &json!({}))
        .unwrap()
        .unwrap();
    assert_eq!(redone["transitions"].as_array().unwrap().len(), 5);

    let bad_set = run(
        Some(&mut doc),
        "flow.set_trigger",
        &json!({ "index": 4, "trigger": { "Bogus": 1 } }),
    )
    .unwrap()
    .unwrap_err();
    assert!(bad_set.contains(r#"{"Key":"Space"}"#), "{bad_set}");

    let updated = run(
        Some(&mut doc),
        "flow.set_trigger",
        &json!({ "index": 4, "trigger": { "Condition": "bonus_ready" } }),
    )
    .unwrap()
    .unwrap();
    assert_eq!(updated["transitions"][4]["trigger"], "If bonus_ready");

    let wired = run(
        Some(&mut doc),
        "flow.wire_event",
        &json!({ "scene": "Bonus", "event": "OnEnter" }),
    )
    .unwrap()
    .unwrap();
    assert_eq!(wired["handler"], "bonus_on_enter");
    let file = wired["file"].as_str().unwrap().replace('\\', "/");
    assert!(file.ends_with("src/game/bonus.rs"), "{file}");
    let code = std::fs::read_to_string(&file).unwrap();
    assert!(
        code.contains("fn bonus_on_enter"),
        "the stub is generated:\n{code}"
    );

    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn the_pieces_of_a_scene_are_added_changed_and_removed() {
    let path = temp_flow_file("pieces");
    let mut doc = FlowDoc::open(&path).expect("open");
    let mut call = |tool: &str, args| run(Some(&mut doc), tool, &args).unwrap();
    call("flow.add_scene", json!({ "name": "Options" })).unwrap();
    let pieces = |answer: &serde_json::Value| answer["scenes"][3]["entities"].clone();

    let added = call(
        "flow.add_entity",
        json!({ "scene": "Options", "kind": "box", "x": 5 }),
    );
    let added = added.unwrap();
    assert!(added["note"].as_str().unwrap().contains("box1"));
    let the_box = json!({
        "name": "box1", "kind": "box", "color": "#ff8a3d", "collides": false,
        "x": 5.0, "y": 260.0, "w": 80.0, "h": 80.0,
    });
    assert_eq!(pieces(&added), json!([the_box]));

    let text = json!({ "scene": "Options", "kind": "text", "name": "title", "text": "Options" });
    call("flow.add_entity", text).unwrap();
    let change = json!({
        "scene": "Options", "name": "title", "new_name": "heading", "size": 48, "place": 0,
    });
    let changed = pieces(&call("flow.set_entity", change).unwrap());
    assert_eq!(changed[0]["name"], "heading");
    assert_eq!(changed[0]["text"], "Options");
    assert_eq!(changed[0]["size"], 48.0);
    assert_eq!(changed[1], the_box);

    let undone = pieces(&call("flow.undo", json!({})).unwrap());
    assert_eq!(undone[1]["name"], "title");
    let gone = json!({ "scene": "Options", "name": "box1" });
    let left = pieces(&call("flow.remove_entity", gone).unwrap());
    assert_eq!(left.as_array().unwrap().len(), 1);

    let on_disk = std::fs::read_to_string(&path).unwrap();
    assert!(on_disk.contains("title") && !on_disk.contains("box1"));
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn a_wrong_argument_of_a_piece_is_said_and_nothing_is_written() {
    let path = temp_flow_file("wrong_piece");
    let mut doc = FlowDoc::open(&path).expect("open");
    run(
        Some(&mut doc),
        "flow.add_scene",
        &json!({ "name": "Options" }),
    );
    let made = json!({ "scene": "Options", "kind": "box" });
    run(Some(&mut doc), "flow.add_entity", &made)
        .unwrap()
        .unwrap();
    let before = std::fs::read_to_string(&path).unwrap();
    for (tool, args, says) in [
        (
            "add",
            json!({ "scene": "Options", "kind": "button" }),
            "`box` or `text`",
        ),
        (
            "add",
            json!({ "scene": "Options", "kind": "box", "text": "x" }),
            "a box has no `text`",
        ),
        (
            "add",
            json!({ "scene": "Nowhere", "kind": "box" }),
            "the scenes are",
        ),
        (
            "set",
            json!({ "scene": "Options", "name": "sun" }),
            "the pieces are box1",
        ),
        (
            "set",
            json!({ "scene": "Options", "name": "box1", "x": "left" }),
            "must be a number",
        ),
        (
            "set",
            json!({ "scene": "Options", "name": "box1", "w": 0 }),
            "above zero",
        ),
        (
            "set",
            json!({ "scene": "Options", "name": "box1", "place": -1 }),
            "non-negative",
        ),
        (
            "remove",
            json!({ "scene": "Options", "name": "sun" }),
            "the pieces are box1",
        ),
    ] {
        let tool = format!("flow.{tool}_entity");
        let why = run(Some(&mut doc), &tool, &args).unwrap().unwrap_err();
        assert!(why.contains(says), "{tool}: {why}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
    }
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn an_agent_opens_a_scene_and_goes_back() {
    let path = temp_flow_file("open_scene");
    let mut doc = FlowDoc::open(&path).expect("open");
    run(
        Some(&mut doc),
        "flow.add_scene",
        &json!({ "name": "Options" }),
    );
    let mut open = |args| run(Some(&mut doc), "flow.open_scene", &args).unwrap();
    assert_eq!(
        open(json!({ "scene": "Options" })).unwrap()["open_scene"],
        "Options"
    );
    assert!(open(json!({ "scene": "Nowhere" })).is_err());
    assert_eq!(open(json!({})).unwrap()["open_scene"], json!(null));
    assert_eq!(open(json!({})).unwrap()["open_scene"], json!(null));
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn an_agent_wires_a_key_and_takes_it_off() {
    let path = temp_flow_file("unwire");
    let mut doc = FlowDoc::open(&path).expect("open");
    run(
        Some(&mut doc),
        "flow.add_scene",
        &json!({ "name": "Options" }),
    );
    let event = json!({ "scene": "Options", "event": "OnKey Left" });
    doc.change(|flow| crawrad_game::wire_event(flow, "Options", "Key Left"))
        .unwrap();
    let mut off = || run(Some(&mut doc), "flow.unwire_event", &event).unwrap();
    assert!(off().is_ok());
    assert!(off().unwrap_err().contains("no handler for `OnKey Left`"));
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}
