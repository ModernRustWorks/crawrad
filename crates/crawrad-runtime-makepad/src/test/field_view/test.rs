use crawrad_flow_view::{FieldPicture, FieldPiece, FlowRect, PieceLook};
use makepad_widgets::{Rect, dvec2};

use crate::field_view::{entities, handle_at, handles};
use crate::game::{Look, parse_hex_color};

#[test]
fn every_handle_is_found_where_it_is_drawn() {
    let piece = Rect {
        pos: dvec2(200.0, 100.0),
        size: dvec2(80.0, 60.0),
    };
    for (i, at) in handles(piece).into_iter().enumerate() {
        assert_eq!(handle_at(piece, at), Some(i));
    }
    assert_eq!(handle_at(piece, piece.pos + piece.size * 0.5), None);
}

#[test]
fn the_pieces_are_drawn_as_the_entities_of_the_game() {
    let color = "#ff8a3d".to_string();
    let rect = FlowRect {
        x: 1.0,
        y: 2.0,
        w: 3.0,
        h: 4.0,
    };
    let piece = |look| FieldPiece {
        name: "p".to_string(),
        rect,
        look,
        collides: false,
    };
    let text = PieceLook::Text {
        text: "Go".to_string(),
        size: 20.0,
        color: color.clone(),
    };
    let picture = FieldPicture {
        pieces: vec![
            piece(PieceLook::Box {
                color: color.clone(),
            }),
            piece(text),
        ],
        ..FieldPicture::default()
    };
    let drawn = entities(&picture);
    let color = parse_hex_color(&color);
    assert_eq!(drawn[0].look, Look::Box(color));
    assert_eq!(
        drawn[1].look,
        Look::Text {
            text: "Go".to_string(),
            size: 20.0,
            color
        }
    );
    assert_eq!(
        (drawn[0].x, drawn[0].y, drawn[0].w, drawn[0].h),
        (1.0, 2.0, 3.0, 4.0)
    );
}
