//! The picture of the program's own window on macOS (#564).
//!
//! The system draws one window by its number, also when another is over it. A
//! program needs no permission for a window of its own; `ScreenCaptureKit`,
//! the newer way, asks the person for one even then.

use crate::{Capture, crop_bgra};
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSWindow};
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGDataProvider, CGImage};
use std::ptr::NonNull;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C-unwind" {
    fn CGWindowListCreateImage(
        bounds: CGRect,
        list: u32,
        window: u32,
        image: u32,
    ) -> Option<NonNull<CGImage>>;
}

/// `kCGWindowListOptionIncludingWindow`: that window, and no other.
const THAT_WINDOW: u32 = 1 << 3;
/// `kCGWindowImageBoundsIgnoreFraming`: without the shadow around it.
const NO_SHADOW: u32 = 1;
/// `CGRectNull`: as large as the window itself.
const ITS_SIZE: CGRect = CGRect {
    origin: CGPoint {
        x: f64::INFINITY,
        y: f64::INFINITY,
    },
    size: CGSize {
        width: 0.0,
        height: 0.0,
    },
};

/// Captures `region` of the largest window of this program, or all of it.
///
/// `None` outside the main thread, which alone may ask for the windows, when
/// none is visible, or when the picture has not the usual 32 bits.
pub(crate) fn capture(region: Option<[i32; 4]>) -> Option<Capture> {
    let windows = NSApplication::sharedApplication(MainThreadMarker::new()?).windows();
    let area = |window: &NSWindow| {
        let size = window.frame().size;
        size.width * size.height
    };
    let largest = windows
        .iter()
        .filter(|window| window.isVisible())
        .max_by(|a, b| area(a).total_cmp(&area(b)))?;
    let number = u32::try_from(largest.windowNumber()).ok()?;
    // SAFETY: a plain call that takes numbers. Its answer is an image that is
    // ours to release, which `CFRetained` does.
    let image = unsafe {
        CFRetained::from_raw(CGWindowListCreateImage(
            ITS_SIZE,
            THAT_WINDOW,
            number,
            NO_SHADOW,
        )?)
    };
    if CGImage::bits_per_pixel(Some(&image)) != 32 {
        return None;
    }
    let (width, height) = (CGImage::width(Some(&image)), CGImage::height(Some(&image)));
    let line = CGImage::bytes_per_row(Some(&image));
    let provider = CGImage::data_provider(Some(&image))?;
    let bytes = CGDataProvider::data(Some(&provider))?.to_vec();
    // A line of the picture may be longer than its pixels.
    let mut bgra = Vec::with_capacity(width * height * 4);
    for row in 0..height {
        bgra.extend_from_slice(bytes.get(row * line..row * line + width * 4)?);
    }
    let (across, down) = (u32::try_from(width).ok()?, u32::try_from(height).ok()?);
    let all = [
        0,
        0,
        i32::try_from(width).ok()?,
        i32::try_from(height).ok()?,
    ];
    crop_bgra(&bgra, across, down, region.unwrap_or(all))
}
