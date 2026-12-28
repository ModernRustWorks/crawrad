//! Plain view-model types for the `.crawflow` flow canvas.
//!
//! Shared between `crawrad-game` / `crawrad-host`, which fill them, and
//! `crawrad-runtime-makepad`, which draws them and emits user actions.

#![forbid(unsafe_code)]

use crawrad_note::note;

mod field;

pub use field::{FieldEdit, FieldPicture, FieldPiece, Grab, PieceLook, dragged};

const BACKWARD_DROP: f64 = 30.0;
const SELF_LOOP_RISE: f64 = 28.0;
/// Between two lines that would otherwise be one: a pill and a gap.
const LANE_STEP: f64 = 26.0;
/// Between two lines that meet the same side of a scene.
const PORT_STEP: f64 = 16.0;
/// Between a line and a scene it goes around.
const CLEARANCE: f64 = 18.0;
const PILL_PAD_X: f64 = 8.0;
const PILL_HEIGHT: f64 = 20.0;

/// Radius of each scene box's right-edge transition port in canvas pixels.
#[note("flow-view-port-radius")]
pub const PORT_RADIUS: f64 = 5.0;

/// Width of an arrow's trigger pill in canvas pixels.
#[note("flow-view-pill-width")]
pub fn pill_width(label: &str) -> f64 {
    (label.chars().count() as f64) * 6.8 + PILL_PAD_X * 2.0
}

/// Axis-aligned rectangle in flow canvas coordinates.
#[note("flow-view-rect")]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FlowRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Visual box for one scene on the flow canvas.
#[note("flow-view-node")]
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FlowNode {
    pub rect: FlowRect,
    pub title: String,
    pub lines: Vec<String>,
    pub start: bool,
}

/// Transition polyline and label on the flow canvas.
#[note("flow-view-arrow")]
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FlowArrow {
    pub from: usize,
    pub to: usize,
    pub points: Vec<(f64, f64)>,
    pub label: String,
    pub label_at: (f64, f64),
}

/// Pure edit intent emitted by the flow canvas widget and applied by the host.
#[note("flow-view-edit")]
#[derive(Debug, Clone, PartialEq)]
pub enum FlowEdit {
    AddScene,
    Rename(usize, String),
    Remove(usize),
    MakeStart(usize),
    Move(usize, f64, f64),
    Connect(usize, usize),
    SelectTransition(usize),
    Retrigger(usize, String),
    Disconnect(usize),
    Wire(usize, String),
    /// Takes the handler off an event of a scene, by its label.
    Unwire(usize, String),
    /// Shows what is in a scene.
    OpenField(usize),
    /// What the open scene asks for.
    Field(FieldEdit),
}

/// One row in the right-hand scene events list.
#[note("flow-view-event-row")]
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FlowEventRow {
    pub label: String,
    pub handler: Option<String>,
}

/// Complete layout and inspector state for a `.crawflow` canvas.
#[note("flow-view-picture")]
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FlowPicture {
    pub nodes: Vec<FlowNode>,
    pub arrows: Vec<FlowArrow>,
    pub selected: Option<usize>,
    pub selected_arrow: Option<usize>,
    /// The events of every scene, by node index.
    pub scene_events: Vec<Vec<FlowEventRow>>,
    /// The scene that is open; `None` while the flow is what is shown.
    pub field: Option<FieldPicture>,
}

impl FlowNode {
    /// Center of the transition port on the middle of the node's right edge.
    #[note("flow-view-node-port")]
    pub fn port(&self) -> (f64, f64) {
        (self.rect.x + self.rect.w, self.rect.y + self.rect.h * 0.5)
    }
}

impl FlowRect {
    /// Returns `true` when `(x, y)` lies inside `[x, x + w] × [y, y + h]`.
    #[note("flow-view-rect-contains")]
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && x <= self.x + self.w && y >= self.y && y <= self.y + self.h
    }
}

impl FlowPicture {
    /// Selects node `i`; an index out of range is ignored.
    #[note("flow-view-picture-select")]
    pub fn select(&mut self, i: usize) {
        if i < self.nodes.len() {
            self.selected = Some(i);
        }
    }

    /// The side column's title for the selected transition or scene.
    #[note("flow-view-picture-panel-title")]
    pub fn panel_title(&self) -> String {
        if self.selected_arrow.is_some() {
            return self.transition_title();
        }
        let node = self.selected.and_then(|i| self.nodes.get(i));
        node.map_or_else(String::new, |n| format!("{} Scene", n.title))
    }

