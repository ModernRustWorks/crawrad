//! **A GroupBox's frame**: the outline with a gap for its caption (#420).
//!
//! The designer draws a GroupBox as a line with the caption sitting on it. The
//! app had a filled `View` with a label and no line at all. This leaf fills the
//! `View` that holds the children and draws both, with the designer's measures.

use crate::components::comum::sem_acelerador;
use crate::components::group_box::{RECUO_DA_LEGENDA, VAO_DA_LEGENDA};
use makepad_widgets::*;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;

    pub CrawradGroupFrameBase = {{CrawradGroupFrame}} {}

    pub CrawradGroupFrame = <CrawradGroupFrameBase> {
        width: Fill, height: Fill,
        draw_line: { color: (CRAWRAD_COLOR_CHROME_BORDER) }
        draw_text: { color: (CRAWRAD_COLOR_TEXT_MAIN), text_style: <THEME_FONT_REGULAR> { font_size: (THEME_FONT_SIZE_P) } }
    }
}

const LINE: f64 = 1.0;

/// The frame's lines, in the box's own coordinates: the three plain sides and
/// the top, in two pieces when a caption `caption` (width, height) sits on it.
pub(crate) fn lines(size: DVec2, caption: Option<DVec2>) -> Vec<Rect> {
    let line = |x: f64, y: f64, w: f64, h: f64| Rect {
        pos: dvec2(x, y),
        size: dvec2(w.max(0.0), h.max(0.0)),
    };
    let top = caption.map_or(0.0, |c| (c.y * 0.5).floor());
    let mut out = vec![
        line(0.0, top, LINE, size.y - top),
        line(size.x - LINE, top, LINE, size.y - top),
        line(0.0, size.y - LINE, size.x, LINE),
    ];
    match caption {
        None => out.push(line(0.0, top, size.x, LINE)),
        Some(c) => {
            let (indent, gap) = (f64::from(RECUO_DA_LEGENDA), f64::from(VAO_DA_LEGENDA));
            // A caption wider than the box leaves no second piece.
            let resume = (indent + c.x + gap).min(size.x);
            out.push(line(0.0, top, indent - gap, LINE));
            out.push(line(resume, top, size.x - resume, LINE));
        }
    }
    out
}

#[crawrad_note::note("group-frame-crawradgroupframe")]
#[derive(Live, LiveHook, Widget)]
pub struct CrawradGroupFrame {
    #[visible]
    #[live(true)]
    // Visibility toggle.
    pub visible: bool,
    #[walk]
    walk: Walk,
    /// The whole frame, where the pointer is looked for.
    #[area]
    #[rust]
    area: Area,
    #[redraw]
    #[live]
    draw_line: DrawColor,
    #[live]
    draw_text: DrawText,
    #[live]
    text: ArcStringMut,
    #[live(false)]
    // Greyed by the GroupBox's own layer; see `enabled::crawrad_disabled`.
    pub disabled: bool,
}

impl Widget for CrawradGroupFrame {
    crate::crawrad_disabled!();

    fn handle_event(&mut self, _cx: &mut Cx, _event: &Event, _scope: &mut Scope) {}

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            // Invisible, skip draw.
            return DrawStep::done();
        }
        let rect = cx.walk_turtle_with_area(&mut self.area, walk);
        let caption = sem_acelerador(self.text.as_ref());
        let measured = (!caption.is_empty()).then(|| {
            let laid = self
                .draw_text
                .layout(cx, 0.0, 0.0, None, false, Align::default(), &caption)
                .size_in_lpxs;
            dvec2(f64::from(laid.width), f64::from(laid.height))
        });
        for line in lines(rect.size, measured) {
            self.draw_line.draw_abs(cx, line.translate(rect.pos));
        }
        if measured.is_some() {
            let at = rect.pos + dvec2(f64::from(RECUO_DA_LEGENDA), 0.0);
            self.draw_text.draw_abs(cx, at, &caption);
        }
        DrawStep::done()
    }

    fn text(&self) -> String {
        self.text.as_ref().to_string()
    }

    fn set_text(&mut self, cx: &mut Cx, v: &str) {
        if self.text.as_ref() != v {
            self.text.as_mut_empty().push_str(v);
            self.redraw(cx);
        }
    }
}

impl CrawradGroupFrameRef {
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.visible = visible;
            inner.redraw(cx);
        }
    }
}

#[cfg(test)]
#[path = "test/group_frame/test.rs"]
mod tests;
