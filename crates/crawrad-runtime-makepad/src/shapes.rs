//! **The pen of the shapes**: rectangles, circles, lines, slices and fills.
//!
//! It is a file of its own because the paint box, the chart and the designer's canvas all
//! draw with it, and Makepad wants a pen registered before the ones that hold it.

use makepad_widgets::*;

use crate::paint::Command;

live_design! {
    link widgets;
    use link::theme::*;
    use makepad_draw::shader::std::*;

    pub DrawPaint = {{DrawPaint}} {
        // How much of a pixel is inside an edge so many points away, on the inner side
        fn covered(self, inside: float) -> float {
            let p = self.pos * self.rect_size;
            let point = length(vec2(length(dFdx(p)), length(dFdy(p)))) * 0.70710678;
            return clamp(inside / point + 0.5, 0.0, 1.0);
        }

        fn pixel(self) -> vec4 {
            let p = self.pos * self.rect_size;
            let half = self.rect_size * 0.5;
            let inside = 0.0;
            let whole = 0.0;
            if self.kind < 1.5 {
                // A rectangle, or a circle: one with corners as round as they can be
                let r = min(self.radius, min(half.x, half.y));
                if self.kind > 0.5 {
                    r = min(half.x, half.y);
                }
                let q = abs(p - half) - half + vec2(r, r);
                inside = r - min(max(q.x, q.y), 0.0) - length(max(q, vec2(0.0, 0.0)));
                whole = self.covered(inside);
                if r < 0.5 {
                    // The quad ends where the rectangle does: a line one point thin is whole
                    whole = 1.0;
                }
                let fill = vec4(self.fill.rgb * self.fill.a, self.fill.a);
                if self.width > 0.0 {
                    let edge = 1.0 - self.covered(inside - self.width);
                    let line = vec4(self.stroke.rgb * self.stroke.a, self.stroke.a) * edge;
                    fill = line + fill * (1.0 - line.a);
                }
                return fill * whole;
            }
            if self.kind > 3.5 {
                // What is between two lines, from one side of the quad to the other
                let one = mix(self.p0.x, self.p0.y, self.pos.x);
                let other = mix(self.p1.x, self.p1.y, self.pos.x);
                whole = self.covered(min(p.y - min(one, other), max(one, other) - p.y));
                return vec4(self.fill.rgb * self.fill.a, self.fill.a) * whole;
            }
            if self.kind > 2.5 {
                // A slice: between two circles and between two directions from their centre
                let from = p - half;
                let far = length(from);
                inside = min(self.radius - far, far - self.width);
                if self.width < 0.5 {
                    inside = self.radius - far;
                }
                if self.p1.x > 0.5 {
                    let after = self.join0.x * from.y - self.join0.y * from.x;
                    let before = from.x * self.join1.y - from.y * self.join1.x;
                    let between = min(after, before);
                    if self.p1.x > 1.5 {
                        between = max(after, before);
                    }
                    // One point of each: the background is seen between two slices
                    inside = min(inside, between - 1.0);
                }
                whole = self.covered(inside);
                return vec4(self.fill.rgb * self.fill.a, self.fill.a) * whole;
            }
            let along = self.p1 - self.p0;
            let part = clamp(dot(p - self.p0, along) / max(dot(along, along), 0.0001), 0.0, 1.0);
            let away = length(p - self.p0 - along * part);
            whole = self.covered(max(self.width, 1.0) * 0.5 - away);
            // Where two lines meet, each point belongs to one of them; what is on the very
            // border is of both, or a rounding could leave it to none
            if dot(p - self.p0, self.join0) < -0.01 {
                whole = 0.0;
            }
            if dot(self.join1, self.join1) > 0.0001 {
                if dot(p - self.p1, self.join1) > 0.01 {
                    whole = 0.0;
                }
            }
            return vec4(self.stroke.rgb * self.stroke.a, self.stroke.a) * whole;
        }
    }

    // A picture made for the very pixels it is drawn on: one sample each
    pub DrawRaster = {{DrawRaster}} {
        texture image: texture2d
        fn pixel(self) -> vec4 {
            return sample2d(self.image, self.pos);
        }
    }
}

/// The pen of the paths, which come as a picture (see [`crate::raster`]).
#[derive(Live, LiveHook, LiveRegister)]
#[repr(C)]
pub struct DrawRaster {
    #[deref]
    pub draw_super: DrawQuad,
}

#[derive(Live, LiveHook, LiveRegister)]
#[repr(C)]
pub struct DrawPaint {
    #[deref]
    pub draw_super: DrawQuad,
    #[live]
    pub kind: f32,
    #[live]
    pub fill: Vec4,
    #[live]
    pub stroke: Vec4,
    #[live]
    pub width: f32,
    #[live]
    pub radius: f32,
    #[live]
    pub p0: Vec2,
    #[live]
    pub p1: Vec2,
    /// Across the join with the line before; nothing when there is none.
    #[live]
    pub join0: Vec2,
    /// Across the join with the line after.
    #[live]
    pub join1: Vec2,
}

