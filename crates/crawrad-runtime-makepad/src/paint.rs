//! **A PaintBox draws what its `OnPaint` drew**.
//!
//! The generated app runs the user's `OnPaint` against a `Canvas` (a list
//! of commands, the same text on both targets) and hands the commands here;
//! [`CrawradPaintBox`] draws them in its own box, every frame, until the next
//! set arrives. One `Sdf2d` shader draws the rectangles, circles and lines,
//! `DrawText` the text, and the pictures come from one atlas the boxes share.

use std::sync::Arc;

use makepad_widgets::*;

use crate::canvas::DrawPicture;
use crate::canvas::atlas::PictureAtlas;
use crate::canvas::brush::prefix_that_fits;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;
    use makepad_draw::shader::std::*;

    pub DrawPaint = {{DrawPaint}} {
        fn pixel(self) -> vec4 {
            let sdf = Sdf2d::viewport(self.pos * self.rect_size);
            let w = self.rect_size.x;
            let h = self.rect_size.y;
            let e = self.width;
            if self.kind < 0.5 {
                // `Sdf2d::box` is no signed distance inside (std.rs:394), so
                // a square corner uses `rect`, and `box` rounds by 2r
                if self.radius < 1.5 {
                    sdf.rect(e * 0.5, e * 0.5, w - e, h - e);
                } else {
                    sdf.box(e * 0.5, e * 0.5, w - e, h - e, self.radius * 0.5);
                }
                sdf.fill_keep(self.fill);
                if e > 0.0 {
                    sdf.stroke(self.stroke, e);
                }
            } else if self.kind < 1.5 {
                sdf.circle(w * 0.5, h * 0.5, (min(w, h) - e) * 0.5);
                sdf.fill_keep(self.fill);
                if e > 0.0 {
                    sdf.stroke(self.stroke, e);
                }
            } else {
                sdf.move_to(self.p0.x, self.p0.y);
                sdf.line_to(self.p1.x, self.p1.y);
                sdf.stroke(self.stroke, max(e, 1.0));
            }
            return sdf.result;
        }
    }

    pub CrawradPaintBoxBase = {{CrawradPaintBox}} {}

    pub CrawradPaintBox = <CrawradPaintBoxBase> {
        width: Fill, height: Fill,
        draw_text: { color: #ffffff, text_style: <THEME_FONT_REGULAR> { font_size: 12.0 } }
        draw_bold: { color: #ffffff, text_style: <THEME_FONT_BOLD> { font_size: 12.0 } }
    }
}

#[crawrad_note::note("paint-command")]
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        fill: Option<[u8; 4]>,
        stroke: Option<([u8; 4], f32)>,
    },
    Circle {
        x: f32,
        y: f32,
        r: f32,
        fill: Option<[u8; 4]>,
        stroke: Option<([u8; 4], f32)>,
    },
    Line {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        color: [u8; 4],
        width: f32,
    },
    Text {
        text: String,
        x: f32,
        y: f32,
        color: [u8; 4],
        size: f32,
        bold: bool,
        /// Where `x` is in the text: 0 at its left side, 0.5 in the middle, 1 at the right.
        align: f32,
        /// The room it has from `x` on, where it is aligned and cut; `None` is no limit.
        within: Option<f32>,
    },
    Image {
        /// A PNG or a JPEG.
        bytes: Arc<[u8]>,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    },
    /// Pieces side by side, placed together in the rectangle.
    Row {
        pieces: Vec<Piece>,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        /// Where they go in it: 0 at its left side, 0.5 in the middle, 1 at the right.
        align: f32,
    },
}

/// One piece of a [`Command::Row`], from left to right.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    /// Text.
    Text {
        text: String,
        color: [u8; 4],
        size: f32,
        bold: bool,
    },
    /// A PNG or a JPEG.
    Image {
        /// The file's bytes.
        bytes: Arc<[u8]>,
        w: f32,
        h: f32,
    },
    /// Nothing, this wide.
    Space(f32),
}

