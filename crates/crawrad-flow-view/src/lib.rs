//! Plain view-model types for the `.crawflow` flow canvas.
//!
//! Shared between `crawrad-game` / `crawrad-host`, which fill them, and
//! `crawrad-runtime-makepad`, which draws them and emits user actions.

#![forbid(unsafe_code)]

use crawrad_note::note;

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
    pub points: Vec<(f64, f64)>,
    pub label: String,
    pub label_at: (f64, f64),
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
    /// The events of every scene, by node index.
    pub scene_events: Vec<Vec<FlowEventRow>>,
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

    /// The events column's title: `"<Scene> Scene"`, or empty with no selection.
    #[note("flow-view-picture-panel-title")]
    pub fn panel_title(&self) -> String {
        let node = self.selected.and_then(|i| self.nodes.get(i));
        node.map_or_else(String::new, |n| format!("{} Scene", n.title))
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
}

#[cfg(test)]
#[path = "test/lib/test.rs"]
mod lib_test;
