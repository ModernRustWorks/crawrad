//! **A PaintBox draws what its `OnPaint` drew**.
//!
//! The generated app runs the user's `OnPaint` against a `Canvas` (a list
//! of commands, the same text on both targets) and hands the commands here;
//! [`CrawradPaintBox`] draws them in its own box, every frame, until the next
//! set arrives. One shader draws the rectangles, circles and lines,
//! `DrawText` the text, and the pictures come from one atlas the boxes share.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use makepad_widgets::makepad_draw::cx_draw::CxDraw;
use makepad_widgets::makepad_draw::text::fonts::Fonts;
use makepad_widgets::makepad_draw::text::layouter::{
    BorrowedLayoutParams, LayoutOptions, Span, Style,
};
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
        // How much of a pixel is inside an edge so many points away, on the inner side
        fn covered(self, inside: float) -> float {
            let p = self.pos * self.rect_size;
            let point = length(vec2(length(dFdx(p)), length(dFdy(p)))) * 0.70710678;
            return clamp(inside / point + 0.5, 0.0, 1.0);
        }

        fn pixel(self) -> vec4 {
            let p = self.pos * self.rect_size;
            let half = self.rect_size * 0.5;
            let inside = 0.0;
            let whole = 0.0;
            if self.kind < 1.5 {
                // A rectangle, or a circle: one with corners as round as they can be
                let r = min(self.radius, min(half.x, half.y));
                if self.kind > 0.5 {
                    r = min(half.x, half.y);
                }
                let q = abs(p - half) - half + vec2(r, r);
                inside = r - min(max(q.x, q.y), 0.0) - length(max(q, vec2(0.0, 0.0)));
                whole = self.covered(inside);
                if r < 0.5 {
                    // The quad ends where the rectangle does: a line one point thin is whole
                    whole = 1.0;
                }
                let fill = vec4(self.fill.rgb * self.fill.a, self.fill.a);
                if self.width > 0.0 {
                    let edge = 1.0 - self.covered(inside - self.width);
                    let line = vec4(self.stroke.rgb * self.stroke.a, self.stroke.a) * edge;
                    fill = line + fill * (1.0 - line.a);
                }
                return fill * whole;
            }
            let along = self.p1 - self.p0;
            let part = clamp(dot(p - self.p0, along) / max(dot(along, along), 0.0001), 0.0, 1.0);
            let away = length(p - self.p0 - along * part);
            whole = self.covered(max(self.width, 1.0) * 0.5 - away);
            // Where two lines meet, each point belongs to one of them; what is on the very
            // border is of both, or a rounding could leave it to none
            if dot(p - self.p0, self.join0) < -0.01 {
                whole = 0.0;
            }
            if dot(self.join1, self.join1) > 0.0001 {
                if dot(p - self.p1, self.join1) > 0.01 {
                    whole = 0.0;
                }
            }
            return vec4(self.stroke.rgb * self.stroke.a, self.stroke.a) * whole;
        }
    }

    pub CrawradPaintBoxBase = {{CrawradPaintBox}} {}

    pub CrawradPaintBox = <CrawradPaintBoxBase> {
        width: Fill, height: Fill,
        draw_text: { color: #ffffff, text_style: <THEME_FONT_REGULAR> { font_size: 12.0 } }
        draw_bold: { color: #ffffff, text_style: <THEME_FONT_BOLD> { font_size: 12.0 } }
        draw_mono: { color: #ffffff, text_style: <THEME_FONT_REGULAR> {
            font_size: 12.0
            font_family: { latin = font("crate://self/resources/LiberationMono-Regular.ttf", 0.0, 0.0) }
        } }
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
        mono: bool,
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
        /// How much of it shows: 1 is all, 0 is nothing.
        alpha: f32,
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
        mono: bool,
    },
    /// A PNG or a JPEG.
    Image {
        /// The file's bytes.
        bytes: Arc<[u8]>,
        w: f32,
        h: f32,
        /// How much of it shows: 1 is all, 0 is nothing.
        alpha: f32,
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
            mono: false,
            align: 0.0,
            within: None,
        }
    }
}

/// What [`paint`] draws with. A widget with no bold or monospaced text and no
/// pictures leaves those out.
pub struct Pens<'a> {
    /// Rectangles, circles and lines.
    pub shapes: &'a mut DrawPaint,
    /// Text.
    pub text: &'a mut DrawText,
    /// Bold text; `None` writes it as the other.
    pub bold: Option<&'a mut DrawText>,
    /// Monospaced text; `None` writes it as the other.
    pub mono: Option<&'a mut DrawText>,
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
    /// Across the join with the line before; nothing when there is none.
    #[live]
    pub join0: Vec2,
    /// Across the join with the line after.
    #[live]
    pub join1: Vec2,
}