    /// Title `"Transition <From> → <To>"` for `selected_arrow`, or empty.
    #[note("flow-view-picture-transition-title")]
    pub fn transition_title(&self) -> String {
        let Some(arrow) = self.selected_arrow.and_then(|i| self.arrows.get(i)) else {
            return String::new();
        };
        let (Some(from), Some(to)) = (self.nodes.get(arrow.from), self.nodes.get(arrow.to)) else {
            return String::new();
        };
        format!("Transition {} \u{2192} {}", from.title, to.title)
    }

    /// The selected scene's events, or none.
    #[note("flow-view-picture-events")]
    pub fn events(&self) -> &[FlowEventRow] {
        let rows = self.selected.and_then(|i| self.scene_events.get(i));
        rows.map_or(&[], Vec::as_slice)
    }

    /// The node under a point in canvas coordinates, topmost (last) first.
    #[note("flow-view-picture-node-at")]
    pub fn node_at(&self, x: f64, y: f64) -> Option<usize> {
        self.nodes.iter().rposition(|n| n.rect.contains(x, y))
    }

    /// The node whose port is within `PORT_RADIUS + 3.0` of `(x, y)`, topmost first.
    #[note("flow-view-picture-port-at")]
    pub fn port_at(&self, x: f64, y: f64) -> Option<usize> {
        let limit = PORT_RADIUS + 3.0;
        self.nodes.iter().rposition(|n| {
            let (px, py) = n.port();
            (x - px).hypot(y - py) <= limit
        })
    }

    /// The arrow whose label pill or line is hit at `(x, y)`, topmost first.
    #[note("flow-view-picture-arrow-at")]
    pub fn arrow_at(&self, x: f64, y: f64) -> Option<usize> {
        if let Some(i) = self.arrows.iter().rposition(|a| {
            if a.label.is_empty() {
                return false;
            }
            let w = pill_width(&a.label);
            FlowRect {
                x: a.label_at.0 - w * 0.5,
                y: a.label_at.1 - PILL_HEIGHT * 0.5,
                w,
                h: PILL_HEIGHT,
            }
            .contains(x, y)
        }) {
            return Some(i);
        }
        self.arrows.iter().rposition(|a| {
            a.points
                .windows(2)
                .any(|seg| point_to_segment_dist(x, y, seg[0], seg[1]) <= 5.0)
        })
    }

    /// What the nodes, lines and labels take: left, top, right and bottom.
    #[note("flow-view-picture-bounds")]
    pub fn bounds(&self) -> Option<(f64, f64, f64, f64)> {
        let nodes = self.nodes.iter().map(|n| n.rect);
        let boxes = nodes.map(|r| (r.x, r.y, r.x + r.w, r.y + r.h));
        let points = self.arrows.iter().flat_map(|a| &a.points);
        let points = points.map(|&(x, y)| (x, y, x, y));
        let labels = self.arrows.iter().map(|a| {
            let ((x, y), half) = (a.label_at, pill_width(&a.label) * 0.5);
            (
                x - half,
                y - PILL_HEIGHT * 0.5,
                x + half,
                y + PILL_HEIGHT * 0.5,
            )
        });
        let all = boxes.chain(points).chain(labels);
        all.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))
    }

    /// The size the canvas needs to show every node and arrow, plus a 60 px margin.
    #[note("flow-view-picture-extent")]
    pub fn extent(&self) -> (f64, f64) {
        let mut max_x = 0.0_f64;
        let mut max_y = 0.0_f64;
        for node in &self.nodes {
            max_x = max_x.max(node.rect.x + node.rect.w);
            max_y = max_y.max(node.rect.y + node.rect.h);
        }
        for arrow in &self.arrows {
            for &(px, py) in &arrow.points {
                max_x = max_x.max(px);
                max_y = max_y.max(py);
            }
            max_x = max_x.max(arrow.label_at.0);
            max_y = max_y.max(arrow.label_at.1);
        }
        (max_x + 60.0, max_y + 60.0)
    }

    /// Recomputes every arrow's polyline and label position from current node rects.
    #[note("flow-view-picture-route-arrows")]
    pub fn route_arrows(&mut self) {
        let Self { nodes, arrows, .. } = self;
        let rects: Vec<FlowRect> = nodes.iter().map(|n| n.rect).collect();
        let mut back = Vec::new();
        for i in 0..arrows.len() {
            let (from, to) = (arrows[i].from, arrows[i].to);
            let (Some(&src), Some(&dst)) = (rects.get(from), rects.get(to)) else {
                continue;
            };
            let side = side_of(src, dst, from == to);
            if side == Side::Back {
                back.push(i);
                continue;
            }
            let lane = lane_of(arrows, i, side == Side::Across);
            let (points, label_at) = match side {
                Side::Own => own_route(src, lane.0 as f64),
                Side::Ahead => ahead_route(src, dst, lane),
                _ => across_route(src, dst, lane, widest_pill(arrows, from, to)),
            };
            arrows[i].points = points;
            arrows[i].label_at = label_at;
        }
        back_routes(&rects, arrows, back);
    }
}