impl DrawPaint {
    /// Gets ready to draw a shape, and says where; `None` for a text, a picture and a
    /// shape with nothing in it. A line looks at the ones drawn just before and after
    /// it, to join them.
    pub(crate) fn shape(
        &mut self,
        command: &Command,
        before: Option<&Command>,
        after: Option<&Command>,
    ) -> Option<Rect> {
        let place = |x: f32, y: f32, w: f32, h: f32| Rect {
            pos: dvec2(f64::from(x), f64::from(y)),
            size: dvec2(f64::from(w), f64::from(h)),
        };
        let line = |stroke: &Option<([u8; 4], f32)>| {
            stroke.map_or((NONE, 0.0), |(c, width)| (color(c), width))
        };
        match command {
            Command::Rect {
                x,
                y,
                w,
                h,
                radius,
                fill,
                stroke,
            } => {
                self.kind = 0.0;
                self.radius = *radius;
                self.fill = fill.map_or(NONE, color);
                (self.stroke, self.width) = line(stroke);
                Some(place(*x, *y, *w, *h))
            }
            Command::Circle {
                x,
                y,
                r,
                fill,
                stroke,
            } => {
                self.kind = 1.0;
                self.fill = fill.map_or(NONE, color);
                (self.stroke, self.width) = line(stroke);
                Some(place(x - r, y - r, 2.0 * r, 2.0 * r))
            }
            Command::Line {
                x0,
                y0,
                x1,
                y1,
                color: c,
                width,
            } => {
                // a quad around the segment, with room for its width
                let pad = width.max(1.0) / 2.0 + 1.0;
                let (lx, ly) = (x0.min(*x1) - pad, y0.min(*y1) - pad);
                let (hx, hy) = (x0.max(*x1) + pad, y0.max(*y1) + pad);
                self.kind = 2.0;
                self.stroke = color(*c);
                self.width = *width;
                self.p0 = vec2(x0 - lx, y0 - ly);
                self.p1 = vec2(x1 - lx, y1 - ly);
                self.join0 = join(before, Some(command));
                self.join1 = join(Some(command), after);
                Some(place(lx, ly, hx - lx, hy - ly))
            }
            Command::Slice {
                x,
                y,
                r,
                hole,
                from,
                to,
                color: c,
            } if to > from && *r > 0.0 => {
                let turn = to - from;
                self.kind = 3.0;
                self.fill = color(*c);
                self.radius = *r;
                self.width = *hole;
                // All around it has no sides; past half a turn it is all but what is out
                self.p1.x = if turn > std::f32::consts::TAU - 0.001 {
                    0.0
                } else if turn > std::f32::consts::PI {
                    2.0
                } else {
                    1.0
                };
                self.join0 = vec2(from.sin(), -from.cos());
                self.join1 = vec2(to.sin(), -to.cos());
                let half = r + 1.0;
                Some(place(x - half, y - half, 2.0 * half, 2.0 * half))
            }
            Command::Fill {
                x0,
                y0,
                x1,
                y1,
                base0,
                base1,
                color: c,
            } if x1 > x0 => {
                let ends = [*y0, *y1, *base0, *base1];
                let top = ends.into_iter().fold(f32::INFINITY, f32::min) - 1.0;
                let bottom = ends.into_iter().fold(f32::NEG_INFINITY, f32::max) + 1.0;
                self.kind = 4.0;
                self.fill = color(*c);
                self.p0 = vec2(y0 - top, y1 - top);
                self.p1 = vec2(base0 - top, base1 - top);
                Some(place(*x0, top, x1 - x0, bottom - top))
            }
            _ => None,
        }
    }
}

pub(crate) fn color(c: [u8; 4]) -> Vec4 {
    vec4(
        f32::from(c[0]) / 255.0,
        f32::from(c[1]) / 255.0,
        f32::from(c[2]) / 255.0,
        f32::from(c[3]) / 255.0,
    )
}

const NONE: Vec4 = Vec4 {
    x: 0.0,
    y: 0.0,
    z: 0.0,
    w: 0.0,
};

/// Across the join of two lines drawn one after the other, when the second starts where the
/// first ends and both look the same; otherwise nothing. What is behind it is the first's.
///
/// Without it both ends would be drawn over each other, and their soft edges would show as
/// beads along a curve.
pub(crate) fn join(first: Option<&Command>, second: Option<&Command>) -> Vec2 {
    let none = vec2(0.0, 0.0);
    let (
        Some(Command::Line {
            x0,
            y0,
            x1,
            y1,
            color,
            width,
        }),
        Some(Command::Line {
            x0: x2,
            y0: y2,
            x1: x3,
            y1: y3,
            color: other,
            width: wide,
        }),
    ) = (first, second)
    else {
        return none;
    };
    if (x1, y1, color, width) != (x2, y2, other, wide) {
        return none;
    }
    let way = |x: f32, y: f32| {
        let long = x.hypot(y);
        (long > 0.0).then(|| vec2(x / long, y / long))
    };
    match (way(x1 - x0, y1 - y0), way(x3 - x2, y3 - y2)) {
        (Some(a), Some(b)) => vec2(a.x + b.x, a.y + b.y),
        _ => none,
    }
}
