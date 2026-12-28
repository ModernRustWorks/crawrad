//! Unit tests for view_tool.

use super::{VALID_PANEL_NAMES, open_menu_result, panel_shown, parse_panel_name, view_read_result};
use crate::protocol::{ToolCallResult, ToolContent};
use crawrad_actions::Panel;
use serde_json::{Value, json};

fn content_json(res: &ToolCallResult) -> Value {
    let ToolContent::Text { text } = &res.content[0] else {
        panic!("expected text content");
    };
    serde_json::from_str(text).expect("read tool content must be valid JSON")
}

#[test]
fn parse_panel_name_resolves_all_standard_names_and_aliases() {
    assert_eq!(parse_panel_name("Explorer"), Some(Panel::Explorer));
    assert_eq!(parse_panel_name("explorer"), Some(Panel::Explorer));
    assert_eq!(parse_panel_name("Inspector"), Some(Panel::Inspector));
    assert_eq!(parse_panel_name("object inspector"), Some(Panel::Inspector));
    assert_eq!(parse_panel_name("Palette"), Some(Panel::Components));
    assert_eq!(parse_panel_name("Structure"), Some(Panel::Components));
    assert_eq!(parse_panel_name("Components"), Some(Panel::Components));
    assert_eq!(parse_panel_name("packages"), Some(Panel::Packages));
    assert_eq!(parse_panel_name("Debug"), Some(Panel::Debug));
    assert_eq!(parse_panel_name("run and debug"), Some(Panel::Debug));
    assert_eq!(parse_panel_name("Extensions"), Some(Panel::Extensions));
    assert_eq!(parse_panel_name("chat"), Some(Panel::Chat));
    assert_eq!(parse_panel_name("terminal"), Some(Panel::Terminal));
    assert_eq!(parse_panel_name("references"), Some(Panel::References));
    assert_eq!(parse_panel_name("problems"), Some(Panel::Problems));
    assert_eq!(parse_panel_name("Problems"), Some(Panel::Problems));
    assert_eq!(parse_panel_name("design"), Some(Panel::Design));
    assert_eq!(parse_panel_name("Notes"), Some(Panel::Notes));
    assert_eq!(parse_panel_name("notes"), Some(Panel::Notes));

    assert_eq!(parse_panel_name(""), None);
    assert_eq!(parse_panel_name("   "), None);
    assert_eq!(parse_panel_name("nonexistent_panel"), None);
}

#[test]
fn panel_shown_produces_success_answer() {
    let (res, outcome) = panel_shown(Panel::Inspector);
    assert_eq!(outcome, "applied");
    assert!(!res.is_error);
    let data = res.data.unwrap();
    assert_eq!(data["panel"], json!("inspector"));
    assert_eq!(data["label"], json!("Object Inspector"));
    assert_eq!(data["status"], json!("ok"));
}

#[test]
fn valid_panel_names_contains_primary_rail_and_dock_names() {
    assert!(VALID_PANEL_NAMES.contains(&"Explorer"));
    assert!(VALID_PANEL_NAMES.contains(&"Inspector"));
    assert!(VALID_PANEL_NAMES.contains(&"Palette"));
    assert!(VALID_PANEL_NAMES.contains(&"Packages"));
    assert!(VALID_PANEL_NAMES.contains(&"Debug"));
}

#[test]
fn drive_parses_each_tool_and_refuses_the_unknown() {
    use super::{Drive, done, drive};
    let known = |id: &str| id == "tools.options";
    let code = |a: crate::run_tool::Answer| a.0.data.unwrap()["code"].clone();

    assert!(drive("designer.list_components", &json!({}), None, known).is_none());
    assert_eq!(
        drive(
            "ide.run_action",
            &json!({ "id": "tools.options" }),
            None,
            known
        )
        .and_then(Result::ok),
        Some(Drive::RunAction("tools.options".into()))
    );
    let unknown = drive("ide.run_action", &json!({ "id": "nope" }), None, known);
    assert_eq!(code(unknown.unwrap().unwrap_err()), json!("unknown-action"));
    let missing = drive("ide.run_action", &json!({}), None, known);
    assert_eq!(code(missing.unwrap().unwrap_err()), json!("invalid-params"));
    assert_eq!(
        drive(
            "view.show_panel",
            &json!({ "name": "inspector" }),
            None,
            known
        )
        .and_then(Result::ok),
        Some(Drive::ShowPanel(Panel::Inspector))
    );
    let bad = drive("view.show_panel", &json!({ "name": "nope" }), None, known);
    assert_eq!(code(bad.unwrap().unwrap_err()), json!("unknown-panel"));
    let no_doc = drive("designer.select", &json!({ "id": "Button1" }), None, known);
    assert_eq!(code(no_doc.unwrap().unwrap_err()), json!("no-form"));

    let (ran, outcome) = done(&Drive::RunAction("tools.options".into()), None);
    assert_eq!(
        (outcome, ran.data.unwrap()["action"].clone()),
        ("applied", json!("tools.options"))
    );
}

