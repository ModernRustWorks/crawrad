use super::{PIECE_FIELDS, said_as, value_of};
use crawrad_flow_view::{FieldPiece, FlowRect, PieceLook};

#[test]
fn a_collision_is_shown_as_it_is_written() {
    assert_eq!(said_as("OnCollide player\u{00d7}coin"), "player hits coin");
    assert_eq!(said_as("OnKey Left"), "OnKey Left");
}

#[test]
fn every_field_of_a_piece_says_its_value() {
    let rect = FlowRect {
        x: 1.5,
        y: 2.0,
        w: 30.0,
        h: 40.0,
    };
    let look = PieceLook::Text {
        text: "Hello".to_string(),
        size: 24.0,
        color: "#ffffff".to_string(),
    };
    let piece = FieldPiece {
        name: "title".to_string(),
        rect,
        look,
        collides: false,
    };
    let said: Vec<String> = PIECE_FIELDS
        .iter()
        .map(|(what, _)| value_of(&piece, what))
        .collect();
    let expected = ["title", "1.5", "2", "30", "40", "#ffffff", "Hello", "24"];
    assert_eq!(said, expected);
}