impl Command {
    /// The pictures it draws.
    fn pictures(&self) -> impl Iterator<Item = &Arc<[u8]>> {
        let alone = match self {
            Self::Image { bytes, .. } => Some(bytes),
            _ => None,
        };
        let pieces: &[Piece] = match self {
            Self::Row { pieces, .. } => pieces,
            _ => &[],
        };
        alone
            .into_iter()
            .chain(pieces.iter().filter_map(|p| match p {
                Piece::Image { bytes, .. } => Some(bytes),
                _ => None,
            }))
    }

    /// Regular text with its top-left corner at `(x, y)`.
    pub fn text(text: &str, x: f32, y: f32, color: [u8; 4], size: f32) -> Self {
        Self::Text {
            text: text.to_string(),
            x,
            y,
            color,
            size,
            bold: false,
            align: 0.0,
            within: None,
        }
    }
}

/// What [`paint`] draws with. A widget with no bold text and no pictures leaves
/// those two out.
pub struct Pens<'a> {
    /// Rectangles, circles and lines.
    pub shapes: &'a mut DrawPaint,
    /// Text.
    pub text: &'a mut DrawText,
    /// Bold text; `None` writes it as the other.
    pub bold: Option<&'a mut DrawText>,
    /// Pictures; `None` draws none.
    pub picture: Option<&'a mut DrawPicture>,
}

#[derive(Live, LiveHook, LiveRegister)]
#[repr(C)]
pub struct DrawPaint {
    #[deref]
    pub draw_super: DrawQuad,
    #[live]
    pub kind: f32,
    #[live]
    pub fill: Vec4,
    #[live]
    pub stroke: Vec4,
    #[live]
    pub width: f32,
    #[live]
    pub radius: f32,
    #[live]
    pub p0: Vec2,
    #[live]
    pub p1: Vec2,
}

#[crawrad_note::note("paint-crawradpaintbox")]
#[derive(Live, LiveHook, Widget)]
pub struct CrawradPaintBox {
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
    #[live]
    draw_bold: DrawText,
    #[live]
    draw_picture: DrawPicture,
    #[rust]
    commands: Vec<Command>,
    #[live(false)]
    // Disabled controls refuse input; see `enabled::crawrad_disabled`.
    pub disabled: bool,
}

fn color(c: [u8; 4]) -> Vec4 {
    vec4(
        f32::from(c[0]) / 255.0,
        f32::from(c[1]) / 255.0,
        f32::from(c[2]) / 255.0,
        f32::from(c[3]) / 255.0,
    )
}

const NONE: Vec4 = Vec4 {
    x: 0.0,
    y: 0.0,
    z: 0.0,
    w: 0.0,
};

impl Widget for CrawradPaintBox {
    crate::crawrad_disabled!();

    fn handle_event(&mut self, _cx: &mut Cx, _event: &Event, _scope: &mut Scope) {}

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            // Invisible, skip draw.
            return DrawStep::done();
        }
        let area = cx.walk_turtle(walk);
        paint(
            cx,
            Pens {
                shapes: &mut self.draw_paint,
                text: &mut self.draw_text,
                bold: Some(&mut self.draw_bold),
                picture: Some(&mut self.draw_picture),
            },
            area.pos,
            &self.commands,
        );
        DrawStep::done()
    }
}

/// The left side of a line `width` wide drawn at `x`, and the text it shows: cut
/// with an ellipsis when it has less room than it needs.
pub fn place_text(
    text: &str,
    x: f64,
    align: f64,
    within: Option<f64>,
    mut width_of: impl FnMut(&str) -> f64,
) -> (f64, String) {
    let mut shown = text.to_string();
    if let Some(room) = within
        && width_of(text) > room
    {
        let kept = prefix_that_fits(text, room - width_of("…"), &mut width_of);
        shown = format!("{}…", kept.trim_end());
    }
    if align == 0.0 {
        return (x, shown);
    }
    (
        x + (within.unwrap_or(0.0) - width_of(&shown)) * align,
        shown,
    )
}