#[crawrad_note::note("paint-crawradpaintbox")]
#[derive(Live, Widget)]
pub struct CrawradPaintBox {
    #[visible]
    #[live(true)]
    // Visibility toggle.
    pub visible: bool,
    #[walk]
    walk: Walk,
    /// The whole box, where the pointer is looked for.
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
    draw_mono: DrawText,
    #[live]
    draw_picture: DrawPicture,
    #[rust]
    commands: Vec<Command>,
    /// The fonts of the three pens, regular, bold and monospaced, as Makepad names them.
    #[rust]
    families: [u64; 3],
    #[live(false)]
    // Disabled controls refuse input; see `enabled::crawrad_disabled`.
    pub disabled: bool,
}

impl LiveHook for CrawradPaintBox {
    fn after_apply(&mut self, _: &mut Cx, _: &mut Apply, index: usize, nodes: &[LiveNode]) {
        let pens = [
            live_id!(draw_text),
            live_id!(draw_bold),
            live_id!(draw_mono),
        ];
        for (family, pen) in self.families.iter_mut().zip(pens) {
            if let Some(name) = family_of(nodes, index, pen) {
                *family = name;
            }
        }
    }
}

/// The name Makepad gives to the fonts of `pen`: it is made of theirs, and the pen, that
/// has it, does not tell it.
fn family_of(nodes: &[LiveNode], index: usize, pen: LiveId) -> Option<u64> {
    let path = [pen, live_id!(text_style), live_id!(font_family)];
    let family = nodes.child_by_field_path(index, &path)?;
    let mut name = LiveId::seeded();
    let mut child = Some(family + 1);
    while let Some(at) = child {
        if let LiveValue::Font(font) = &nodes[at].value {
            name = name.id_append(font.to_live_id());
        }
        child = nodes.next_child(at);
    }
    Some(name.0)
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
        // A turtle of its own cuts what is drawn at the sides of the box
        cx.begin_turtle(walk, Layout::default());
        let origin = cx.turtle().rect().pos;
        paint(
            cx,
            Pens {
                shapes: &mut self.draw_paint,
                text: &mut self.draw_text,
                bold: Some(&mut self.draw_bold),
                mono: Some(&mut self.draw_mono),
                picture: Some(&mut self.draw_picture),
            },
            origin,
            &self.commands,
        );
        cx.end_turtle_with_area(&mut self.area);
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
pub(crate) fn line_size(cx: &mut Cx2d, pen: &DrawText, text: &str) -> DVec2 {
    let line = pen.layout(cx, 0.0, 0.0, None, false, Align::default(), text);
    dvec2(
        f64::from(line.size_in_lpxs.width * pen.font_scale),
        f64::from(line.size_in_lpxs.height * pen.font_scale),
    )
}

/// Writes a line of `text` at `at`, cut with an ellipsis when it is wider than `room`.
pub(crate) fn write_within(cx: &mut Cx2d, pen: &mut DrawText, at: DVec2, room: f64, text: &str) {
    let (_, shown) = place_text(text, at.x, 0.0, Some(room.max(0.0)), |t| {
        line_size(cx, pen, t).x
    });
    pen.draw_abs(cx, at, &shown);
}

/// The pens that write text, one for each face.
struct TextPens<'a> {
    regular: &'a mut DrawText,
    bold: Option<&'a mut DrawText>,
    mono: Option<&'a mut DrawText>,
}

impl TextPens<'_> {
    /// The pen for a text of this face, size and colour. A monospaced text has no bold.
    fn pick(&mut self, bold: bool, mono: bool, size: f32, c: [u8; 4]) -> &mut DrawText {
        let own = if mono {
            self.mono.as_deref_mut()
        } else if bold {
            self.bold.as_deref_mut()
        } else {
            None
        };
        let pen = own.unwrap_or(&mut *self.regular);
        pen.color = color(c);
        pen.text_style.font_size = size;
        pen
    }
}

/// Across the join of two lines drawn one after the other, when the second starts where the
/// first ends and both look the same; otherwise nothing. What is behind it is the first's.
///
/// Without it both ends would be drawn over each other, and their soft edges would show as
/// beads along a curve.
fn join(first: Option<&Command>, second: Option<&Command>) -> Vec2 {
    let none = vec2(0.0, 0.0);
    let (
        Some(Command::Line {
            x0,
            y0,
            x1,
            y1,
            color,
            width,
        }),
        Some(Command::Line {
            x0: x2,
            y0: y2,
            x1: x3,
            y1: y3,
            color: other,
            width: wide,
        }),
    ) = (first, second)
    else {
        return none;
    };
    if (x1, y1, color, width) != (x2, y2, other, wide) {
        return none;
    }
    let way = |x: f32, y: f32| {
        let long = x.hypot(y);
        (long > 0.0).then(|| vec2(x / long, y / long))
    };
    match (way(x1 - x0, y1 - y0), way(x3 - x2, y3 - y2)) {
        (Some(a), Some(b)) => vec2(a.x + b.x, a.y + b.y),
        _ => none,
    }
}

