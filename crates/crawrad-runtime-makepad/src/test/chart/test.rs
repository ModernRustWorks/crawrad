use super::*;
use crawrad_runtime::chart::Round;

const INK: [u8; 4] = [10, 20, 30, 255];

#[test]
fn a_column_rounded_at_the_top_is_square_at_its_foot() {
    let column = Mark::Rect {
        x: 10.0,
        y: 20.0,
        w: 24.0,
        h: 100.0,
        radius: 4.0,
        round: Round::Top,
        color: INK,
        edge: None,
    };
    let shapes = commands(&column);
    assert_eq!(shapes.len(), 2);
    let (whole, _) = shapes[0].bounds().expect("a shape");
    let (square, _) = shapes[1].bounds().expect("a shape");
    assert_eq!((whole.pos.y, whole.size.y), (20.0, 100.0));
    assert_eq!((square.pos.y, square.size.y), (24.0, 96.0));
}

#[test]
fn a_mark_grows_with_the_scale_and_keeps_its_angles() {
    let slice = Mark::Slice {
        x: 10.0,
        y: 20.0,
        r: 30.0,
        hole: 15.0,
        from: 1.0,
        to: 2.0,
        color: INK,
    };
    let Mark::Slice {
        x,
        r,
        hole,
        from,
        to,
        ..
    } = slice.scaled(2.0)
    else {
        panic!("still a slice");
    };
    assert_eq!((x, r, hole, from, to), (20.0, 60.0, 30.0, 1.0, 2.0));
}
