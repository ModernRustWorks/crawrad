//! A flat SpeedButton has no face and no frame until it is pressed or pointed at.

use super::*;

#[test]
fn a_flat_button_shows_nothing_at_rest_and_its_frame_when_down() {
    let (face, hover, frame) = colours(false, true);
    assert_eq!((face.w, frame.w), (0.0, 0.0));
    assert_eq!(hover, HOVER);
    assert_eq!(colours(true, true), (DOWN, DOWN_HOVER, FRAME));
}

#[test]
fn a_raised_button_looks_like_every_other_button() {
    let (face, _, frame) = colours(false, false);
    let near = |a: Vec4, b: [f32; 4]| {
        [a.x, a.y, a.z, a.w]
            .iter()
            .zip(b)
            .all(|(x, y)| (x - y).abs() < 0.002)
    };
    assert!(near(face, crate::components::comum::MAKEPAD_WIDGET));
    assert!(near(frame, crate::components::comum::MAKEPAD_BORDER));
}