/// The left side of each piece of a row, `widths` wide, placed together in the
/// `w` points from `x` on. What does not fit goes over the right side.
pub fn place_row(widths: &[f64], x: f64, w: f64, align: f64) -> Vec<f64> {
    let spare = (w - widths.iter().sum::<f64>()).max(0.0);
    let mut left = x + spare * align;
    widths
        .iter()
        .map(|width| {
            let at = left;
            left += width;
            at
        })
        .collect()
}

/// The size of a line of `text` written with `pen`.
fn line_size(cx: &mut Cx2d, pen: &DrawText, text: &str) -> DVec2 {
    let line = pen.layout(cx, 0.0, 0.0, None, false, Align::default(), text);
    dvec2(
        f64::from(line.size_in_lpxs.width * pen.font_scale),
        f64::from(line.size_in_lpxs.height * pen.font_scale),
    )
}

/// The pen for a text of this weight, size and colour.
fn text_pen<'p>(
    regular: &'p mut DrawText,
    bold_pen: Option<&'p mut DrawText>,
    (bold, size, c): (bool, f32, [u8; 4]),
) -> &'p mut DrawText {
    let pen = match bold_pen {
        Some(pen) if bold => pen,
        _ => regular,
    };
    pen.color = color(c);
    pen.text_style.font_size = size;
    pen
}

/// Draws a picture of the atlas in `rect`.
fn draw_picture_at(
    cx: &mut Cx2d,
    pen: Option<&mut DrawPicture>,
    atlas: &mut PictureAtlas,
    bytes: &[u8],
    rect: Rect,
) {
    if let Some(pen) = pen
        && let Some([u, v, w, h]) = atlas.uv_of(bytes)
    {
        pen.uv = vec4(u, v, w, h);
        pen.draw_abs(cx, rect);
    }
}

/// Puts the pictures of `commands` in the atlas and shows it to `pen`.
fn load_pictures(
    cx: &mut Cx2d,
    pen: &mut DrawPicture,
    atlas: &mut PictureAtlas,
    commands: &[Command],
) {
    for bytes in commands.iter().flat_map(Command::pictures) {
        atlas.uv_of(bytes);
    }
    atlas.upload(cx);
    if let Some(texture) = atlas.texture() {
        pen.draw_vars.set_texture(0, texture);
    }
}

