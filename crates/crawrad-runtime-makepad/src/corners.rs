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

        // A box of `size` with its outline, `line` wide, inside the edge. An outline
        // seen through shows the fill, not what is behind the box
        fn boxed(at: vec2, size: vec2, radius: float, line: float, fill: vec4, edge: vec4) -> vec4 {
            let paint = Pal::premul(fill);
            let shape = CrawradCorners::cover(at, size, radius);
            if line < 0.01 {
                return paint * shape;
            }
            let in_by = vec2(line, line);
            let inside = CrawradCorners::cover(at - in_by, size - in_by * 2.0, max(radius - line, 0.0));
            return mix(Pal::premul(edge) + paint * (1.0 - edge.w), paint, inside) * shape;
        }
    }
}
