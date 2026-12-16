use serde_json::json;

use super::{definitions, result};

const EXPECTED_TOOLS: [&str; 14] = [
    "data.connections",
    "data.tree",
    "data.open_table",
    "data.read",
    "data.edit",
    "data.insert",
    "data.delete",
    "data.pending",
    "data.save",
    "data.discard",
    "data.query",
    "data.open_query",
    "data.connect",
    "data.remove_connection",
];

#[test]
fn definitions_include_every_data_tool_with_object_schema() {
    let defs = definitions();
    assert_eq!(defs.len(), EXPECTED_TOOLS.len());
    for expected in EXPECTED_TOOLS {
        let def = defs
            .iter()
            .find(|d| d.name == expected)
            .unwrap_or_else(|| panic!("missing tool definition for {expected}"));
        assert!(!def.description.trim().is_empty(), "{expected}");
        assert_eq!(def.input_schema["type"], "object", "{expected}");
        assert!(def.input_schema["properties"].is_object(), "{expected}");
    }
}

#[test]
fn result_maps_ok_and_error() {
    let (ok_res, ok_audit) = result(Ok(json!({ "applied": 2 })));
    assert_eq!(ok_audit, "applied");
    assert!(!ok_res.is_error);
    assert_eq!(ok_res.data, Some(json!({ "applied": 2 })));

    let (err_res, err_audit) = result(Err("unknown table".to_string()));
    assert_eq!(err_audit, "error");
    assert!(err_res.is_error);
    assert_eq!(err_res.data.as_ref().unwrap()["code"], "data-refused");
    assert_eq!(err_res.data.as_ref().unwrap()["message"], "unknown table");
}
