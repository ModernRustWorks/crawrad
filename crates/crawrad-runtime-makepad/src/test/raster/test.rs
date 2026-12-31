//! Where the picture of a path falls on the pixels, without a window.

use crate::paint::Command;
use crate::raster::{paths_together, place_of, texels};
use crawrad_runtime::painting::{Canvas, PaintCommand, Path2d};
use makepad_widgets::dvec2;

fn path() -> Command {
    let mut canvas = Canvas::new(10.0, 10.0);
    canvas.fill_path(&Path2d::polygon(&[(0.0, 0.0), (9.0, 0.0), (0.0, 9.0)]));
    match canvas.commands() {
        [PaintCommand::Path(drawing)] => Command::Path(drawing.clone()),
        other => panic!("one path: {other:?}"),
    }
}

#[test]
fn a_box_between_two_pixels_keeps_the_part_that_is_left() {
    let (place, pixel) = place_of(dvec2(10.25, 3.0), dvec2(100.0, 50.0), 2.0);
    assert_eq!(pixel, dvec2(20.0, 6.0));
    assert_eq!(place.corner, (0.5, 0.0));
    assert_eq!((place.size, place.scale), ((100.0, 50.0), 2.0));
    // Left of the screen, as in a scrolled box
    let (place, pixel) = place_of(dvec2(-0.25, 0.0), dvec2(1.0, 1.0), 1.0);
    assert_eq!((pixel.x, place.corner.0), (-1.0, 0.75));
}

#[test]
fn a_pixel_keeps_its_colours_on_the_way_to_the_screen() {
    assert_eq!(texels(&[0x11, 0x22, 0x33, 0x44]), [0x44_11_22_33]);
    assert!(texels(&[]).is_empty());
    assert!(texels(&[1, 2, 3]).is_empty(), "half a pixel is none");
}

#[test]
fn only_paths_that_follow_one_another_share_a_picture() {
    let text = Command::text("over", 0.0, 0.0, [0; 4], 12.0);
    let commands = [path(), path(), text, path()];
    assert_eq!(paths_together(&commands), 2);
    assert_eq!(paths_together(&commands[2..]), 0);
    assert_eq!(paths_together(&[]), 0);
}
