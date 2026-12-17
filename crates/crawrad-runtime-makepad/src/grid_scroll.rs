//! Pure horizontal scroll and frozen-first-column geometry for the data grid.
//!
//! No Makepad drawing lives here: [`max_offset`], [`clamp_offset`],
//! [`decide_axis`], [`column_span`], [`visible_column_span`],
//! [`visible_columns`], [`column_at_x`], and [`resize_handle_at_x`] are shared
//! by drawing, cell editors, resize handles, and hit tests so there is only
//! one copy of the column sum.

/// Dominant drag axis chosen once per touch drag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragAxis {
    /// Dragging horizontally to scroll columns.
    Horizontal,
    /// Dragging vertically to scroll rows.
    Vertical,
}

/// Horizontal span `[left, left + width)` of a column in grid-local coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColumnSpan {
    /// Left x-coordinate relative to the row or header origin.
    pub left: f64,
    /// Column width in logical pixels.
    pub width: f64,
}

impl ColumnSpan {
    /// Right x-coordinate (`left + width`).
    pub fn right(self) -> f64 {
        self.left + self.width
    }

    /// Whether `x` lies inside `[left, right)`.
    pub fn contains_x(self, x: f64) -> bool {
        x >= self.left && x < self.right()
    }
}

/// Maximum horizontal scroll offset for `widths` inside `available_w`
/// (viewport width minus gutter). Returns `0.0` when all columns fit or
/// when there is at most one column.
pub fn max_offset(widths: &[f64], available_w: f64) -> f64 {
    if widths.len() <= 1 {
        return 0.0;
    }
    let total: f64 = widths.iter().sum();
    (total - available_w.max(0.0)).max(0.0)
}

/// Clamps `offset` into `[0.0, max_offset(widths, available_w)]`.
pub fn clamp_offset(offset: f64, widths: &[f64], available_w: f64) -> f64 {
    if !offset.is_finite() {
        return 0.0;
    }
    offset.clamp(0.0, max_offset(widths, available_w))
}

/// Decides the drag axis once travel `(dx, dy)` reaches `threshold`.
/// Returns `None` while travel is below `threshold`.
pub fn decide_axis(dx: f64, dy: f64, threshold: f64) -> Option<DragAxis> {
    if !dx.is_finite() || !dy.is_finite() || dx.hypot(dy) < threshold {
        return None;
    }
    if dx.abs() > dy.abs() {
        Some(DragAxis::Horizontal)
    } else {
        Some(DragAxis::Vertical)
    }
}

/// Unclipped horizontal span of column `col_idx` at scroll `offset`.
///
/// Column `0` is frozen at `gutter_w`; columns `1..` shift left by `offset`.
pub fn column_span(
    col_idx: usize,
    widths: &[f64],
    gutter_w: f64,
    offset: f64,
) -> Option<ColumnSpan> {
    let width = *widths.get(col_idx)?;
    if col_idx == 0 {
        return Some(ColumnSpan {
            left: gutter_w,
            width,
        });
    }
    let before: f64 = widths[..col_idx].iter().sum();
    Some(ColumnSpan {
        left: gutter_w + before - offset,
        width,
    })
}

/// Visible (clipped) horizontal span of column `col_idx` inside `[0.0, viewport_w]`.
///
/// Columns `1..` are clipped on the left by the right edge of frozen column `0`
/// so they never overlap it. Returns `None` when the column is completely out
/// of sight or has non-positive visible width.
pub fn visible_column_span(
    col_idx: usize,
    widths: &[f64],
    gutter_w: f64,
    viewport_w: f64,
    offset: f64,
) -> Option<ColumnSpan> {
    let span = column_span(col_idx, widths, gutter_w, offset)?;
    let clip_left = if col_idx == 0 {
        gutter_w
    } else {
        gutter_w + widths.first().copied().unwrap_or(0.0)
    };
    let left = span.left.max(clip_left);
    let right = span.right().min(viewport_w);
    (right > left).then_some(ColumnSpan {
        left,
        width: right - left,
    })
}

/// Indices of columns currently in sight inside `[0.0, viewport_w]`.
pub fn visible_columns(widths: &[f64], gutter_w: f64, viewport_w: f64, offset: f64) -> Vec<usize> {
    (0..widths.len())
        .filter(|&i| visible_column_span(i, widths, gutter_w, viewport_w, offset).is_some())
        .collect()
}

/// Column index at grid-local `x`, checking frozen column `0` first because
/// it is painted over scrolled columns.
pub fn column_at_x(
    x: f64,
    widths: &[f64],
    gutter_w: f64,
    viewport_w: f64,
    offset: f64,
) -> Option<usize> {
    (0..widths.len()).find(|&i| {
        visible_column_span(i, widths, gutter_w, viewport_w, offset)
            .is_some_and(|span| span.contains_x(x))
    })
}

/// Column index whose right-edge resize handle (within `grab_w` px) is at
/// grid-local `x`, checking frozen column `0` first.
pub fn resize_handle_at_x(
    x: f64,
    widths: &[f64],
    gutter_w: f64,
    viewport_w: f64,
    offset: f64,
    grab_w: f64,
) -> Option<usize> {
    (0..widths.len()).find(|&i| {
        let Some(full) = column_span(i, widths, gutter_w, offset) else {
            return false;
        };
        let Some(vis) = visible_column_span(i, widths, gutter_w, viewport_w, offset) else {
            return false;
        };
        vis.contains_x(x) && x >= full.right() - grab_w
    })
}

#[cfg(test)]
#[path = "test/grid_scroll/test.rs"]
mod test;
