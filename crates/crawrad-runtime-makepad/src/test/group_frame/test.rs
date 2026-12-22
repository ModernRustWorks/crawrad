//! The GroupBox's outline: closed without a caption, with a gap under one.

use super::*;

#[test]
fn without_a_caption_the_frame_is_closed() {
    let all = lines(dvec2(200.0, 100.0), None);
    assert_eq!(all.len(), 4);
    let top = all[3];
    assert_eq!((top.pos, top.size), (dvec2(0.0, 0.0), dvec2(200.0, 1.0)));
}

#[test]
fn the_caption_sits_in_a_gap_of_the_top_line() {
    let all = lines(dvec2(200.0, 100.0), Some(dvec2(60.0, 14.0)));
    let (before, after) = (all[3], all[4]);
    assert_eq!((before.pos.y, after.pos.y), (7.0, 7.0));
    assert_eq!(before.pos.x + before.size.x, 4.0);
    assert_eq!(after.pos.x, 72.0);
    assert_eq!(after.pos.x + after.size.x, 200.0);
}

#[test]
fn a_caption_wider_than_the_box_draws_no_line_past_it() {
    let all = lines(dvec2(50.0, 40.0), Some(dvec2(300.0, 14.0)));
    for line in &all {
        assert!(line.size.x >= 0.0 && line.pos.x + line.size.x <= 50.0);
    }
    assert_eq!(all[4].size.x, 0.0);
}
