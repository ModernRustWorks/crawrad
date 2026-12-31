//! What a PaintBox draws on, and what it drew.

mod path;
mod raster;

pub use path::{
    Gradient, GradientShape, LineCap, Path2d, PathDrawing, PathInk, PathLine, PathStep,
};
pub use raster::{Raster, RasterBox, rasterize};

/// One thing a PaintBox's `OnPaint` drew, in the order it drew it.
#[derive(Clone, Debug, PartialEq)]
pub enum PaintCommand {
    /// A rectangle (`radius` 0) or a rounded one; each part optional.
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        fill: Option<[u8; 4]>,
        stroke: Option<([u8; 4], f32)>,
    },
    /// A circle around `(x, y)`.
    Circle {
        x: f32,
        y: f32,
        r: f32,
        fill: Option<[u8; 4]>,
        stroke: Option<([u8; 4], f32)>,
    },
    /// A straight line.
    Line {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        color: [u8; 4],
        width: f32,
    },
    /// A line of text, its top at `y`.
    Text {
        text: String,
        x: f32,
        y: f32,
        color: [u8; 4],
        size: f32,
        bold: bool,
        mono: bool,
        align: TextAlign,
        /// The widest it may be, from `x` on; `None` is as wide as it is.
        within: Option<f32>,
    },
    /// A PNG or JPEG picture, stretched to the rectangle.
    Image {
        bytes: std::sync::Arc<[u8]>,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        /// How much of it shows: 1 is all, 0 is nothing.
        alpha: f32,
    },
    /// Pieces side by side, placed together in the rectangle.
    Row {
        pieces: Vec<RowPiece>,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        align: TextAlign,
    },
    /// A path, filled or as a line; so is a shape filled with a gradient.
    Path(PathDrawing),
}

/// One piece of a row, from left to right.
#[derive(Clone, Debug, PartialEq)]
pub enum RowPiece {
    /// Text.
    Text {
        text: String,
        color: [u8; 4],
        size: f32,
        bold: bool,
        mono: bool,
    },
    /// A PNG or JPEG picture.
    Image {
        bytes: std::sync::Arc<[u8]>,
        w: f32,
        h: f32,
        /// How much of it shows: 1 is all, 0 is nothing.
        alpha: f32,
    },
    /// Nothing, this wide.
    Space(f32),
}

/// Where a line of text is from the `x` it is drawn at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextAlign {
    /// It starts at `x`.
    #[default]
    Left,
    /// `x` is its middle.
    Center,
    /// It ends at `x`.
    Right,
}

type Measure = dyn Fn(&str, f32, bool, bool) -> f32;

/// How wide a text comes out where the box is drawn. Two canvases with the same drawing
/// are the same, whoever measures for them.
#[derive(Clone)]
struct Ruler(std::rc::Rc<Measure>);

impl Default for Ruler {
    /// A guess, for a canvas nobody draws: letters a little over half as wide as tall.
    fn default() -> Self {
        let guess = |text: &str, size: f32, _: bool, _: bool| {
            text.chars().count() as f32 * size * 4.0 / 3.0 * 0.55
        };
        Self(std::rc::Rc::new(guess))
    }
}

impl std::fmt::Debug for Ruler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Ruler")
    }
}

