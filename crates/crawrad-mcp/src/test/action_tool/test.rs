use crate::action_tool::{StateSnapshot, format_action_result};

fn snapshot(dialog_open: bool) -> StateSnapshot {
    let mut s = StateSnapshot::capture(None, "code", false);
    s.dialog_open = dialog_open;
    s
}

/// An action that opens a dialog has asked a question: "no change" sent an
/// agent on to commands the open dialog then refused (#411).
#[test]
fn an_action_that_opens_a_dialog_says_so_and_how_to_answer_it() {
    let r = format_action_result("explorer.new_folder", &snapshot(false), &snapshot(true));
    let text = format!("{r:?}");
    assert!(text.contains("opened a dialog"), "{text}");
    assert!(text.contains("dialog.set_field"), "{text}");
    assert!(text.contains("dialog.press"), "{text}");
    assert!(text.contains("dialog_opened"), "{text}");
}

#[test]
fn an_action_that_changes_nothing_still_says_nothing_changed() {
    let r = format_action_result("view.zoom_reset", &snapshot(false), &snapshot(false));
    assert!(format!("{r:?}").contains("no document or state change"));
    // A dialog that was already open is not news.
    let r = format_action_result("dialog.set_field", &snapshot(true), &snapshot(true));
    assert!(!format!("{r:?}").contains("opened a dialog"));
}
