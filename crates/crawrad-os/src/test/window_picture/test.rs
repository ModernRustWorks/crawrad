//! Tests for the picture of the program's own window on Linux.

use super::*;
use x11rb::protocol::xproto::{CreateWindowAux, EventMask};
use x11rb::wrapper::ConnectionExt as _;

/// **The picture is of our largest window, with its own colours** (#564).
#[test]
fn the_largest_window_of_this_program_is_the_one_in_the_picture() {
    let Ok((server, screen)) = x11rb::connect(None) else {
        eprintln!("SKIPPED: this Linux has no desktop");
        return;
    };
    assert!(capture(None).is_none(), "no window is open yet");

    let screen = &server.setup().roots[screen];
    let open = |width: u16, height: u16, colour: u32| {
        let window = server.generate_id().expect("an id");
        let looks = CreateWindowAux::new()
            .background_pixel(colour)
            .override_redirect(1)
            .event_mask(EventMask::EXPOSURE);
        server
            .create_window(
                screen.root_depth,
                window,
                screen.root,
                20,
                20,
                width,
                height,
                0,
                WindowClass::INPUT_OUTPUT,
                screen.root_visual,
                &looks,
            )
            .expect("a window");
        server.map_window(window).expect("the window on the screen");
        server.sync().expect("the server's answer");
        server.wait_for_event().expect("the window was painted");
    };
    open(30, 20, 0x0000_ff00);
    open(120, 80, 0x00c8_640a);

    let all = capture(None).expect("the picture");
    assert_eq!((all.width, all.height), (120, 80));
    assert!(all.rgba.chunks(4).all(|p| p == [0xc8, 0x64, 0x0a, 255]));

    let part = capture(Some([100, 70, 50, 50])).expect("a part of it");
    assert_eq!((part.width, part.height), (20, 10));
}
