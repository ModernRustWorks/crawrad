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
use crate::raster::{Rasters, paths_together};
pub use crate::shapes::DrawPaint;
pub use crate::shapes::DrawRaster;
use crate::shapes::color;
use crawrad_runtime::painting::PathDrawing;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;
    use makepad_draw::shader::std::*;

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
    /// Part of a circle, or of a ring, from the angle `from` to `to`: in radians,
    /// clockwise, and 0 is at the top.
    Slice {
        x: f32,
        y: f32,
        r: f32,
        /// How far from the centre it starts; 0 is at the centre.
        hole: f32,
        from: f32,
        to: f32,
        color: [u8; 4],
    },
    /// What is between the line from `(x0, y0)` to `(x1, y1)` and the one from
    /// `(x0, base0)` to `(x1, base1)`.
    Fill {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        base0: f32,
        base1: f32,
        color: [u8; 4],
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
    /// A path, filled or as a line.
    Path(PathDrawing),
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

    /// The box a shape takes and its colour; `None` for a text and a picture.
    pub(crate) fn bounds(&self) -> Option<(Rect, [u8; 4])> {
        let (x0, y0, x1, y1, color) = match self {
            Self::Rect {
                x, y, w, h, fill, ..
            } => (*x, *y, x + w, y + h, (*fill)?),
            Self::Circle { x, y, r, fill, .. } => (x - r, y - r, x + r, y + r, (*fill)?),
            Self::Slice { x, y, r, color, .. } => (x - r, y - r, x + r, y + r, *color),
            Self::Line {
                x0,
                y0,
                x1,
                y1,
                color,
                width,
            } => {
                let half = width / 2.0;
                (
                    x0.min(*x1) - half,
                    y0.min(*y1) - half,
                    x0.max(*x1) + half,
                    y0.max(*y1) + half,
                    *color,
                )
            }
            Self::Fill {
                x0,
                y0,
                x1,
                y1,
                base0,
                base1,
                color,
            } => (
                *x0,
                y0.min(*y1).min(*base0).min(*base1),
                *x1,
                y0.max(*y1).max(*base0).max(*base1),
                *color,
            ),
            _ => return None,
        };
        let size = dvec2(f64::from(x1 - x0), f64::from(y1 - y0));
        let pos = dvec2(f64::from(x0), f64::from(y0));
        Some((Rect { pos, size }, color))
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
    /// Paths, and where their pictures are kept; `None` draws none.
    pub paths: Option<(&'a mut DrawRaster, &'a mut Rasters)>,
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
    #[live]
    draw_raster: DrawRaster,
    #[rust]
    rasters: Rasters,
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
        let Rect { pos: origin, size } = cx.turtle().rect();
        self.rasters.begin(size);
        paint(
            cx,
            Pens {
                shapes: &mut self.draw_paint,
                text: &mut self.draw_text,
                bold: Some(&mut self.draw_bold),
                mono: Some(&mut self.draw_mono),
                picture: Some(&mut self.draw_picture),
                paths: Some((&mut self.draw_raster, &mut self.rasters)),
            },
            origin,
            &self.commands,
        );
        self.rasters.end();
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

    /// As [`Self::enter`], for a picture with a texture nothing else has: it shares its
    /// draw call with none, and the next picture goes over it.
    fn enter_alone(&mut self, cx: &mut Cx2d, pen: &DrawVars) {
        self.opens(Ink::Picture);
        cx.new_draw_call(pen);
        self.opened[Ink::Picture as usize] = false;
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
        mut paths,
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
    // Paths one after the other are one picture, drawn where the first of them is
    let mut drawn = 0;
    for (place, command) in commands.iter().enumerate() {
        match command {
            Command::Path(_) if place < drawn => {}
            Command::Path(_) => {
                let together = &commands[place..][..paths_together(&commands[place..])];
                drawn = place + together.len();
                let scale = cx.current_dpi_factor();
                if let Some((pen, rasters)) = paths.as_mut()
                    && let Some((texture, rect)) = rasters.picture(cx, together, origin, scale)
                {
                    pen.draw_vars.set_texture(0, &texture);
                    layers.enter_alone(cx, &pen.draw_vars);
                    pen.draw_abs(cx, rect);
                }
            }
            Command::Rect { .. }
            | Command::Circle { .. }
            | Command::Line { .. }
            | Command::Slice { .. }
            | Command::Fill { .. } => {
                let before = place.checked_sub(1).and_then(|at| commands.get(at));
                if let Some(rect) = draw_paint.shape(command, before, commands.get(place + 1)) {
                    layers.enter(cx, Ink::Shape, &draw_paint.draw_vars);
                    draw_paint.draw_abs(cx, rect.translate(origin));
                }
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
