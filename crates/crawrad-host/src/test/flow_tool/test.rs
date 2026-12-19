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
