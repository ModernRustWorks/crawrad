//! Which title of a lens row a click means.

use super::*;

const ROW: &str = "Accept Current Change | Accept Incoming Change | Accept Both Changes";

#[test]
fn each_title_answers_for_its_own_characters() {
    assert_eq!(segment_at(ROW, 0), 0);
    assert_eq!(segment_at(ROW, 20), 0, "the last letter of the first title");
    let second = ROW.find("Accept Incoming").expect("there");
    assert_eq!(segment_at(ROW, second), 1);
    let third = ROW.find("Accept Both").expect("there");
    assert_eq!(segment_at(ROW, third + 3), 2);
    assert_eq!(segment_at(ROW, 500), 2, "past the end is the last title");
}

#[test]
fn a_row_with_one_title_is_always_that_title() {
    assert_eq!(segment_at("6 references", 0), 0);
    assert_eq!(segment_at("6 references", 40), 0);
}