/// The pens of [`paint`], in the order they are drawn inside one layer.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ink {
    Shape,
    Picture,
    Regular,
    Bold,
    Mono,
}

/// Keeps what is painted later over what was painted before.
///
/// Makepad adds a shape to the last draw call of its shader, however far behind: a
/// text, a rectangle over it and another text came out with both texts under the
/// rectangle. So a new layer starts when a pen goes back to something drawn below the
/// last one, and each pen opens a draw call of its own in every layer.
#[derive(Default)]
struct Layers {
    opened: [bool; 5],
    /// 0 for shapes, 1 for pictures, 2 for text of any face.
    height: usize,
}

impl Layers {
    /// Whether `ink` has to open a draw call before it draws.
    fn opens(&mut self, ink: Ink) -> bool {
        let height = (ink as usize).min(Ink::Regular as usize);
        if height < self.height {
            self.opened = [false; 5];
        }
        self.height = height;
        !std::mem::replace(&mut self.opened[ink as usize], true)
    }

    fn enter(&mut self, cx: &mut Cx2d, ink: Ink, pen: &DrawVars) {
        if self.opens(ink) {
            cx.new_draw_call(pen);
        }
    }

    /// Writes `text` with `pen`, which is the one for `ink`.
    fn write(&mut self, cx: &mut Cx2d, ink: Ink, pen: &mut DrawText, pos: DVec2, text: &str) {
        if pen.draw_vars.texture_slots[0].is_none() {
            // A pen that never wrote does not have the font's texture yet, and the text
            // would not go to the draw call opened with it
            pen.draw_abs(cx, pos, " ");
        }
        self.enter(cx, ink, &pen.draw_vars);
        pen.draw_abs(cx, pos, text);
    }
}

fn ink_of(bold: bool, mono: bool) -> Ink {
    if mono {
        Ink::Mono
    } else if bold {
        Ink::Bold
    } else {
        Ink::Regular
    }
}

/// Draws a picture of the atlas in `rect`.
fn draw_picture_at(
    cx: &mut Cx2d,
    (pen, layers): (Option<&mut DrawPicture>, &mut Layers),
    atlas: &mut PictureAtlas,
    (bytes, alpha): (&[u8], f32),
    rect: Rect,
) {
    if let Some(pen) = pen
        && let Some([u, v, w, h]) = atlas.uv_of(bytes)
    {
        pen.uv = vec4(u, v, w, h);
        pen.alpha = alpha;
        layers.enter(cx, Ink::Picture, &pen.draw_vars);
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
        text: regular,
        bold,
        mono,
        picture: mut draw_picture,
    } = pens;
    let mut pens = TextPens {
        regular,
        bold,
        mono,
    };
    let mut layers = Layers::default();
    let at = |x: f32, y: f32| dvec2(origin.x + x as f64, origin.y + y as f64);
    let pictures = draw_picture.is_some() && commands.iter().any(|c| c.pictures().next().is_some());
    // Out of `cx` while it is used, because drawing needs `cx` too
    let mut atlas = PictureAtlas::default();
    if pictures && let Some(pen) = draw_picture.as_deref_mut() {
        atlas = std::mem::take(cx.global::<PictureAtlas>());
        load_pictures(cx, pen, &mut atlas, commands);
    }
    for (place, command) in commands.iter().enumerate() {
        match command {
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
                layers.enter(cx, Ink::Shape, &draw_paint.draw_vars);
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
                layers.enter(cx, Ink::Shape, &draw_paint.draw_vars);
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
                let pad = width.max(1.0) / 2.0 + 1.0;
                let (lx, ly) = (x0.min(*x1) - pad, y0.min(*y1) - pad);
                let (hx, hy) = (x0.max(*x1) + pad, y0.max(*y1) + pad);
                draw_paint.kind = 2.0;
                draw_paint.stroke = color(*c);
                draw_paint.width = *width;
                draw_paint.p0 = vec2(x0 - lx, y0 - ly);
                draw_paint.p1 = vec2(x1 - lx, y1 - ly);
                let before = place.checked_sub(1).and_then(|at| commands.get(at));
                draw_paint.join0 = join(before, Some(command));
                draw_paint.join1 = join(Some(command), commands.get(place + 1));
                let r = Rect {
                    pos: at(lx, ly),
                    size: dvec2((hx - lx) as f64, (hy - ly) as f64),
                };
                layers.enter(cx, Ink::Shape, &draw_paint.draw_vars);
                draw_paint.draw_abs(cx, r);
            }
            Command::Text {
                text,
                x,
                y,
                color: c,
                size,
                bold,
                mono,
                align,
                within,
            } => {
                let pen = pens.pick(*bold, *mono, *size, *c);
                let room = within.map(f64::from);
                let (left, shown) = place_text(text, f64::from(*x), f64::from(*align), room, |t| {
                    line_size(cx, pen, t).x
                });
                let pos = dvec2(origin.x + left, origin.y + f64::from(*y));
                layers.write(cx, ink_of(*bold, *mono), pen, pos, &shown);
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
                            mono,
                        } => {
                            let pen = pens.pick(*bold, *mono, *size, *color);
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
                            mono,
                        } => {
                            let pen = pens.pick(*bold, *mono, *size, *color);
                            layers.write(cx, ink_of(*bold, *mono), pen, pos, text);
                        }
                        Piece::Image { bytes, alpha, .. } => {
                            let rect = Rect { pos, size };
                            draw_picture_at(
                                cx,
                                (draw_picture.as_deref_mut(), &mut layers),
                                &mut atlas,
                                (bytes, *alpha),
                                rect,
                            );
                        }
                        Piece::Space(_) => {}
                    }
                }
            }
            Command::Image {
                bytes,
                x,
                y,
                w,
                h,
                alpha,
            } => {
                let rect = Rect {
                    pos: at(*x, *y),
                    size: dvec2(f64::from(*w), f64::from(*h)),
                };
                draw_picture_at(
                    cx,
                    (draw_picture.as_deref_mut(), &mut layers),
                    &mut atlas,
                    (bytes, *alpha),
                    rect,
                );
            }
        }
    }
    if pictures {
        *cx.global::<PictureAtlas>() = atlas;
    }
}

