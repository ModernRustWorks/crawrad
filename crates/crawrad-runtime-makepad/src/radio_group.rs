//! **A RadioGroup**: a framed group of exclusive options, one widget.
//!
//! Its items are the form's at run time (a `Strings` field the code can
//! change), so it is drawn here and not as one makepad widget per
//! design-time item — the same reason as the `CrawradListBox`. The
//! drawing is a list of [`crate::paint::Command`]s (the frame with a gap for
//! the caption, a circle per item, the dot of the chosen one), painted by
//! [`crate::paint::paint`]; a click on an item's cell reports
//! [`CrawradRadioGroupAction::Picked`].

use crate::paint::{Command, DrawPaint, Pens, paint};
use makepad_widgets::*;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;

    pub CrawradRadioGroupBase = {{CrawradRadioGroup}} {}

    pub CrawradRadioGroup = <CrawradRadioGroupBase> {
        width: Fill, height: Fill,
        draw_text: { color: (CRAWRAD_COLOR_TEXT_MAIN), text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } }
    }
}

#[crawrad_note::note("radio-group-mark")]
const MARK: f32 = 12.0;
#[crawrad_note::note("radio-group-top")]
const TOP: f32 = 18.0;
const SIDE: f32 = 8.0;
#[crawrad_note::note("radio-group-row")]
const ROW: f32 = 22.0;
// The shortest a row may be drawn. Below this the mark (`MARK`, 12) is taller
// than its own row and the options draw on top of each other -- which is what
// happened when the example placed a three-option group in a 44px box: 18px of
// inner height over three rows left 6px each. A row that cannot shrink spills
// out of a box too small for it, and spilling is honest: it SHOWS it does not
// fit, where squeezing silently produced scribble.
#[crawrad_note::note("radio-group-min-row")]
const MIN_ROW: f32 = MARK + 2.0;

#[crawrad_note::note("radio-group-crawradradiogroupaction")]
#[derive(Clone, Debug, DefaultNone)]
pub enum CrawradRadioGroupAction {
    /// The user clicked item `.0`.
    Picked(usize),
    None,
}

#[crawrad_note::note("radio-group-groupstate")]
#[derive(Clone, Debug, PartialEq)]
pub struct GroupState {
    pub caption: String,
    pub items: Vec<String>,
    /// The chosen item; -1 (or out of range) is none.
    pub index: i64,
    pub columns: i64,
    pub enabled: bool,
    /// The text's size and colour; 0 and alpha 0 mean the theme's.
    pub font_size: f32,
    pub text: [u8; 4],
    pub face: crate::faces::Face,
}

impl Default for GroupState {
    fn default() -> Self {
        Self {
            caption: String::new(),
            items: Vec::new(),
            index: -1,
            columns: 1,
            enabled: true,
            font_size: 0.0,
            text: [0; 4],
            face: crate::faces::Face::Regular,
        }
    }
}

#[crawrad_note::note("radio-group-cells")]
pub fn cells(w: f32, h: f32, n: usize, columns: i64) -> Vec<(f32, f32, f32, f32)> {
    let columns = columns.max(1) as usize;
    let rows = n.div_ceil(columns).max(1);
    let inner_w = (w - SIDE * 2.0).max(0.0);
    let inner_h = (h - TOP - SIDE).max(0.0);
    let cw = inner_w / columns as f32;
    let ch = (inner_h / rows as f32).clamp(MIN_ROW, ROW);
    (0..n)
        .map(|i| {
            (
                SIDE + (i / rows) as f32 * cw,
                TOP + (i % rows) as f32 * ch,
                cw,
                ch,
            )
        })
        .collect()
}

#[crawrad_note::note("radio-group-commands")]
pub fn commands(state: &GroupState, w: f32, h: f32, caption_w: f32) -> Vec<Command> {
    commands_with_theme(state, w, h, caption_w, [0xdf, 0xe1, 0xe4, 0xff])
}

/// Builds the paint commands for a [`CrawradRadioGroup`] using `theme_text` as
/// the default enabled text colour when `state.text` is unset.
pub fn commands_with_theme(
    state: &GroupState,
    w: f32,
    h: f32,
    caption_w: f32,
    theme_text: [u8; 4],
) -> Vec<Command> {
    let light = theme_text[0] < 128 && theme_text[1] < 128 && theme_text[2] < 128;
    let line = if state.enabled {
        if light {
            [0x8c, 0x91, 0x96, 0xff]
        } else {
            [0x7c, 0x81, 0x87, 0xff]
        }
    } else if light {
        [0xc6, 0xc9, 0xcd, 0xff]
    } else {
        [0x4a, 0x4e, 0x52, 0xff]
    };
    // the frame is a container's, as the GroupBox's: quieter than the marks
    let frame = if light {
        [0xc6, 0xc9, 0xcd, 0xff]
    } else {
        [0x56, 0x5a, 0x5f, 0xff]
    };
    let circle_fill = if light {
        [0xff, 0xff, 0xff, 0xff]
    } else {
        [0x17, 0x18, 0x1a, 0xff]
    };
    let text = if state.text[3] > 0 {
        state.text
    } else if state.enabled {
        theme_text
    } else if light {
        [0x8c, 0x91, 0x96, 0xff]
    } else {
        [0x7c, 0x81, 0x86, 0xff]
    };
    let size = if state.font_size > 0.0 {
        state.font_size
    } else {
        9.0
    };
    let top = 7.0;
    let gap = if state.caption.is_empty() {
        None
    } else {
        Some((8.0, caption_w))
    };
    let seg = |x0: f32, y0: f32, x1: f32, y1: f32| Command::Line {
        x0,
        y0,
        x1,
        y1,
        color: frame,
        width: 1.0,
    };
    let mut out = vec![
        seg(0.5, top, 0.5, h - 0.5),
        seg(0.5, h - 0.5, w - 0.5, h - 0.5),
        seg(w - 0.5, top, w - 0.5, h - 0.5),
    ];
    match gap {
        Some((x, cw)) => {
            out.push(seg(0.5, top, x - 3.0, top));
            out.push(seg((x + cw + 3.0).min(w - 0.5), top, w - 0.5, top));
            out.push(Command::text(&state.caption, x, 0.0, text, size));
        }
        None => out.push(seg(0.5, top, w - 0.5, top)),
    }
    for (i, (x, y, _, ch)) in cells(w, h, state.items.len(), state.columns)
        .into_iter()
        .enumerate()
    {
        let cy = y + ch / 2.0;
        out.push(Command::Circle {
            x: x + MARK / 2.0,
            y: cy,
            r: MARK / 2.0,
            fill: Some(circle_fill),
            stroke: Some((line, 1.0)),
        });
        if state.index == i as i64 {
            out.push(Command::Circle {
                x: x + MARK / 2.0,
                y: cy,
                r: MARK / 4.0,
                fill: Some(text),
                stroke: None,
            });
        }
        let (left, top) = (x + MARK + 6.0, cy - size * 0.75);
        out.push(Command::text(&state.items[i], left, top, text, size));
    }
    out
}