#[crawrad_note::note("paint-paint")]
pub fn paint(cx: &mut Cx2d, pens: Pens, origin: DVec2, commands: &[Command]) {
    let Pens {
        shapes: draw_paint,
        text: draw_text,
        bold: mut draw_bold,
        picture: mut draw_picture,
    } = pens;
    let at = |x: f32, y: f32| dvec2(origin.x + x as f64, origin.y + y as f64);
    let pictures = draw_picture.is_some() && commands.iter().any(|c| c.pictures().next().is_some());
    // Out of `cx` while it is used, because drawing needs `cx` too
    let mut atlas = PictureAtlas::default();
    if pictures && let Some(pen) = draw_picture.as_deref_mut() {
        atlas = std::mem::take(cx.global::<PictureAtlas>());
        load_pictures(cx, pen, &mut atlas, commands);
    }
    for c in commands {
        match c {
            Command::Rect {
                x,
                y,
                w,
                h,
                radius,
                fill,
                stroke,
            } => {
                draw_paint.kind = 0.0;
                draw_paint.radius = *radius;
                draw_paint.fill = fill.map_or(NONE, color);
                let (s, sw) = stroke.map_or((NONE, 0.0), |(c, w)| (color(c), w));
                draw_paint.stroke = s;
                draw_paint.width = sw;
                let r = Rect {
                    pos: at(*x, *y),
                    size: dvec2(*w as f64, *h as f64),
                };
                draw_paint.draw_abs(cx, r);
            }
            Command::Circle {
                x,
                y,
                r,
                fill,
                stroke,
            } => {
                draw_paint.kind = 1.0;
                draw_paint.fill = fill.map_or(NONE, color);
                let (s, sw) = stroke.map_or((NONE, 0.0), |(c, w)| (color(c), w));
                draw_paint.stroke = s;
                draw_paint.width = sw;
                let rect = Rect {
                    pos: at(x - r, y - r),
                    size: dvec2(2.0 * *r as f64, 2.0 * *r as f64),
                };
                draw_paint.draw_abs(cx, rect);
            }
            Command::Line {
                x0,
                y0,
                x1,
                y1,
                color: c,
                width,
            } => {
                // a quad around the segment, with room for its width
                let pad = width.max(1.0) + 1.0;
                let (lx, ly) = (x0.min(*x1) - pad, y0.min(*y1) - pad);
                let (hx, hy) = (x0.max(*x1) + pad, y0.max(*y1) + pad);
                draw_paint.kind = 2.0;
                draw_paint.stroke = color(*c);
                draw_paint.width = *width;
                draw_paint.p0 = vec2(x0 - lx, y0 - ly);
                draw_paint.p1 = vec2(x1 - lx, y1 - ly);
                let r = Rect {
                    pos: at(lx, ly),
                    size: dvec2((hx - lx) as f64, (hy - ly) as f64),
                };
                draw_paint.draw_abs(cx, r);
            }
            Command::Text {
                text,
                x,
                y,
                color: c,
                size,
                bold,
                align,
                within,
            } => {
                let pen = text_pen(draw_text, draw_bold.as_deref_mut(), (*bold, *size, *c));
                let room = within.map(f64::from);
                let (left, shown) = place_text(text, f64::from(*x), f64::from(*align), room, |t| {
                    line_size(cx, pen, t).x
                });
                pen.draw_abs(cx, dvec2(origin.x + left, origin.y + f64::from(*y)), &shown);
            }
            Command::Row {
                pieces,
                x,
                y,
                w,
                h,
                align,
            } => {
                let sizes: Vec<DVec2> = pieces
                    .iter()
                    .map(|p| match p {
                        Piece::Text {
                            text,
                            color,
                            size,
                            bold,
                        } => {
                            let style = (*bold, *size, *color);
                            let pen = text_pen(draw_text, draw_bold.as_deref_mut(), style);
                            line_size(cx, pen, text)
                        }
                        Piece::Image { w, h, .. } => dvec2(f64::from(*w), f64::from(*h)),
                        Piece::Space(w) => dvec2(f64::from(*w), 0.0),
                    })
                    .collect();
                let widths: Vec<f64> = sizes.iter().map(|s| s.x).collect();
                let lefts = place_row(&widths, f64::from(*x), f64::from(*w), f64::from(*align));
                for ((piece, size), left) in pieces.iter().zip(sizes).zip(lefts) {
                    let top = f64::from(*y) + (f64::from(*h) - size.y) / 2.0;
                    let pos = dvec2(origin.x + left, origin.y + top);
                    match piece {
                        Piece::Text {
                            text,
                            color,
                            size,
                            bold,
                        } => {
                            let style = (*bold, *size, *color);
                            text_pen(draw_text, draw_bold.as_deref_mut(), style)
                                .draw_abs(cx, pos, text);
                        }
                        Piece::Image { bytes, .. } => {
                            let rect = Rect { pos, size };
                            draw_picture_at(
                                cx,
                                draw_picture.as_deref_mut(),
                                &mut atlas,
                                bytes,
                                rect,
                            );
                        }
                        Piece::Space(_) => {}
                    }
                }
            }
            Command::Image { bytes, x, y, w, h } => {
                let rect = Rect {
                    pos: at(*x, *y),
                    size: dvec2(f64::from(*w), f64::from(*h)),
                };
                draw_picture_at(cx, draw_picture.as_deref_mut(), &mut atlas, bytes, rect);
            }
        }
    }
    if pictures {
        *cx.global::<PictureAtlas>() = atlas;
    }
}

impl CrawradPaintBoxRef {
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.visible = visible;
            inner.draw_paint.redraw(cx);
        }
    }

    #[crawrad_note::note("paint-crawradpaintboxref-set-commands")]
    pub fn set_commands(&self, cx: &mut Cx, commands: Vec<Command>) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.commands != commands
        {
            inner.commands = commands;
            inner.draw_paint.redraw(cx);
        }
    }
}

#[cfg(test)]
#[path = "test/paint/test.rs"]
mod tests;
