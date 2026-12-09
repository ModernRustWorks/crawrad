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
