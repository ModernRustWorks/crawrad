//! **The history graph beside each commit** (#153): a row of the history
//! that draws its lanes in its left margin -- lines through the halves the
//! graph says, a dot for the commit, strokes across the middle to the lanes
//! it joins.
//!
//! The row is drawn first and the lanes after, over the row's own rect, so
//! they span its whole height whatever the text made it: rows stand against
//! each other with no gap, and a lane runs unbroken from one commit to the
//! next. Characters could not do that; the code font has no box drawing, and
//! the space between two text lines cut every lane.

use makepad_widgets::*;

/// One row's lanes: `(width, node, up, down, joins)` -- how many lanes, the
/// lane of the dot, the lanes crossing the top half, the bottom half, and
/// the lanes joined to the dot across the middle.
pub type ScLanes = (usize, usize, Vec<usize>, Vec<usize>, Vec<usize>);

/// How far apart two lanes are.
pub const LANE: f64 = 14.0;
/// Where the dot sits from the top of the row: the middle of the first text
/// line (the hash and subject).
pub const DOT_Y: f64 = 17.0;
const STROKE: f64 = 2.0;
const DOT: f64 = 10.0;

/// The lanes' colours, one per lane, in turn.
const COLOURS: [u32; 5] = [0x4da3ff, 0xde5a2b, 0x3dc9b0, 0xb48ead, 0xf0b43c];

live_design! {
    use link::shaders::*;
    use link::widgets::*;

    pub HistoryLanes = {{HistoryLanes}} {
        draw_line: {
            draw_depth: 1.1,
        }
        draw_dot: {
            draw_depth: 1.2,
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let r = min(self.rect_size.x, self.rect_size.y) * 0.5;
                sdf.circle(r, r, r - 1.0);
                sdf.fill_keep(#26292b);
                sdf.stroke(self.color, 2.0);
                return sdf.result;
            }
        }
    }
}

#[derive(Live, LiveHook, Widget)]
pub struct HistoryLanes {
    #[deref]
    view: View,
    #[live]
    draw_line: DrawColor,
    #[live]
    draw_dot: DrawColor,
    #[rust]
    lanes: ScLanes,
    /// The row's own left padding, before the lanes were added to it.
    #[rust]
    base_left: Option<f64>,
}

impl HistoryLanes {
    /// Gives the row its lanes, and room for them on its left.
    pub fn set_lanes(&mut self, cx: &mut Cx, lanes: ScLanes) {
        let base = *self.base_left.get_or_insert(self.view.layout.padding.left);
        let room = lanes.0 as f64 * LANE;
        self.view.layout.padding.left = base + room;
        self.lanes = lanes;
        self.view.redraw(cx);
    }

    fn colour(lane: usize) -> Vec4 {
        Vec4::from_u32(COLOURS[lane % COLOURS.len()] << 8 | 0xff)
    }

    fn draw_lanes(&mut self, cx: &mut Cx2d, rect: Rect) {
        let (width, node, up, down, joins) = self.lanes.clone();
        if width == 0 {
            return;
        }
        let left = rect.pos.x + self.base_left.unwrap_or(0.0) + LANE * 0.5;
        let x = |lane: usize| left + lane as f64 * LANE;
        let (top, mid, bottom) = (rect.pos.y, rect.pos.y + DOT_Y, rect.pos.y + rect.size.y);
        let half = STROKE * 0.5;
        let mut line = |cx: &mut Cx2d, lane: usize, pos: DVec2, size: DVec2| {
            self.draw_line.color = Self::colour(lane);
            self.draw_line.draw_abs(cx, Rect { pos, size });
        };
        for &lane in &up {
            line(
                cx,
                lane,
                dvec2(x(lane) - half, top),
                dvec2(STROKE, mid - top),
            );
        }
        for &lane in &down {
            line(
                cx,
                lane,
                dvec2(x(lane) - half, mid),
                dvec2(STROKE, bottom - mid),
            );
        }
        for &lane in &joins {
            let (a, b) = (x(node).min(x(lane)), x(node).max(x(lane)));
            line(cx, lane, dvec2(a, mid - half), dvec2(b - a, STROKE));
        }
        self.draw_dot.color = Self::colour(node);
        let r = DOT * 0.5;
        let pos = dvec2(x(node) - r, mid - r);
        self.draw_dot.draw_abs(
            cx,
            Rect {
                pos,
                size: dvec2(DOT, DOT),
            },
        );
    }
}

impl Widget for HistoryLanes {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let step = self.view.draw_walk(cx, scope, walk);
        let rect = self.view.area().rect(cx);
        self.draw_lanes(cx, rect);
        step
    }
}

impl HistoryLanesRef {
    /// See [`HistoryLanes::set_lanes`].
    pub fn set_lanes(&self, cx: &mut Cx, lanes: ScLanes) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_lanes(cx, lanes);
        }
    }
}
