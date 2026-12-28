use super::*;

#[test]
fn far_is_higher_and_smaller_than_near() {
    let eye = Eye {
        z: 0.0,
        x: 0.0,
        y: 1_000.0,
    };
    let (near, far) = (eye.see(300.0, 1.0), eye.see(9_000.0, 1.0));
    assert!(near.y > far.y && far.y > HORIZON - 40.0);
    assert!(near.scale > far.scale);
}

#[test]
fn the_heading_is_the_sum_of_the_bends() {
    let (from, step) = (30_000.0, 10.0);
    let mut sum = heading(from);
    for piece in 0..500 {
        sum += TURN * bend(from + (f64::from(piece) + 0.5) * step) * step;
    }
    assert!((sum - heading(from + 5_000.0)).abs() < 1e-6);
}

#[test]
fn the_pieces_cover_the_road_with_no_hole() {
    let eye = Eye::behind(12_345.0, 0.2);
    let pieces = eye.pieces();
    assert!(
        pieces
            .windows(2)
            .all(|two| (two[1].1 - two[0].0).abs() < 1e-6)
    );
    assert!((pieces[pieces.len() - 1].0 - eye.z - NEAREST).abs() < 1e-6);
    assert!(pieces.len() < 140, "{}", pieces.len());
}

#[test]
fn the_start_is_straight_and_then_it_bends_to_both_sides() {
    assert!(bend(0.0).abs() < 1e-9);
    let some = |far: fn(f64) -> bool| (0..100).any(|part| far(bend(f64::from(part) * 5_000.0)));
    assert!(some(|bend| bend > 0.3) && some(|bend| bend < -0.3));
}