/// Where a scene stands from the one that leads to it.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Own,
    Ahead,
    Back,
    Across,
}

fn side_of(src: FlowRect, dst: FlowRect, is_self: bool) -> Side {
    if is_self {
        Side::Own
    } else if dst.x >= src.x + src.w {
        Side::Ahead
    } else if dst.x + dst.w <= src.x {
        Side::Back
    } else {
        Side::Across
    }
}

/// Which of the arrows between its two scenes arrow `i` is, and of how many. One that
/// comes the other way counts when it shares the way (`both`).
fn lane_of(arrows: &[FlowArrow], i: usize, both: bool) -> (usize, usize) {
    let (from, to) = (arrows[i].from, arrows[i].to);
    let between = |a: &&FlowArrow| (a.from, a.to) == (from, to) || both && joins(a, from, to);
    let before = arrows[..i].iter().filter(between).count();
    (before, arrows.iter().filter(between).count())
}

fn joins(arrow: &FlowArrow, one: usize, other: usize) -> bool {
    (arrow.from, arrow.to) == (one, other) || (arrow.from, arrow.to) == (other, one)
}

fn widest_pill(arrows: &[FlowArrow], from: usize, to: usize) -> f64 {
    let between = arrows.iter().filter(|a| joins(a, from, to));
    between.map(|a| pill_width(&a.label)).fold(0.0, f64::max)
}

/// How far lane `lane` stands from the middle, all of them within `room`.
fn spread((lane, of): (usize, usize), step: f64, room: f64) -> f64 {
    let gaps = of.saturating_sub(1).max(1) as f64;
    (lane as f64 - of.saturating_sub(1) as f64 * 0.5) * step.min(room / gaps)
}

type Route = (Vec<(f64, f64)>, (f64, f64));

fn own_route(r: FlowRect, lane: f64) -> Route {
    let out = lane * PORT_STEP * 0.5;
    let (x1, x2) = (r.x + r.w * 2.0 / 3.0 + out, r.x + r.w / 3.0 - out);
    let top = r.y - SELF_LOOP_RISE - lane * LANE_STEP;
    let points = vec![(x1, r.y), (x1, top), (x2, top), (x2, r.y)];
    (points, ((x1 + x2) * 0.5, top))
}

fn ahead_route(src: FlowRect, dst: FlowRect, lane: (usize, usize)) -> Route {
    let off = spread(lane, LANE_STEP, src.h.min(dst.h) * 0.8);
    let (sx, sy) = (src.x + src.w, src.y + src.h * 0.5 + off);
    let (dx, dy) = (dst.x, dst.y + dst.h * 0.5 + off);
    if (sy - dy).abs() < 0.5 {
        return (vec![(sx, sy), (dx, dy)], ((sx + dx) * 0.5, sy));
    }
    // Going down, the upper line turns last, and so they do not cross.
    let turn = spread(lane, PORT_STEP, (dx - sx) * 0.6) * if dy > sy { -1.0 } else { 1.0 };
    let mid = (sx + dx) * 0.5 + turn;
    let points = vec![(sx, sy), (mid, sy), (mid, dy), (dx, dy)];
    (points, (mid, (sy + dy) * 0.5))
}