#[test]
fn form_check_and_view_reads_return_parseable_json_content() {
    let check_payload = json!({
        "summary": "1 error · 1 warning",
        "findings": [
            {
                "number": 1,
                "severity": "error",
                "rule": "overlap",
                "controls": ["button1", "edit1"],
                "property": "rect",
                "text": "button1 overlaps edit1",
                "fix": "Move button1 clear of edit1"
            }
        ]
    });
    let res = view_read_result("form.check", check_payload).expect("form.check handled");
    assert!(!res.is_error);
    let parsed = content_json(&res);
    assert_eq!(parsed["summary"], json!("1 error · 1 warning"));
    let finding = &parsed["findings"][0];
    assert_eq!(finding["number"], json!(1));
    assert_eq!(finding["severity"], json!("error"));
    assert_eq!(finding["rule"], json!("overlap"));
    assert_eq!(finding["controls"], json!(["button1", "edit1"]));
    assert_eq!(finding["property"], json!("rect"));
    assert_eq!(finding["text"], json!("button1 overlaps edit1"));
    assert_eq!(finding["fix"], json!("Move button1 clear of edit1"));

    for tool in [
        "editor.get_completion",
        "editor.get_choices",
        "view.get_inspector",
        "editor.get_rename",
        "editor.get_references",
        "editor.get_hover",
        "view.get_dialog",
        "view.get_status_bar",
        "view.get_problems",
        "view.get_history",
        "view.get_designer",
        "view.get_welcome",
        "view.get_explorer",
        "view.get_notes",
        "view.get_tests",
        "view.sizes",
        "strings.list",
        "view.get_rail",
        "view.get_toolbox",
        "view.get_chat",
        "view.get_extension_views",
        "editor.get_line_marks",
        "editor.get_semantic_tokens",
        "editor.get_code_lenses",
        "editor.get_code_actions",
        "editor.get_signature_help",
        "editor.get_decorations",
    ] {
        let sample = json!({ "tool": tool, "ok": true });
        let res = view_read_result(tool, sample.clone())
            .unwrap_or_else(|| panic!("{tool} must be handled"));
        assert_eq!(
            content_json(&res),
            sample,
            "{tool} must return JSON content"
        );
    }

    // Write tool view.set_toolbox_filter keeps its prose content
    let filtered = view_read_result("view.set_toolbox_filter", json!({ "empty_state": null }))
        .expect("handled");
    assert_eq!(
        filtered.content[0],
        ToolContent::Text {
            text: "Filtered.".to_string()
        }
    );

    // view.get_open_menu returns JSON content
    let menu = open_menu_result(
        Some("File".to_string()),
        Some(0),
        &[],
        None,
        json!({ "panel": [0, 0, 120, 200] }),
        Some("hint".to_string()),
    );
    let menu_parsed = content_json(&menu);
    assert_eq!(menu_parsed["open"], json!(true));
    assert_eq!(menu_parsed["menu"], json!("File"));
    assert_eq!(menu_parsed["hint"], json!("hint"));

    // view.show_panel returns JSON content
    let (shown, _) = panel_shown(Panel::Inspector);
    let shown_parsed = content_json(&shown);
    assert_eq!(shown_parsed["panel"], json!("inspector"));
    assert_eq!(shown_parsed["label"], json!("Object Inspector"));
}

#[test]
fn terminal_send_with_no_shell_is_refused_with_its_why() {
    let answer = json!({ "sent": false, "error": "no shell is open: terminal.new opens one" });
    let res = view_read_result("terminal.send", answer).expect("terminal.send is a view tool");
    assert!(
        res.is_error,
        "nothing was typed, so it must not answer success"
    );
    let ToolContent::Text { text } = &res.content[0] else {
        panic!("expected text content");
    };
    assert!(
        text.contains("terminal.new opens one"),
        "the why reaches the agent: {text}"
    );
}

#[test]
fn terminal_send_that_typed_is_still_success() {
    let res = view_read_result("terminal.send", json!({ "sent": true, "to": "pwsh" }))
        .expect("terminal.send is a view tool");
    assert!(!res.is_error);
}
