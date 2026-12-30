//! The picture of the program's own window on a Linux desktop (#564).
//!
//! The X server is asked for it, which is also the way under Wayland: Makepad
//! opens its windows through X11 there. On a desktop that composes windows,
//! which is every current one, the picture is whole even when another window
//! is over ours. One that is minimized has no picture.

use crate::{Capture, crop_bgra};
use x11rb::connection::Connection;
use x11rb::protocol::res::{ClientIdMask, ClientIdSpec, ConnectionExt as _};
use x11rb::protocol::xproto::{
    ConnectionExt as _, ImageFormat, ImageOrder, MapState, Window, WindowClass,
};

/// A window of this process, and its size in pixels.
struct Own {
    window: Window,
    width: u16,
    height: u16,
}

/// Captures `region` of the largest window of this process, or all of it.
///
/// `None` when there is no desktop, no visible window of ours, or a screen
/// whose pixels are not the usual 32 bits.
pub(crate) fn capture(region: Option<[i32; 4]>) -> Option<Capture> {
    let (server, screen) = x11rb::connect(None).ok()?;
    let own = largest_own(&server, server.setup().roots.get(screen)?.root)?;
    let picture = server
        .get_image(
            ImageFormat::Z_PIXMAP,
            own.window,
            0,
            0,
            own.width,
            own.height,
            u32::MAX,
        )
        .ok()?
        .reply()
        .ok()?;
    let setup = server.setup();
    let bits = setup
        .pixmap_formats
        .iter()
        .find(|format| format.depth == picture.depth)?
        .bits_per_pixel;
    if bits != 32 || setup.image_byte_order != ImageOrder::LSB_FIRST {
        return None;
    }
    let (width, height) = (u32::from(own.width), u32::from(own.height));
    let all = [0, 0, i32::from(own.width), i32::from(own.height)];
    crop_bgra(&picture.data, width, height, region.unwrap_or(all))
}

/// The largest visible window of this process that has no parent of its own.
fn largest_own(server: &impl Connection, root: Window) -> Option<Own> {
    let us = process_of(server, server.generate_id().ok()?)?;
    let mut left = vec![root];
    let mut best: Option<Own> = None;
    while let Some(parent) = left.pop() {
        // A window may close while it is looked at: that one is passed over.
        let Some(tree) = server.query_tree(parent).ok().and_then(|c| c.reply().ok()) else {
            continue;
        };
        for window in tree.children {
            if process_of(server, window) != Some(us) {
                left.push(window);
                continue;
            }
            let Some(own) = visible(server, window) else {
                continue;
            };
            let area = |own: &Own| u32::from(own.width) * u32::from(own.height);
            if best.as_ref().is_none_or(|best| area(&own) > area(best)) {
                best = Some(own);
            }
        }
    }
    best
}

/// The process behind a window or connection, as the X server numbers it.
///
/// Not `std::process::id()`: the server may run in another process space, as
/// it does in WSL and in a container, and there it knows us by another number.
fn process_of(server: &impl Connection, resource: Window) -> Option<u32> {
    let asked = ClientIdSpec {
        client: resource,
        mask: ClientIdMask::LOCAL_CLIENT_PID,
    };
    let reply = server.res_query_client_ids(&[asked]).ok()?.reply().ok()?;
    let id = reply.ids.first()?.value.first().copied()?;
    // Zero is how it says that it cannot see the process.
    (id != 0).then_some(id)
}

/// The window and its size, when it is on the screen and can be painted.
fn visible(server: &impl Connection, window: Window) -> Option<Own> {
    let looks = server.get_window_attributes(window).ok()?.reply().ok()?;
    if looks.map_state != MapState::VIEWABLE || looks.class != WindowClass::INPUT_OUTPUT {
        return None;
    }
    let place = server.get_geometry(window).ok()?.reply().ok()?;
    Some(Own {
        window,
        width: place.width,
        height: place.height,
    })
}

#[cfg(test)]
#[path = "../test/window_picture/test.rs"]
mod test;