fn across_route(src: FlowRect, dst: FlowRect, lane: (usize, usize), pill: f64) -> Route {
    // A straight line, inside what the two scenes have in common from side to side:
    // wide enough for a label to stay clear of the line beside it.
    let left = src.x.max(dst.x);
    let common = (src.x + src.w).min(dst.x + dst.w) - left;
    let x = left + common * 0.5 + spread(lane, pill * 0.5 + 10.0, common * 0.8);
    let (from, to) = if src.y < dst.y {
        ((x, src.y + src.h), (x, dst.y))
    } else {
        ((x, src.y), (x, dst.y + dst.h))
    };
    // Their labels go down the lines like steps, never side by side.
    let (upper, lower) = if from.1 < to.1 {
        (from, to)
    } else {
        (to, from)
    };
    let part = (lane.0 + 1) as f64 / (lane.1 + 1) as f64;
    let at = |a: f64, b: f64| a + (b - a) * part;
    let label_at = (x, at(upper.1, lower.1));
    (vec![from, to], label_at)
}

/// The arrows that go back run under the scenes, the shorter ones nearer to them,
/// so that one is inside the other and none covers another.
fn back_routes(rects: &[FlowRect], arrows: &mut [FlowArrow], mut back: Vec<usize>) {
    let ends = |a: &FlowArrow| (rects[a.from], rects[a.to]);
    let span = |a: &FlowArrow| rects[a.from].x - rects[a.to].x;
    back.sort_by(|&a, &b| {
        let (a, b) = (&arrows[a], &arrows[b]);
        let low = |a: &FlowArrow| -ends(a).0.y;
        (span(a).total_cmp(&span(b))).then(low(a).total_cmp(&low(b)))
    });
    let mut runs: Vec<(f64, f64, f64)> = Vec::new();
    for (k, &i) in back.iter().enumerate() {
        let (from, to) = (arrows[i].from, arrows[i].to);
        let (src, dst) = ends(&arrows[i]);
        let same = |end: fn(&FlowArrow) -> usize, whose: usize| {
            let is = |j: &&usize| end(&arrows[**j]) == whose;
            (
                back[..k].iter().filter(is).count(),
                back.iter().filter(is).count(),
            )
        };
        // Out by the right part of the box and in by the left one: neither meets the other.
        let out = spread(same(|a| a.from, from), PORT_STEP, src.w * 0.3);
        let into = spread(same(|a| a.to, to), PORT_STEP, src.w.min(dst.w) * 0.3);
        let (sx, sy) = (src.x + src.w * 0.7 + out, src.y + src.h);
        let (dx, dy) = (dst.x + dst.w * 0.3 - into, dst.y + dst.h);
        // A scene right below is gone around, by its right side.
        let below = |x: f64, y: f64| {
            let hit = |r: &&FlowRect| r.y >= y && x >= r.x - 2.0 && x <= r.x + r.w + 2.0;
            let hit = rects.iter().filter(hit);
            hit.map(|r| r.x + r.w + CLEARANCE).fold(x, f64::max)
        };
        let (down, up) = (below(sx, sy), below(dx, dy));
        let down = down + if down > sx { k as f64 * PORT_STEP } else { 0.0 };
        let up = up + if up > dx { k as f64 * PORT_STEP } else { 0.0 };
        let (lo, hi) = (up.min(down), up.max(down));
        let floor = rects
            .iter()
            .filter(|r| r.x <= hi && r.x + r.w >= lo)
            .fold(sy.max(dy), |deepest, r| deepest.max(r.y + r.h));
        let mut low = floor + BACKWARD_DROP;
        for &(_, _, y) in runs.iter().filter(|r| r.0 <= hi && r.1 >= lo) {
            low = low.max(y + LANE_STEP);
        }
        runs.push((lo, hi, low));
        let mut points = vec![(sx, sy)];
        if down > sx {
            points.extend([(sx, sy + CLEARANCE), (down, sy + CLEARANCE)]);
        }
        points.extend([(down, low), (up, low)]);
        if up > dx {
            points.extend([(up, dy + CLEARANCE), (dx, dy + CLEARANCE)]);
        }
        points.push((dx, dy));
        arrows[i].points = points;
        arrows[i].label_at = ((down + up) * 0.5, low);
    }
}

fn point_to_segment_dist(px: f64, py: f64, a: (f64, f64), b: (f64, f64)) -> f64 {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len_sq = dx * dx + dy * dy;
    if len_sq <= f64::EPSILON {
        return (px - a.0).hypot(py - a.1);
    }
    let t = ((px - a.0) * dx + (py - a.1) * dy) / len_sq;
    let t = t.clamp(0.0, 1.0);
    (px - (a.0 + t * dx)).hypot(py - (a.1 + t * dy))
}

#[cfg(test)]
#[path = "test/lib/test.rs"]
mod lib_test;

#[cfg(test)]
#[path = "test/field/test.rs"]
mod field_test;
