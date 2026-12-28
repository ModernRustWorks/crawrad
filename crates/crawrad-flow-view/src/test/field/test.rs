use crate::{FieldPicture, FieldPiece, FlowRect, Grab, PieceLook, dragged};

const PIECE: FlowRect = FlowRect {
    x: 13.0,
    y: 27.0,
    w: 40.0,
    h: 30.0,
};

fn at(name: &str, rect: FlowRect) -> FieldPiece {
    let look = PieceLook::Box {
        color: "#ffffff".to_string(),
    };
    FieldPiece {
        name: name.to_string(),
        rect,
        look,
        collides: false,
    }
}

#[test]
fn the_piece_in_front_is_the_one_that_is_picked() {
    let mut field = FieldPicture {
        pieces: vec![at("behind", PIECE), at("front", PIECE)],
        ..FieldPicture::default()
    };
    assert_eq!(field.piece_at(20.0, 30.0), Some(1));
    assert_eq!(field.piece_at(500.0, 30.0), None);
    assert_eq!(field.selected_rect(), None);
    field.selected = Some(0);
    assert_eq!(field.selected_rect(), Some(PIECE));
    field.selected = Some(9);
    assert_eq!(field.selected_rect(), None);
}

#[test]
fn moving_a_piece_puts_its_corner_on_the_grid_and_keeps_its_size() {
    let moved = dragged(PIECE, Grab::Whole, (10.0, -30.0), 10.0);
    assert_eq!(
        moved,
        FlowRect {
            x: 20.0,
            y: 0.0,
            ..PIECE
        }
    );
    let along = dragged(PIECE, Grab::Whole, (10.0, 0.0), 10.0);
    assert_eq!(along, FlowRect { x: 20.0, ..PIECE });
    let free = dragged(PIECE, Grab::Whole, (1.4, 1.6), 0.0);
    assert_eq!(
        free,
        FlowRect {
            x: 14.0,
            y: 29.0,
            ..PIECE
        }
    );
}

#[test]
fn each_handle_moves_only_its_own_edges() {
    let (left, right) = (PIECE.x, PIECE.x + PIECE.w);
    let (top, bottom) = (PIECE.y, PIECE.y + PIECE.h);
    for handle in 0..8 {
        let r = dragged(PIECE, Grab::Handle(handle), (8.0, 6.0), 0.0);
        let west = matches!(handle, 0 | 6 | 7);
        let east = matches!(handle, 2..=4);
        let north = matches!(handle, 0..=2);
        let south = matches!(handle, 4..=6);
        assert_eq!(r.x != left, west, "{handle}: left");
        assert_eq!(r.x + r.w != right, east, "{handle}: right");
        assert_eq!(r.y != top, north, "{handle}: top");
        assert_eq!(r.y + r.h != bottom, south, "{handle}: bottom");
    }
}

#[test]
fn a_piece_is_never_turned_inside_out() {
    for handle in 0..8 {
        for by in [(-900.0, -900.0), (900.0, 900.0)] {
            let r = dragged(PIECE, Grab::Handle(handle), by, 10.0);
            assert!(r.w >= 4.0 && r.h >= 4.0, "{handle}: {r:?}");
        }
    }
}
