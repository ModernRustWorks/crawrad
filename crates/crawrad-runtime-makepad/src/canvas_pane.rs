//! How a canvas is seen: how far it was dragged and how large it is drawn.

use makepad_widgets::*;

use crate::flow_view::{ZOOM_MAX, ZOOM_MIN, clamp_pan, fit_zoom, zoomed_pan};

/// The nearest two dots of a grid are drawn on the screen.
const GRID_MIN: f64 = 12.0;

/// The part of a canvas that is seen in its room of the screen.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pane {
    /// In pixels of the screen.
    pub(crate) pan: DVec2,
    pub(crate) scale: f64,
}

impl Default for Pane {
    fn default() -> Self {
        let pan = dvec2(0.0, 0.0);
        Self { pan, scale: 1.0 }
    }
}

impl Pane {
    /// Where a point of the canvas is on the screen.
    pub(crate) fn shown_at(&self, room: Rect, x: f64, y: f64) -> DVec2 {
        room.pos + dvec2(x, y) * self.scale - self.pan
    }

    /// The point of the canvas under a point of the screen.
    pub(crate) fn point_at(&self, room: Rect, at: DVec2) -> (f64, f64) {
        let p = (at - room.pos + self.pan) / self.scale;
        (p.x, p.y)
    }

    /// Goes to `pan`, as far as some of the canvas is still seen.
    pub(crate) fn pan_to(&mut self, room: Rect, pan: DVec2, extent: (f64, f64)) {
        let extent = (extent.0 * self.scale, extent.1 * self.scale);
        let (x, y) = clamp_pan(pan.x, pan.y, extent, (room.size.x, room.size.y));
        self.pan = dvec2(x, y);
    }

    /// Draws at `scale`, keeping what is under `at` in its place: the middle when `None`.
    pub(crate) fn scale_to(
        &mut self,
        room: Rect,
        scale: f64,
        at: Option<DVec2>,
        extent: (f64, f64),
    ) {
        let at = at.unwrap_or(room.pos + room.size * 0.5) - room.pos;
        let scale = scale.clamp(ZOOM_MIN, ZOOM_MAX);
        let pan = zoomed_pan(self.pan, at, self.scale, scale);
        self.scale = scale;
        self.pan_to(room, pan, extent);
    }

    /// Shows from `from` to `to` whole and in the middle, never larger than it is.
    pub(crate) fn fit(&mut self, room: Rect, from: DVec2, to: DVec2, extent: (f64, f64)) {
        self.scale = fit_zoom(to - from, room.size);
        let middle = (from + to) * 0.5 * self.scale;
        self.pan_to(room, middle - room.size * 0.5, extent);
    }

    /// Where the dots of a grid of `step` are on the screen, inside `room`.
    pub(crate) fn dots(&self, room: Rect, step: f64) -> Vec<DVec2> {
        let mut step = step * self.scale;
        while step < GRID_MIN {
            step *= 2.0;
        }
        let first = |pan: f64| (step - pan.rem_euclid(step)) % step;
        let along = |from: f64, to: f64| {
            let count = ((to - from) / step).ceil().max(0.0) as usize;
            (0..count).map(move |i| from + i as f64 * step)
        };
        let mut dots = Vec::new();
        for x in along(first(self.pan.x), room.size.x) {
            for y in along(first(self.pan.y), room.size.y) {
                dots.push(room.pos + dvec2(x, y));
            }
        }
        dots
    }
}

#[cfg(test)]
#[path = "test/canvas_pane/test.rs"]
mod tests;
