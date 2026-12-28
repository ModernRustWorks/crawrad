//! An argument the tool does not take is refused before anything is done.

use serde_json::json;

use super::refusal;
use crate::guardrails::{State, prepare_tools_call};

fn state() -> State {
    State {
        modal_open: false,
        build_running: false,
        has_selection: true,
    }
}

#[test]
fn a_position_under_another_name_is_refused_with_the_right_ones() {
    let args = json!({ "class": "Button", "rect": { "left": 40 } });
    let why = refusal("designer.add_component", &args).expect("refused");
    assert!(why.contains("does not take 'rect'"), "{why}");
    for name in ["class", "x", "y", "w", "h"] {
        assert!(why.contains(name), "{why}");
    }
}

#[test]
fn what_the_catalogue_declares_is_taken() {
    let args = json!({ "class": "Button", "x": 40, "y": 72, "w": 140, "h": 34 });
    assert_eq!(refusal("designer.add_component", &args), None);
    assert_eq!(refusal("designer.add_component", &json!(null)), None);
}

#[test]
fn a_tool_with_no_arguments_says_so() {
    let why = refusal("project.info", &json!({ "deep": true })).expect("refused");
    assert!(why.contains("It takes none"), "{why}");
}

#[test]
fn a_tool_out_of_the_catalogue_is_not_judged_here() {
    assert_eq!(refusal("somebody.else", &json!({ "any": 1 })), None);
}

#[test]
fn every_call_goes_through_it() {
    let call = json!({ "name": "view.set_toolbox_filter", "arguments": { "filter": "Edit" } });
    let refused = prepare_tools_call(&call, &[], state(), false, false).expect_err("refused");
    assert_eq!(refused.0, "view.set_toolbox_filter");
    assert_eq!(refused.3, "rejected");
}

#[test]
fn the_name_of_an_action_run_by_the_wrapper_is_not_an_argument_of_it() {
    let call = json!({ "name": "action.execute", "arguments": { "name": "project.info" } });
    assert!(prepare_tools_call(&call, &[], state(), false, false).is_ok());
}