#[crawrad_note::note("radio-group-crawradradiogroup")]
#[derive(Live, LiveHook, Widget)]
pub struct CrawradRadioGroup {
    #[visible]
    #[live(true)]
    // Visibility toggle.
    pub visible: bool,
    #[walk]
    walk: Walk,
    #[redraw]
    #[live]
    draw_paint: DrawPaint,
    #[live]
    draw_text: DrawText,
    #[rust]
    state: GroupState,
    #[area]
    #[rust]
    area: Area,
    #[live(false)]
    // Disabled controls refuse input; see `enabled::crawrad_disabled`.
    pub disabled: bool,
}

impl Widget for CrawradRadioGroup {
    crate::crawrad_disabled!();

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.disabled {
            // Disabled, refuse input.
            return;
        }
        if !self.visible {
            // Invisible, skip event.
            return;
        }
        if !self.state.enabled {
            return;
        }
        if let Hit::FingerUp(fe) = event.hits(cx, self.area) {
            if !fe.is_over || !fe.is_primary_hit() {
                return;
            }
            let r = self.area.rect(cx);
            let (x, y) = ((fe.abs.x - r.pos.x) as f32, (fe.abs.y - r.pos.y) as f32);
            let hit = cells(
                r.size.x as f32,
                r.size.y as f32,
                self.state.items.len(),
                self.state.columns,
            )
            .into_iter()
            .position(|(cx0, cy0, cw, ch)| x >= cx0 && x < cx0 + cw && y >= cy0 && y < cy0 + ch);
            if let Some(i) = hit {
                self.state.index = i as i64;
                cx.widget_action(
                    self.widget_uid(),
                    &scope.path,
                    CrawradRadioGroupAction::Picked(i),
                );
                self.redraw(cx);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            // Invisible, skip draw.
            return DrawStep::done();
        }
        let rect = cx.walk_turtle_with_area(&mut self.area, walk);
        // the caption's width, measured, for the gap in the frame
        let size = if self.state.font_size > 0.0 {
            self.state.font_size
        } else {
            9.0
        };
        self.draw_text.text_style.font_size = size;
        crate::faces::dress(cx, self.state.face, [&mut self.draw_text]);
        let caption_w = self
            .draw_text
            .layout(
                cx,
                0.0,
                0.0,
                None,
                false,
                Align::default(),
                &self.state.caption,
            )
            .size_in_lpxs
            .width;
        let c = self.draw_text.color;
        let theme_text = [
            (c.x.clamp(0.0, 1.0) * 255.0).round() as u8,
            (c.y.clamp(0.0, 1.0) * 255.0).round() as u8,
            (c.z.clamp(0.0, 1.0) * 255.0).round() as u8,
            (c.w.clamp(0.0, 1.0) * 255.0).round() as u8,
        ];
        let commands = commands_with_theme(
            &self.state,
            rect.size.x as f32,
            rect.size.y as f32,
            caption_w,
            theme_text,
        );
        paint(
            cx,
            Pens {
                shapes: &mut self.draw_paint,
                text: &mut self.draw_text,
                bold: None,
                mono: None,
                picture: None,
                paths: None,
            },
            rect.pos,
            &commands,
        );
        DrawStep::done()
    }
}

impl CrawradRadioGroupRef {
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.visible = visible;
            inner.redraw(cx);
        }
    }

    #[crawrad_note::note("radio-group-crawradradiogroupref-set-state")]
    pub fn set_state(&self, cx: &mut Cx, state: GroupState) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.state != state
        {
            inner.state = state;
            inner.redraw(cx);
        }
    }

    #[crawrad_note::note("radio-group-crawradradiogroupref-picked")]
    pub fn picked(&self, actions: &Actions) -> Option<usize> {
        match actions.find_widget_action(self.widget_uid()).cast() {
            CrawradRadioGroupAction::Picked(i) => Some(i),
            CrawradRadioGroupAction::None => None,
        }
    }
}

#[cfg(test)]
#[path = "test/radio_group/test.rs"]
mod tests;
