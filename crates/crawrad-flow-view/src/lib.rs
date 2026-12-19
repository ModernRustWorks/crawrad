//! Plain view-model types for the `.crawflow` flow canvas.
//!
//! Shared between `crawrad-game` / `crawrad-host`, which fill them, and
//! `crawrad-runtime-makepad`, which draws them and emits user actions.

#![forbid(unsafe_code)]

use crawrad_note::note;

const BACKWARD_DROP: f64 = 30.0;
const SELF_LOOP_RISE: f64 = 28.0;
const LABEL_STACK_DY: f64 = 20.0;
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
        let mut pair_counts: std::collections::HashMap<(usize, usize), usize> =
            std::collections::HashMap::new();
        let Self { nodes, arrows, .. } = self;
        for arrow in arrows.iter_mut() {
            let (Some(src), Some(dst)) = (nodes.get(arrow.from), nodes.get(arrow.to)) else {
                continue;
            };
            let is_self = arrow.from == arrow.to;
            let (points, mut label_at) = route_arrow(src.rect, dst.rect, is_self, nodes);
            let count = pair_counts.entry((arrow.from, arrow.to)).or_insert(0);
            label_at.1 += (*count as f64) * LABEL_STACK_DY;
            *count += 1;
            arrow.points = points;
            arrow.label_at = label_at;
        }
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

fn route_arrow(
    sr: FlowRect,
    dr: FlowRect,
    is_self: bool,
    nodes: &[FlowNode],
) -> (Vec<(f64, f64)>, (f64, f64)) {
    if is_self {
        let x1 = sr.x + sr.w * 2.0 / 3.0;
        let x2 = sr.x + sr.w / 3.0;
        let y_top = sr.y - SELF_LOOP_RISE;
        let pts = vec![(x1, sr.y), (x1, y_top), (x2, y_top), (x2, sr.y)];
        return (pts, ((x1 + x2) * 0.5, y_top));
    }
    if dr.x >= sr.x + sr.w {
        let sx = sr.x + sr.w;
        let sy = sr.y + sr.h * 0.5;
        let dx = dr.x;
        let dy = dr.y + dr.h * 0.5;
        if (sy - dy).abs() < 0.5 {
            return (vec![(sx, sy), (dx, dy)], ((sx + dx) * 0.5, sy));
        }
        let mid_x = (sx + dx) * 0.5;
        let pts = vec![(sx, sy), (mid_x, sy), (mid_x, dy), (dx, dy)];
        return (pts, (mid_x, (sy + dy) * 0.5));
    }
    if dr.x + dr.w <= sr.x {
        let sx = sr.x + sr.w * 0.5;
        let sy = sr.y + sr.h;
        let dx = dr.x + dr.w * 0.5;
        let dy = dr.y + dr.h;
        // Under every box the run passes, not only its own two.
        let (lo, hi) = (dx.min(sx), dx.max(sx));
        let floor = nodes
            .iter()
            .map(|n| n.rect)
            .filter(|r| r.x <= hi && r.x + r.w >= lo)
            .fold(sy.max(dy), |deepest, r| deepest.max(r.y + r.h));
        let low_y = floor + BACKWARD_DROP;
        let pts = vec![(sx, sy), (sx, low_y), (dx, low_y), (dx, dy)];
        return (pts, ((sx + dx) * 0.5, low_y));
    }
    let (p0, p1) = if sr.y < dr.y {
        ((sr.x + sr.w * 0.5, sr.y + sr.h), (dr.x + dr.w * 0.5, dr.y))
    } else {
        ((sr.x + sr.w * 0.5, sr.y), (dr.x + dr.w * 0.5, dr.y + dr.h))
    };
    (vec![p0, p1], ((p0.0 + p1.0) * 0.5, (p0.1 + p1.1) * 0.5))
}

#[cfg(test)]
#[path = "test/lib/test.rs"]
mod lib_test;