impl PartialEq for Ruler {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// **What a PaintBox's `OnPaint` draws on**: the box's own coordinates,
/// `(0, 0)` at its top-left corner. The names are the Canvas 2D ones —
/// `fill_rect`, `stroke_rect`, `move_to`, `line_to`, `fill_text`, `measure_text`,
/// `draw_image` — with
/// colours as red, green, blue and alpha bytes (a `Color` converts).
#[derive(Clone, Debug, PartialEq)]
pub struct Canvas {
    width: f32,
    height: f32,
    fill: [u8; 4],
    gradient: Option<Gradient>,
    stroke: [u8; 4],
    stroke_gradient: Option<Gradient>,
    line_width: f32,
    line_cap: LineCap,
    line_dash: (Vec<f32>, f32),
    font_size: f32,
    bold: bool,
    mono: bool,
    align: TextAlign,
    alpha: f32,
    pen: (f32, f32),
    row: Vec<RowPiece>,
    commands: Vec<PaintCommand>,
    ruler: Ruler,
}

impl Canvas {
    /// A blank canvas of the box's size: a white brush, a black pen one
    /// point wide, text at 12 points.
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            fill: [255, 255, 255, 255],
            gradient: None,
            stroke: [0, 0, 0, 255],
            stroke_gradient: None,
            line_width: 1.0,
            line_cap: LineCap::Round,
            line_dash: (Vec::new(), 0.0),
            font_size: 12.0,
            bold: false,
            mono: false,
            align: TextAlign::Left,
            alpha: 1.0,
            pen: (0.0, 0.0),
            row: Vec::new(),
            commands: Vec::new(),
            ruler: Ruler::default(),
        }
    }

    /// The box's width.
    pub fn width(&self) -> f32 {
        self.width
    }

    /// The box's height.
    pub fn height(&self) -> f32 {
        self.height
    }

    /// The colour fills and text use.
    pub fn set_fill_style(&mut self, color: impl Into<[u8; 4]>) {
        self.fill = color.into();
        self.gradient = None;
    }

    /// The gradient that fills use, until `set_fill_style` says a colour. A text stays in
    /// the colour there was.
    pub fn set_fill_gradient(&mut self, gradient: Gradient) {
        self.gradient = Some(gradient);
    }

    /// The colour outlines and lines use.
    pub fn set_stroke_style(&mut self, color: impl Into<[u8; 4]>) {
        self.stroke = color.into();
        self.stroke_gradient = None;
    }

    /// The gradient that outlines and lines use, until `set_stroke_style` says a colour.
    pub fn set_stroke_gradient(&mut self, gradient: Gradient) {
        self.stroke_gradient = Some(gradient);
    }

    /// How much of what is drawn from here on shows, pictures too: 1 is all of it,
    /// 0 is nothing.
    pub fn set_global_alpha(&mut self, alpha: f32) {
        self.alpha = alpha.clamp(0.0, 1.0);
    }

    /// `color` with the alpha that `set_global_alpha` asked for.
    fn faded(&self, [r, g, b, a]: [u8; 4]) -> [u8; 4] {
        [r, g, b, (f32::from(a) * self.alpha).round() as u8]
    }

    /// How wide outlines and lines are, in points.
    pub fn set_line_width(&mut self, width: f32) {
        self.line_width = width.max(0.0);
    }

    /// How the lines of `stroke_path` end.
    pub fn set_line_cap(&mut self, cap: LineCap) {
        self.line_cap = cap;
    }

    /// Dashes for `stroke_path`: how long each dash and each space are, one after the
    /// other, and how far into them the line starts. An empty list is a whole line.
    pub fn set_line_dash(&mut self, dash: &[f32], offset: f32) {
        self.line_dash = (dash.to_vec(), offset);
    }

    /// The size of the text `fill_text` writes, in points.
    pub fn set_font_size(&mut self, size: f32) {
        self.font_size = size.max(1.0);
    }

    /// Whether the text is bold from here on.
    pub fn set_font_bold(&mut self, bold: bool) {
        self.bold = bold;
    }

    /// Whether every character is as wide as the others from here on, for a clock
    /// or a counter that must not move. Monospaced text is never bold.
    pub fn set_font_mono(&mut self, mono: bool) {
        self.mono = mono;
    }

    /// Where the text is from the `x` it is drawn at, from here on.
    pub fn set_text_align(&mut self, align: TextAlign) {
        self.align = align;
    }

    /// A filled rectangle.
    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.fill_round_rect(x, y, w, h, 0.0);
    }

    /// A rectangle's outline.
    pub fn stroke_rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.stroke_round_rect(x, y, w, h, 0.0);
    }

    /// A filled rectangle with rounded corners.
    pub fn fill_round_rect(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32) {
        if self.gradient.is_some() {
            let mut path = Path2d::new();
            path.round_rect(x, y, w, h, radius);
            return self.fill_path(&path);
        }
        let fill = Some(self.faded(self.fill));
        self.commands.push(PaintCommand::Rect {
            x,
            y,
            w,
            h,
            radius,
            fill,
            stroke: None,
        });
    }

    /// A rounded rectangle's outline.
    pub fn stroke_round_rect(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32) {
        if self.stroke_gradient.is_some() {
            // The line of a rectangle is inside it
            let half = self.line_width / 2.0;
            let mut path = Path2d::new();
            let (w, h) = (w - self.line_width, h - self.line_width);
            path.round_rect(x + half, y + half, w, h, radius - half);
            return self.outline(&path);
        }
        let stroke = Some((self.faded(self.stroke), self.line_width));
        self.commands.push(PaintCommand::Rect {
            x,
            y,
            w,
            h,
            radius,
            fill: None,
            stroke,
        });
    }

    /// A filled circle.
    pub fn fill_circle(&mut self, x: f32, y: f32, r: f32) {
        if self.gradient.is_some() {
            let mut path = Path2d::new();
            path.ellipse(x, y, r, r);
            return self.fill_path(&path);
        }
        let fill = Some(self.faded(self.fill));
        self.commands.push(PaintCommand::Circle {
            x,
            y,
            r,
            fill,
            stroke: None,
        });
    }

    /// A circle's outline.
    pub fn stroke_circle(&mut self, x: f32, y: f32, r: f32) {
        if self.stroke_gradient.is_some() {
            let mut path = Path2d::new();
            let r = r - self.line_width / 2.0;
            path.ellipse(x, y, r, r);
            return self.outline(&path);
        }
        let stroke = Some((self.faded(self.stroke), self.line_width));
        self.commands.push(PaintCommand::Circle {
            x,
            y,
            r,
            fill: None,
            stroke,
        });
    }

    /// Fills a path with the colour or the gradient there is.
    pub fn fill_path(&mut self, path: &Path2d) {
        self.push_path(path, None, false);
    }

    /// Fills a path, where a part inside another is a hole in it.
    pub fn fill_path_with_holes(&mut self, path: &Path2d) {
        self.push_path(path, None, true);
    }

    /// Draws the line of a path, as wide as `set_line_width` says.
    pub fn stroke_path(&mut self, path: &Path2d) {
        let (dash, dash_offset) = self.line_dash.clone();
        let line = PathLine {
            width: self.line_width,
            cap: self.line_cap,
            dash,
            dash_offset,
        };
        self.push_path(path, Some(line), false);
    }

    /// The whole line of a shape that has no dashes: a rectangle, a circle, a straight line.
    fn outline(&mut self, path: &Path2d) {
        let line = PathLine {
            width: self.line_width,
            cap: LineCap::Round,
            dash: Vec::new(),
            dash_offset: 0.0,
        };
        self.push_path(path, Some(line), false);
    }

    fn push_path(&mut self, path: &Path2d, line: Option<PathLine>, holes: bool) {
        let (gradient, color) = if line.is_some() {
            (&self.stroke_gradient, self.stroke)
        } else {
            (&self.gradient, self.fill)
        };
        let ink = match gradient {
            Some(gradient) => PathInk::Gradient(gradient.clone()),
            None => PathInk::Color(color),
        };
        self.commands.push(PaintCommand::Path(PathDrawing {
            path: path.clone(),
            ink,
            alpha: self.alpha,
            line,
            holes,
        }));
    }

    /// Moves the pen without drawing.
    pub fn move_to(&mut self, x: f32, y: f32) {
        self.pen = (x, y);
    }

    /// A line from the pen to `(x, y)`, where the pen then stays.
    pub fn line_to(&mut self, x: f32, y: f32) {
        let (x0, y0) = self.pen;
        if self.stroke_gradient.is_some() {
            let mut path = Path2d::new();
            path.move_to(x0, y0);
            path.line_to(x, y);
            self.pen = (x, y);
            return self.outline(&path);
        }
        let (color, width) = (self.faded(self.stroke), self.line_width);
        self.commands.push(PaintCommand::Line {
            x0,
            y0,
            x1: x,
            y1: y,
            color,
            width,
        });
        self.pen = (x, y);
    }

    /// Text in the fill colour, its top at `y`; `x` is its left side, or what
    /// `set_text_align` says.
    pub fn fill_text(&mut self, text: &str, x: f32, y: f32) {
        self.push_text(text, x, y, None);
    }

    /// Text aligned between `x` and `x + w`, ending in "…" when it is wider.
    pub fn fill_text_within(&mut self, text: &str, x: f32, y: f32, w: f32) {
        self.push_text(text, x, y, Some(w.max(0.0)));
    }

    /// How wide `fill_text` would write `text` with the size and the face there are now:
    /// where the next word goes, and which one the pointer is on.
    pub fn measure_text(&self, text: &str) -> f32 {
        (self.ruler.0)(text, self.font_size, self.bold, self.mono)
    }

    /// Has `measure` answer `measure_text`: it is given the text, its size in points, and
    /// whether it is bold and monospaced. Who draws the box says it before `OnPaint`.
    pub fn set_text_measure(&mut self, measure: impl Fn(&str, f32, bool, bool) -> f32 + 'static) {
        self.ruler = Ruler(std::rc::Rc::new(measure));
    }

    /// A PNG or JPEG picture, stretched to the rectangle.
    pub fn draw_image(
        &mut self,
        bytes: impl Into<std::sync::Arc<[u8]>>,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) {
        self.commands.push(PaintCommand::Image {
            bytes: bytes.into(),
            x,
            y,
            w,
            h,
            alpha: self.alpha,
        });
    }

    /// Adds text to the row being made, in the current colour, size and weight.
    pub fn row_text(&mut self, text: &str) {
        let (color, size, bold, mono) =
            (self.faded(self.fill), self.font_size, self.bold, self.mono);
        self.row.push(RowPiece::Text {
            text: text.to_string(),
            color,
            size,
            bold,
            mono,
        });
    }

    /// Adds a PNG or JPEG picture to the row being made.
    pub fn row_image(&mut self, bytes: impl Into<std::sync::Arc<[u8]>>, w: f32, h: f32) {
        self.row.push(RowPiece::Image {
            bytes: bytes.into(),
            w,
            h,
            alpha: self.alpha,
        });
    }

    /// Adds room between two pieces of the row being made.
    pub fn row_space(&mut self, w: f32) {
        self.row.push(RowPiece::Space(w));
    }

    /// Draws the row: its pieces side by side, each in the middle of the
    /// rectangle's height, and the whole of them where `set_text_align` says.
    pub fn draw_row(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let (pieces, align) = (std::mem::take(&mut self.row), self.align);
        self.commands.push(PaintCommand::Row {
            pieces,
            x,
            y,
            w,
            h,
            align,
        });
    }

    fn push_text(&mut self, text: &str, x: f32, y: f32, within: Option<f32>) {
        self.commands.push(PaintCommand::Text {
            text: text.to_string(),
            x,
            y,
            color: self.faded(self.fill),
            size: self.font_size,
            bold: self.bold,
            mono: self.mono,
            align: self.align,
            within,
        });
    }

    /// What was drawn, in order.
    pub fn commands(&self) -> &[PaintCommand] {
        &self.commands
    }
}
