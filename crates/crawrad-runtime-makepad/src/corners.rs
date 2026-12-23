//! **How much of a pixel a rounded box covers.**
//!
//! `Sdf2d` fades a shape INWARD from its edge: the outermost pixel of a box
//! that ends exactly on the pixel grid comes out at about a third of its
//! colour, so a line of 1 px is hardly there. Here a pixel is as covered as the
//! box covers it, and a box on the grid is solid up to its edge.

use makepad_widgets::*;

live_design! {
    link widgets;
    use link::shaders::*;

    pub CrawradCorners = {
        // `at` is the point from the top left corner of a box of `size`
        fn cover(at: vec2, size: vec2, radius: float) -> float {
            let half = size * 0.5;
            let r = min(radius, min(half.x, half.y));
            let q = abs(at - half) - half + vec2(r, r);
            let away = length(max(q, vec2(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - r;
            // `antialias` is 1 over the pixel's diagonal
            return clamp(0.5 - away * Sdf2d::antialias(at) * 1.41421356, 0.0, 1.0);
        }
    }
}
