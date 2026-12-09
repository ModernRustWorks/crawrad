//! What the head shows when the branch name is longer than the row.

use super::{BRANCH_ROOM, branch_shown};

#[test]
fn a_short_branch_name_is_shown_whole() {
    assert_eq!(branch_shown("main"), "main");
    let exact = "x".repeat(BRANCH_ROOM);
    assert_eq!(branch_shown(&exact), exact, "the last name that fits");
}

#[test]
fn a_long_branch_name_is_cut_at_the_front_and_says_so() {
    // The head is one row: the name, the remote control and Refresh. A
    // name that asks for all the room pushed Refresh off the panel --
    // measured on the running IDE with this very branch.
    let long = "feat/the-panel-publishes-a-branch";
    let shown = branch_shown(long);
    assert_eq!(shown.chars().count(), BRANCH_ROOM, "it did not fit the row");
    assert!(shown.starts_with('…'), "it was cut without saying so");
    // The END is what tells two branches apart, so the END is what stays.
    assert!(
        long.ends_with(shown.trim_start_matches('…')),
        "it cut the part that tells branches apart: {shown}"
    );
}

#[test]
fn a_name_of_other_characters_is_cut_between_them() {
    // Bytes would panic in the middle of one of these.
    let long = "ação/".repeat(10);
    let shown = branch_shown(&long);
    assert_eq!(shown.chars().count(), BRANCH_ROOM);
}

/// **A row is two columns, and the marks' one is not a number** (#153).
///
/// The owner's rule, 09/12/2026: one column for the text, one for the
/// marks, and the marks always in the same place. Before it the row was a
/// single line of boxes, so the two buttons sat wherever the name and the
/// folder happened to end — a different `x` on every row, and on a long one
/// the `+` pushed past the edge and vanished.
///
/// `Fit` and not a width: the first attempt WAS a number, 74, and it fitted
/// the file rows and cut the heading's `+` in half, because a heading
/// carries a count beside the two buttons. A number has to be guessed for
/// the widest case, and the guess is wrong the first time somebody adds a
/// mark.
///
/// Read as source, because what broke is a SHAPE: the layout itself has no
/// value to assert at run time, and the eye is what found it.
#[test]
fn the_row_keeps_its_two_columns_and_the_marks_are_not_a_number() {
    let dsl = include_str!("../../source_control_view.rs");
    let row = dsl
        .split_once("ScRow = <View>")
        .map(|(_, rest)| rest.chars().take(6000).collect::<String>())
        .expect("the row template");

    assert!(
        row.contains("words = <View>") && row.contains("marks = <View>"),
        "the row stopped being two columns"
    );
    let marks = row
        .split_once("marks = <View>")
        .map(|(_, rest)| rest.chars().take(120).collect::<String>())
        .unwrap_or_default();
    assert!(
        marks.contains("width: Fit"),
        "the marks' column went back to a guessed width: `{marks}`"
    );
    let words = row
        .split_once("words = <View>")
        .map(|(_, rest)| rest.chars().take(400).collect::<String>())
        .unwrap_or_default();
    assert!(
        words.contains("width: Fill") && words.contains("clip_x: true"),
        "the text column stopped taking what is left and cutting the rest"
    );
}
