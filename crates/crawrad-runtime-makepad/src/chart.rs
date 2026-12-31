//! **A Chart draws the values of a Dataset, or the ones the code gives it.**
//!
//! What goes where is worked out by [`crawrad_runtime::chart`], for the program and for
//! the designer alike; this paints it, and finds the value under the pointer.

use std::cell::RefCell;

use crawrad_runtime::chart::{
    Anchor, ChartData, ChartInk, ChartLook, ChartSpot, Drawing, Mark, Round, draw,
};
use makepad_widgets::*;

use crate::paint::{Command, DrawPaint, Pens, Piece, line_size, paint};

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;
    use makepad_draw::shader::std::*;

    pub CrawradChartBase = {{CrawradChart}} {}

    pub CrawradChart = <CrawradChartBase> {
        light_page: (CRAWRAD_LIGHT_PAGE),
        width: Fill, height: Fill,
        draw_text: { color: #ffffff, text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } }
        draw_bold: { color: #ffffff, text_style: <THEME_FONT_BOLD> { font_size: 9.0 } }
    }
}

/// A size on the screen as Makepad asks for the size of a text.
pub const POINTS: f32 = 0.75;

/// The colours of a chart on a light or a dark form.
pub fn ink(light: bool) -> ChartInk {
    match light {
        true => ChartInk::LIGHT,
        false => ChartInk::DARK,
    }
}

/// `mark` as what the paint box draws.
pub fn commands(mark: &Mark) -> Vec<Command> {
    match mark {
        Mark::Rect {
            x,
            y,
            w,
            h,
            radius,
            round,
            color,
            edge,
        } => {
            let rect = |(x, y, w, h): (f32, f32, f32, f32), radius: f32| Command::Rect {
                x,
                y,
                w,
                h,
                radius,
                fill: Some(*color),
                stroke: edge.map(|edge| (edge, 1.0)),
            };
            let whole = (*x, *y, *w, *h);
            let r = *radius;
            // The square end covers the round corners that are not wanted
            let square = match round {
                Round::None => return vec![rect(whole, 0.0)],
                Round::All => return vec![rect(whole, r)],
                Round::Top => (*x, y + r, *w, h - r),
                Round::Bottom => (*x, *y, *w, h - r),
                Round::Right => (*x, *y, w - r, *h),
                Round::Left => (x + r, *y, w - r, *h),
            };
            vec![rect(whole, r), rect(square, 0.0)]
        }
        Mark::Line {
            x0,
            y0,
            x1,
            y1,
            width,
            color,
        } => vec![Command::Line {
            x0: *x0,
            y0: *y0,
            x1: *x1,
            y1: *y1,
            color: *color,
            width: *width,
        }],
        Mark::Dot { x, y, r, color } => vec![Command::Circle {
            x: *x,
            y: *y,
            r: *r,
            fill: Some(*color),
            stroke: None,
        }],
        Mark::Slice {
            x,
            y,
            r,
            hole,
            from,
            to,
            color,
        } => vec![Command::Slice {
            x: *x,
            y: *y,
            r: *r,
            hole: *hole,
            from: *from,
            to: *to,
            color: *color,
        }],
        Mark::Fill {
            x0,
            y0,
            x1,
            y1,
            base0,
            base1,
            color,
        } => vec![Command::Fill {
            x0: *x0,
            y0: *y0,
            x1: *x1,
            y1: *y1,
            base0: *base0,
            base1: *base1,
            color: *color,
        }],
        Mark::Text {
            text,
            x,
            y,
            size,
            bold,
            color,
            anchor,
        } => {
            // A row puts its text in the middle of its height, which here is only `y`
            const ROOM: f32 = 10_000.0;
            let (left, align) = match anchor {
                Anchor::Start => (*x, 0.0),
                Anchor::Middle => (x - ROOM / 2.0, 0.5),
                Anchor::End => (x - ROOM, 1.0),
            };
            vec![Command::Row {
                pieces: vec![Piece::Text {
                    text: text.clone(),
                    color: *color,
                    size: size * POINTS,
                    bold: *bold,
                    mono: false,
                }],
                x: left,
                y: *y,
                w: ROOM,
                h: 0.0,
                align,
            }]
        }
    }
}

/// What a chart tells the form.
#[derive(Clone, Debug, DefaultNone)]
pub enum CrawradChartAction {
    /// A value was clicked or tapped.
    Clicked(ChartSpot),
    None,
}

/// A chart on a form.
#[derive(Live, LiveHook, Widget)]
pub struct CrawradChart {
    #[visible]
    #[live(true)]
    // Visibility toggle.
    pub visible: bool,
    #[walk]
    walk: Walk,
    #[area]
    #[rust]
    area: Area,
    #[redraw]
    #[live]
    draw_paint: DrawPaint,
    #[live]
    draw_text: DrawText,
    #[live]
    draw_bold: DrawText,
    #[live]
    light_page: f32,
    #[rust]
    look: ChartLook,
    #[rust]
    data: ChartData,
    #[rust]
    over: Option<ChartSpot>,
    /// Where everything went the last time, for a box of this size.
    #[rust]
    drawn: Option<((f32, f32), Drawing, Vec<Command>)>,
    #[live(false)]
    // Disabled controls refuse input; see `enabled::crawrad_disabled`.
    pub disabled: bool,
}

impl CrawradChart {
    fn spot_at(&self, cx: &Cx, abs: DVec2) -> Option<ChartSpot> {
        let at = abs - self.area.rect(cx).pos;
        let (_, drawing, _) = self.drawn.as_ref()?;
        drawing.at(at.x as f32, at.y as f32)
    }

    fn go_over(&mut self, cx: &mut Cx, over: Option<ChartSpot>) {
        if self.over != over {
            self.over = over;
            self.drawn = None;
            self.redraw(cx);
        }
    }
}

impl Widget for CrawradChart {
    crate::crawrad_disabled!();

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.disabled || !self.visible {
            return;
        }
        match event.hits(cx, self.area) {
            Hit::FingerHoverIn(fe) | Hit::FingerHoverOver(fe) => {
                let over = self.spot_at(cx, fe.abs);
                self.go_over(cx, over);
                let cursor = match over {
                    Some(_) => MouseCursor::Hand,
                    None => MouseCursor::Default,
                };
                cx.set_cursor(cursor);
            }
            Hit::FingerHoverOut(_) => self.go_over(cx, None),
            // A finger does not hover: its touch shows the value, until the next one
            Hit::FingerDown(fe) if fe.is_primary_hit() => {
                let over = self.spot_at(cx, fe.abs);
                self.go_over(cx, over);
            }
            Hit::FingerUp(fe) if fe.is_over && fe.is_primary_hit() && fe.was_tap() => {
                if let Some(spot) = self.spot_at(cx, fe.abs) {
                    let action = CrawradChartAction::Clicked(spot);
                    cx.widget_action(self.widget_uid(), &scope.path, action);
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            // Invisible, skip draw.
            return DrawStep::done();
        }
        // A turtle of its own cuts what is drawn at the sides of the box
        cx.begin_turtle(walk, Layout::default());
        let rect = cx.turtle().rect();
        let size = (rect.size.x as f32, rect.size.y as f32);
        if self.drawn.as_ref().is_none_or(|(known, ..)| *known != size) {
            self.look.ink = ink(self.light_page > 0.5);
            let pens = RefCell::new((&mut *cx, &mut self.draw_text, &mut self.draw_bold));
            let width = |text: &str, size: f32, bold: bool| {
                let (cx, regular, thick) = &mut *pens.borrow_mut();
                let pen = if bold { thick } else { regular };
                pen.text_style.font_size = size * POINTS;
                line_size(cx, pen, text).x as f32
            };
            let drawing = draw(&self.data, &self.look, size, self.over, &width);
            let commands = drawing.marks.iter().flat_map(commands).collect();
            self.drawn = Some((size, drawing, commands));
        }
        if let Some((_, _, commands)) = &self.drawn {
            paint(
                cx,
                Pens {
                    shapes: &mut self.draw_paint,
                    text: &mut self.draw_text,
                    bold: Some(&mut self.draw_bold),
                    mono: None,
                    picture: None,
                    paths: None,
                },
                rect.pos,
                commands,
            );
        }
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

impl CrawradChartRef {
    /// Whether the chart is on the screen.
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    /// Shows or hides it.
    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.visible = visible;
            inner.redraw(cx);
        }
    }

    /// Gives it its properties and its values, and draws it again when they changed.
    pub fn set_chart(&self, cx: &mut Cx, look: ChartLook, data: &ChartData) {
        let Some(mut inner) = self.borrow_mut() else {
            return;
        };
        // The colours that follow the form are the widget's
        let look = ChartLook {
            ink: ink(inner.light_page > 0.5),
            ..look
        };
        if inner.look != look || inner.data != *data {
            inner.look = look;
            if inner.data != *data {
                inner.data = data.clone();
                inner.over = None;
            }
            inner.drawn = None;
            inner.redraw(cx);
        }
    }

    /// The value clicked or tapped now.
    pub fn clicked(&self, actions: &Actions) -> Option<ChartSpot> {
        let action = actions.find_widget_action(self.widget_uid())?;
        match action.cast() {
            CrawradChartAction::Clicked(spot) => Some(spot),
            CrawradChartAction::None => None,
        }
    }
}
