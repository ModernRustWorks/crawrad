//! **A column splitter**: a thin vertical strip that drags a column
//! edge — the column-resize cursor over it, and a line while the drag lasts.
//!
//! The owner tells it, every frame, the column's width and where the strip
//! goes ([`CrawradColumnSplitterRef::set_edge`]); a drag hands back the width the
//! finger asks — the width shown when it went down, plus how far it went. The
//! owner clamps that against its own room, because only the owner knows what
//! the column is for. The Object Inspector's name/value splitter is the first
//! one; a grid's column edge is the same gesture.
//!
//! At rest it draws nothing: the cursor is what says the edge moves, and the
//! rows under it keep the look they had.

use makepad_widgets::*;

live_design! {
    link widgets;
    use link::widgets::*;

    pub CrawradColumnSplitterBase = {{CrawradColumnSplitter}} {}

    pub CrawradColumnSplitter = <CrawradColumnSplitterBase> {
        width: 7.0, height: Fill,
        draw_line: { color: #f07b46 }
    }
}

#[crawrad_note::note("column-splitter-crawradcolumnsplitteraction")]
#[derive(Clone, Debug, DefaultNone)]
pub enum CrawradColumnSplitterAction {
    /// The column width the finger asks for.
    Dragged(f64),
    None,
}

#[derive(Live, LiveHook, Widget)]
pub struct CrawradColumnSplitter {
    #[visible]
    #[live(true)]
    // Visibility toggle.
    pub visible: bool,
    #[walk]
    walk: Walk,
    #[redraw]
    #[live]
    draw_line: DrawColor,
    #[area]
    #[rust]
    area: Area,
    /// The column width the owner shows now.
    #[rust]
    column: f64,
    /// The finger's x and the width shown when it went down, while it lasts.
    #[rust]
    drag_from: Option<(f64, f64)>,
    /// Whether this splitter armed `MouseCursor::ColResize` on hover or drag.
    #[rust]
    cursor_armed: bool,
    #[live(false)]
    // Disabled controls refuse input; see `enabled::crawrad_disabled`.
    pub disabled: bool,
}

impl Widget for CrawradColumnSplitter {
    crate::crawrad_disabled!();

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.disabled {
            // Disabled, refuse input; disarm if ColResize was active before disabling.
            if self.disarm_cursor() {
                cx.set_cursor(MouseCursor::Default);
            }
            return;
        }
        if !self.visible {
            // Invisible, skip event; disarm if ColResize was active before hiding.
            if self.disarm_cursor() {
                cx.set_cursor(MouseCursor::Default);
            }
            return;
        }
        let uid = self.widget_uid();
        let hit = event.hits(cx, self.area);
        let (cursor, action, redraw) = self.handle_hit(&hit);
        if let Some(cursor) = cursor {
            cx.set_cursor(cursor);
        }
        if let Some(action) = action {
            cx.widget_action(uid, &scope.path, action);
        }
        if redraw {
            self.redraw(cx);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            // Invisible, skip draw.
            return DrawStep::done();
        }
        let rect = cx.walk_turtle_with_area(&mut self.area, walk);
        if self.drag_from.is_some() {
            // One pixel in the strip's middle, on a whole pixel so it is sharp.
            let x = (rect.pos.x + rect.size.x / 2.0).floor();
            let line = Rect {
                pos: dvec2(x, rect.pos.y),
                size: dvec2(1.0, rect.size.y),
            };
            self.draw_line.draw_abs(cx, line);
        }
        DrawStep::done()
    }
}

impl CrawradColumnSplitter {
    fn disarm_cursor(&mut self) -> bool {
        if !self.cursor_armed {
            return false;
        }
        self.cursor_armed = false;
        self.drag_from = None;
        true
    }

    /// Applies a pointer `Hit` to this splitter's state, returning the cursor
    /// requested from the platform, any drag action, and whether to redraw.
    pub fn handle_hit(
        &mut self,
        hit: &Hit,
    ) -> (
        Option<MouseCursor>,
        Option<CrawradColumnSplitterAction>,
        bool,
    ) {
        match hit {
            Hit::FingerHoverIn(_) | Hit::FingerHoverOver(_) => {
                self.cursor_armed = true;
                (Some(MouseCursor::ColResize), None, false)
            }
            Hit::FingerHoverOut(_) => {
                // Restore the arrow only when this widget armed ColResize and
                // no drag is in progress: a drag owns ColResize until FingerUp.
                if self.drag_from.is_none() && self.cursor_armed {
                    self.cursor_armed = false;
                    (Some(MouseCursor::Default), None, false)
                } else {
                    (None, None, false)
                }
            }
            Hit::FingerDown(e) => {
                self.drag_from = Some((e.abs.x, self.column));
                self.cursor_armed = true;
                (Some(MouseCursor::ColResize), None, true)
            }
            Hit::FingerMove(e) => {
                self.cursor_armed = true;
                let action = self
                    .drag_from
                    .map(|(x0, w0)| CrawradColumnSplitterAction::Dragged(w0 + e.abs.x - x0));
                (Some(MouseCursor::ColResize), action, false)
            }
            Hit::FingerUp(e) => {
                self.drag_from = None;
                let cursor = if e.is_over {
                    self.cursor_armed = true;
                    Some(MouseCursor::ColResize)
                } else if self.cursor_armed {
                    self.cursor_armed = false;
                    Some(MouseCursor::Default)
                } else {
                    None
                };
                (cursor, None, true)
            }
            _ => (None, None, false),
        }
    }
}

impl CrawradColumnSplitterRef {
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.visible = visible;
            inner.redraw(cx);
        }
    }

    #[crawrad_note::note("column-splitter-crawradcolumnsplitterref-set-edge")]
    pub fn set_edge(&self, width: f64, left: f64) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.column = width;
            inner.walk.margin.left = left;
        }
    }

    #[crawrad_note::note("column-splitter-crawradcolumnsplitterref-dragged")]
    pub fn dragged(&self, actions: &Actions) -> Option<f64> {
        match actions.find_widget_action(self.widget_uid()).cast() {
            CrawradColumnSplitterAction::Dragged(w) => Some(w),
            _ => None,
        }
    }
}
