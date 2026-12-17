//! Scrolling the design surface: the bars, the wheel and the zoom that fits.
//!
//! The canvas always subtracted an offset from the form's origin, and nothing
//! ever changed it: a form taller than the area was cut at the edge (#322).

use makepad_widgets::scroll_bar::ScrollAxis;
use makepad_widgets::*;

use crawrad_ir::Rect as RectIr;

use super::DesignCanvas;
use crate::designer::RULER_THICKNESS;

/// Free board after the form's right and bottom edges, in screen points, so the
/// resize handles there are not pressed against the edge of the area.
pub const SCROLL_MARGIN: f64 = 24.0;

/// The least zoom the designer works at.
const LEAST_SCALE: f32 = 0.25;

/// The far corner, in design units, of everything there is to see: the form and
/// any control left outside it.
pub fn content_extent(form: RectIr, controls: impl Iterator<Item = RectIr>) -> DVec2 {
    controls.fold(
        dvec2(f64::from(form.x + form.w), f64::from(form.y + form.h)),
        |far, r| {
            dvec2(
                far.x.max(f64::from(r.x + r.w)),
                far.y.max(f64::from(r.y + r.h)),
            )
        },
    )
}

/// The scroll the content allows: never past its end, and zero when it fits.
pub fn clamp_scroll(wanted: DVec2, total: DVec2, view: DVec2) -> DVec2 {
    dvec2(
        wanted.x.min(total.x - view.x).max(0.0),
        wanted.y.min(total.y - view.y).max(0.0),
    )
}

/// The zoom at which `extent` is seen whole in `view`, never above 100%.
pub fn fit_scale(extent: DVec2, view: DVec2) -> f32 {
    let free = dvec2(view.x - SCROLL_MARGIN, view.y - SCROLL_MARGIN);
    if extent.x <= 0.0 || extent.y <= 0.0 || free.x <= 0.0 || free.y <= 0.0 {
        return crawrad_runtime::ZOOM_ONE;
    }
    let exact = (free.x / extent.x).min(free.y / extent.y).min(1.0);
    // Down to a whole percent, the number the bar shows: up would not fit.
    ((exact * 100.0).floor() / 100.0).max(f64::from(LEAST_SCALE)) as f32
}

/// What the wheel asks for: `Shift` turns the vertical wheel sideways.
pub fn wheel_delta(scroll: DVec2, shift: bool) -> DVec2 {
    if shift && scroll.x == 0.0 {
        dvec2(scroll.y, 0.0)
    } else {
        scroll
    }
}

impl DesignCanvas {
    fn extent(&self) -> DVec2 {
        let rt = &self.rt;
        let shown = rt.ordem.iter().filter_map(|id| rt.ctls.get(id));
        content_extent(rt.form_rect, shown.map(|c| c.rect))
    }

    /// The zoom at which the whole form is seen in the area last drawn.
    pub fn scale_to_fit(&self) -> f32 {
        fit_scale(self.extent(), self.view.size)
    }

    /// Where the form is drawn, scrolled, for the `view` beside the rulers.
    /// Another form starts from its top.
    pub(super) fn scroll_into(&mut self, cx: &mut Cx, view: Rect) -> DVec2 {
        self.view = view;
        if self.scrolled_form != self.rt.form_id {
            self.scrolled_form = self.rt.form_id.clone();
            self.scroll_x.set_scroll_pos_no_action(cx, 0.0);
            self.scroll_y.set_scroll_pos_no_action(cx, 0.0);
        }
        let mut total =
            self.extent() * f64::from(self.rt.escala()) + dvec2(SCROLL_MARGIN, SCROLL_MARGIN);
        // While the hand drags, the end of the content only moves away: a form
        // shrunk under the pointer would slide the surface beneath it.
        if self.rt.capturando {
            total = dvec2(total.x.max(self.total.x), total.y.max(self.total.y));
        }
        self.total = total;
        clamp_scroll(
            dvec2(
                self.scroll_x.get_scroll_pos(),
                self.scroll_y.get_scroll_pos(),
            ),
            total,
            view.size,
        )
    }

    /// The two bars, over everything but never over the rulers.
    pub(super) fn draw_scroll_bars(&mut self, cx: &mut Cx2d) {
        let walk = Walk {
            abs_pos: Some(self.view.pos),
            width: Size::Fixed(self.view.size.x),
            height: Size::Fixed(self.view.size.y),
            ..Walk::default()
        };
        cx.begin_turtle(walk, Layout::flow_overlay());
        let (view, total) = (self.view, self.total);
        self.scroll_x
            .draw_scroll_bar(cx, ScrollAxis::Horizontal, view, total);
        self.scroll_y
            .draw_scroll_bar(cx, ScrollAxis::Vertical, view, total);
        cx.end_turtle();
    }

    /// The bars under the pointer and the wheel over the surface.
    pub(super) fn handle_scroll(&mut self, cx: &mut Cx, event: &Event) {
        let mut moved = false;
        for bar in [&mut self.scroll_x, &mut self.scroll_y] {
            bar.handle_event_with(cx, event, &mut |_, _| moved = true);
        }
        if let Event::Scroll(e) = event
            && self.view.contains(e.abs)
            && self.area.rect(cx).contains(e.abs)
        {
            let by = wheel_delta(e.scroll, e.modifiers.shift);
            for (bar, by, handled) in [
                (&mut self.scroll_x, by.x, &e.handled_x),
                (&mut self.scroll_y, by.y, &e.handled_y),
            ] {
                let to = bar.get_scroll_pos() + by;
                if by != 0.0 && !handled.get() && bar.set_scroll_pos(cx, to) {
                    handled.set(true);
                    moved = true;
                }
            }
        }
        if moved {
            self.area.redraw(cx);
        }
    }

    /// Whether `at` is on a ruler. A scrolled form passes beneath them, and a
    /// press there must not reach the control it hides.
    pub(super) fn on_ruler(&self, at: DVec2) -> bool {
        let edge = self.view.pos;
        let ruler = f64::from(RULER_THICKNESS);
        (edge.x - ruler..edge.x).contains(&at.x) || (edge.y - ruler..edge.y).contains(&at.y)
    }
}

#[cfg(test)]
#[path = "../test/canvas_scroll/test.rs"]
mod tests;
