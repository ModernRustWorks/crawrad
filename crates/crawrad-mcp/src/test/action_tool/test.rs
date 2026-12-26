use crate::action_tool::{StateSnapshot, answered, format_action_result};

fn snapshot(dialog_open: bool) -> StateSnapshot {
    StateSnapshot::capture(None, "code", false, dialog_open)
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

/// "No change" was the answer to an action that opened a file, and to one that failed:
/// neither shows in the state of the form, and both are said in the status bar.
#[test]
fn what_the_ide_says_in_its_status_bar_is_part_of_the_answer() {
    let after = snapshot(false).saying(Some("Opened form_main.crawform"));
    let r = format!(
        "{:?}",
        format_action_result("file.open_form", &snapshot(false), &after)
    );
    assert!(r.contains("The IDE says: Opened form_main.crawform"), "{r}");
    assert!(!r.contains("no document or state change"), "{r}");
}

/// `ide.run_action` said "executed" of an action the IDE had refused.
#[test]
fn an_action_the_ide_refused_is_an_error_with_its_why() {
    let still = snapshot(false);
    let why = Err("refused: `mni_open` is not an item of `menu1`".to_string());
    let (answer, outcome) = answered("menu.set_items", why, &still, &still);
    assert!(answer.is_error && outcome == "error");
    assert!(format!("{answer:?}").contains("is not an item of"));
    let (answer, outcome) = answered("menu.set_items", Ok(()), &still, &still);
    assert!(!answer.is_error && outcome == "applied");
}
