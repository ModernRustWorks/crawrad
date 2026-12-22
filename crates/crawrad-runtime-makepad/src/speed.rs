//! **A SpeedButton's down and flat looks**.
//!
//! The generated SpeedButton states its three colours in the DSL (up,
//! hover, pressed), so this knows what to put back: down shows the pressed
//! colour at rest, flat leaves the rest colour transparent (the frame shows
//! only under the pointer).

use crawrad_note::note;
use makepad_widgets::*;

#[note("speed-up")]
pub const UP: Vec4 = Vec4 {
    x: 0.188,
    y: 0.200,
    z: 0.212,
    w: 1.0,
};
pub const HOVER: Vec4 = Vec4 {
    x: 0.227,
    y: 0.243,
    z: 0.255,
    w: 1.0,
};
pub const DOWN: Vec4 = Vec4 {
    x: 0.180,
    y: 0.278,
    z: 0.478,
    w: 1.0,
};
pub const DOWN_HOVER: Vec4 = Vec4 {
    x: 0.220,
    y: 0.345,
    z: 0.588,
    w: 1.0,
};
/// The frame's grey, the outline of every other control; it reads on both themes.
const FRAME: Vec4 = Vec4 {
    x: 0.486,
    y: 0.506,
    z: 0.529,
    w: 1.0,
};
const NONE: Vec4 = Vec4 {
    x: 0.0,
    y: 0.0,
    z: 0.0,
    w: 0.0,
};

#[note("speed-look")]
pub fn look(cx: &mut Cx, widget: &WidgetRef, down: bool, flat: bool) {
    let (rest, hover, frame) = colours(down, flat);
    // a clicked button keeps the focus, and the shader mixes the focus colour
    // in: it is the rest colour here, or a pressed button looks up
    widget.apply_over(
        cx,
        live! { draw_bg: {
            color: (rest), color_hover: (hover), color_focus: (rest),
            border_color_1: (frame), border_color_2: (frame),
            border_color_1_focus: (frame), border_color_2_focus: (frame)
        } },
    );
}

/// The face at rest, the face under the pointer, and the frame at rest.
fn colours(down: bool, flat: bool) -> (Vec4, Vec4, Vec4) {
    if down {
        (DOWN, DOWN_HOVER, FRAME)
    } else if flat {
        (NONE, HOVER, NONE)
    } else {
        (UP, HOVER, FRAME)
    }
}

#[cfg(test)]
#[path = "test/speed/test.rs"]
mod tests;