impl CrawradPaintBox {
    fn faces(&self) -> [TextFace; 3] {
        let pens = [&self.draw_text, &self.draw_bold, &self.draw_mono];
        [0, 1, 2].map(|face| (self.families[face], pens[face].font_scale))
    }

    /// How wide it writes a text: see [`CrawradPaintBoxRef::text_measure`].
    pub fn text_measure(&self, cx: &mut Cx) -> impl Fn(&str, f32, bool, bool) -> f32 + 'static {
        measure(cx, Some(self.faces()))
    }
}

/// A pen's fonts, as Makepad names them, and how much larger it writes.
type TextFace = (u64, f32);

/// Measures a line of text with one of these faces: regular, bold and monospaced.
fn measure(
    cx: &mut Cx,
    faces: Option<[TextFace; 3]>,
) -> impl Fn(&str, f32, bool, bool) -> f32 + 'static {
    CxDraw::lazy_construct_fonts(cx);
    let fonts = cx.get_global::<Rc<RefCell<Fonts>>>().clone();
    move |text, size, bold, mono| {
        let mut fonts = fonts.borrow_mut();
        let known = |family: u64| fonts.is_font_family_known(family.into());
        let Some([regular, thick, even]) =
            faces.filter(|faces| faces.iter().all(|(family, _)| known(*family)))
        else {
            return 0.0;
        };
        // As the pens are picked: a monospaced text has no bold
        let (family, scale) = match (mono, bold) {
            (true, _) => even,
            (false, true) => thick,
            (false, false) => regular,
        };
        let style = Style {
            font_family_id: family.into(),
            font_size_in_pts: size,
            color: None,
        };
        let line = fonts.get_or_layout(BorrowedLayoutParams {
            text,
            spans: &[Span {
                style,
                len: text.len(),
            }],
            options: LayoutOptions {
                wrap: false,
                ..LayoutOptions::default()
            },
        });
        line.size_in_lpxs.width * scale
    }
}

impl CrawradPaintBoxRef {
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.visible = visible;
            inner.redraw(cx);
        }
    }

    /// How wide this box writes a text: given it, its size in points, and whether it is
    /// bold and monospaced. It is what the box draws with, so what is measured fits.
    pub fn text_measure(&self, cx: &mut Cx) -> impl Fn(&str, f32, bool, bool) -> f32 + 'static {
        measure(cx, self.borrow().map(|inner| inner.faces()))
    }

    #[crawrad_note::note("paint-crawradpaintboxref-set-commands")]
    pub fn set_commands(&self, cx: &mut Cx, commands: Vec<Command>) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.commands != commands
        {
            inner.commands = commands;
            inner.redraw(cx);
        }
    }
}

#[cfg(test)]
#[path = "test/paint/test.rs"]
mod tests;
