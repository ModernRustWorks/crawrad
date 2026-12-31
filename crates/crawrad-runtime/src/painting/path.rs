//! **Shapes of your own**: a path of lines and curves, and the gradient that fills it.

use std::f32::consts::{FRAC_PI_2, TAU};

/// One step of a [`Path2d`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathStep {
    /// Starts somewhere else, with nothing drawn on the way.
    Move([f32; 2]),
    /// A straight line.
    Line([f32; 2]),
    /// A curve pulled by one point: the point, then where it ends.
    Quad([f32; 2], [f32; 2]),
    /// A curve pulled by two points: both, then where it ends.
    Cubic([f32; 2], [f32; 2], [f32; 2]),
    /// A line back to where this part started.
    Close,
}

/// **A shape made of lines and curves**, for `Canvas::fill_path` and
/// `Canvas::stroke_path`. The names are the ones of Canvas 2D; angles are in radians,
/// clockwise, and 0 points to the right.
///
/// # Examples
///
/// ```
/// use crawrad_runtime::painting::{Canvas, Path2d};
///
/// let mut leaf = Path2d::new();
/// leaf.move_to(50.0, 10.0);
/// leaf.quadratic_curve_to(90.0, 50.0, 50.0, 90.0);
/// leaf.quadratic_curve_to(10.0, 50.0, 50.0, 10.0);
/// leaf.close_path();
///
/// let mut canvas = Canvas::new(100.0, 100.0);
/// canvas.set_fill_style([40, 160, 80, 255]);
/// canvas.fill_path(&leaf);
/// canvas.fill_path(&leaf.rotated(0.5, 50.0, 50.0));
/// assert_eq!(canvas.commands().len(), 2);
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path2d {
    steps: Vec<PathStep>,
}

impl Path2d {
    /// A path with nothing in it.
    pub fn new() -> Self {
        Self::default()
    }

    /// The path through `points`, in straight lines and closed.
    pub fn polygon(points: &[(f32, f32)]) -> Self {
        let mut path = Self::new();
        for &(x, y) in points {
            path.line_to(x, y);
        }
        path.close_path();
        path
    }

    /// Goes to `(x, y)` without drawing.
    pub fn move_to(&mut self, x: f32, y: f32) {
        self.steps.push(PathStep::Move([x, y]));
    }

    /// A straight line to `(x, y)`; in an empty path it is where it starts.
    pub fn line_to(&mut self, x: f32, y: f32) {
        let step = if self.steps.is_empty() {
            PathStep::Move([x, y])
        } else {
            PathStep::Line([x, y])
        };
        self.steps.push(step);
    }

    /// A curve to `(x, y)`, pulled by `(cx, cy)`.
    pub fn quadratic_curve_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.start(cx, cy);
        self.steps.push(PathStep::Quad([cx, cy], [x, y]));
    }

    /// A curve to `(x, y)`, pulled by two points: it leaves towards the first and
    /// arrives from the second.
    pub fn bezier_curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.start(ax, ay);
        self.steps.push(PathStep::Cubic([ax, ay], [bx, by], [x, y]));
    }

    /// Part of a circle around `(x, y)`, from the angle `from` to `to`; with `to` before
    /// `from` it goes the other way round. A line joins it to what there was before.
    pub fn arc(&mut self, x: f32, y: f32, r: f32, from: f32, to: f32) {
        self.elliptic(x, y, r, r, from, to);
    }

    /// A whole ellipse around `(x, y)`, as a part of its own.
    pub fn ellipse(&mut self, x: f32, y: f32, rx: f32, ry: f32) {
        self.move_to(x + rx, y);
        self.elliptic(x, y, rx, ry, 0.0, TAU);
        self.close_path();
    }

    /// A rectangle, as a part of its own.
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.move_to(x, y);
        self.line_to(x + w, y);
        self.line_to(x + w, y + h);
        self.line_to(x, y + h);
        self.close_path();
    }

    /// A rectangle with rounded corners, as a part of its own.
    pub fn round_rect(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32) {
        let r = radius.min(w / 2.0).min(h / 2.0).max(0.0);
        if r == 0.0 {
            return self.rect(x, y, w, h);
        }
        self.move_to(x + r, y);
        let corners = [
            (x + w - r, y + r, -FRAC_PI_2),
            (x + w - r, y + h - r, 0.0),
            (x + r, y + h - r, FRAC_PI_2),
            (x + r, y + r, 2.0 * FRAC_PI_2),
        ];
        for (cx, cy, from) in corners {
            self.arc(cx, cy, r, from, from + FRAC_PI_2);
        }
        self.close_path();
    }

    /// A line back to where this part started.
    pub fn close_path(&mut self) {
        if !self.steps.is_empty() {
            self.steps.push(PathStep::Close);
        }
    }

    /// The same path, `x` to the right and `y` down.
    pub fn translated(&self, x: f32, y: f32) -> Self {
        self.moved(|[px, py]| [px + x, py + y])
    }

    /// The same path turned by `angle` around `(cx, cy)`, clockwise.
    pub fn rotated(&self, angle: f32, cx: f32, cy: f32) -> Self {
        let (sin, cos) = angle.sin_cos();
        self.moved(|[x, y]| {
            let (x, y) = (x - cx, y - cy);
            [cx + x * cos - y * sin, cy + x * sin + y * cos]
        })
    }

    /// The same path `x` times as wide and `y` times as tall, with `(cx, cy)` where it is.
    pub fn scaled(&self, x: f32, y: f32, cx: f32, cy: f32) -> Self {
        self.moved(|[px, py]| [cx + (px - cx) * x, cy + (py - cy) * y])
    }

    /// Its steps, in order.
    pub fn steps(&self) -> &[PathStep] {
        &self.steps
    }

    /// Whether there is nothing in it.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// A curve with nothing before it starts at its own first point.
    fn start(&mut self, x: f32, y: f32) {
        if self.steps.is_empty() {
            self.move_to(x, y);
        }
    }

    /// Part of an ellipse, in curves of a quarter of a turn or less.
    fn elliptic(&mut self, x: f32, y: f32, rx: f32, ry: f32, from: f32, to: f32) {
        let turn = (to - from).clamp(-TAU, TAU);
        let on = |angle: f32| [x + rx * angle.cos(), y + ry * angle.sin()];
        let [sx, sy] = on(from);
        self.line_to(sx, sy);
        // An angle that is not a number gives no pieces: its first point already says it
        let pieces = (turn.abs() / FRAC_PI_2).ceil() as usize;
        let step = turn / pieces.max(1) as f32;
        let pull = 4.0 / 3.0 * (step / 4.0).tan();
        for piece in 0..pieces {
            let (a, b) = (from + step * piece as f32, from + step * (piece + 1) as f32);
            let ([ax, ay], [bx, by]) = (on(a), on(b));
            self.steps.push(PathStep::Cubic(
                [ax - rx * a.sin() * pull, ay + ry * a.cos() * pull],
                [bx + rx * b.sin() * pull, by - ry * b.cos() * pull],
                [bx, by],
            ));
        }
    }

    fn moved(&self, place: impl Fn([f32; 2]) -> [f32; 2]) -> Self {
        let steps = self
            .steps
            .iter()
            .map(|step| match *step {
                PathStep::Move(to) => PathStep::Move(place(to)),
                PathStep::Line(to) => PathStep::Line(place(to)),
                PathStep::Quad(a, to) => PathStep::Quad(place(a), place(to)),
                PathStep::Cubic(a, b, to) => PathStep::Cubic(place(a), place(b), place(to)),
                PathStep::Close => PathStep::Close,
            })
            .collect();
        Self { steps }
    }
}

/// Where a [`Gradient`] goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GradientShape {
    /// Along the line from the first point to the second.
    Linear([f32; 2], [f32; 2]),
    /// From a centre to a circle so far from it.
    Radial([f32; 2], f32),
}

/// **Colours that turn into one another**, for `Canvas::set_fill_gradient`. Before the
/// first colour and after the last, it stays the same.
///
/// # Examples
///
/// ```
/// use crawrad_runtime::painting::{Canvas, Gradient};
///
/// let sky = Gradient::linear(0.0, 0.0, 0.0, 80.0)
///     .stop(0.0, [20, 40, 90, 255])
///     .stop(1.0, [250, 160, 90, 255]);
/// let mut canvas = Canvas::new(200.0, 80.0);
/// canvas.set_fill_gradient(sky);
/// canvas.fill_rect(0.0, 0.0, 200.0, 80.0);
/// assert_eq!(canvas.commands().len(), 1);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Gradient {
    shape: GradientShape,
    stops: Vec<(f32, [u8; 4])>,
}

impl Gradient {
    /// From `(x0, y0)` to `(x1, y1)`.
    pub fn linear(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self::of(GradientShape::Linear([x0, y0], [x1, y1]))
    }

    /// From `(x, y)` to a circle `r` away.
    pub fn radial(x: f32, y: f32, r: f32) -> Self {
        Self::of(GradientShape::Radial([x, y], r))
    }

    fn of(shape: GradientShape) -> Self {
        Self {
            shape,
            stops: Vec::new(),
        }
    }

    /// Adds a colour: `at` is 0 where the gradient starts and 1 where it ends.
    #[must_use]
    pub fn stop(mut self, at: f32, color: impl Into<[u8; 4]>) -> Self {
        let at = if at.is_nan() { 0.0 } else { at.clamp(0.0, 1.0) };
        let place = self.stops.partition_point(|(other, _)| *other <= at);
        self.stops.insert(place, (at, color.into()));
        self
    }

    /// Where it goes.
    pub fn shape(&self) -> GradientShape {
        self.shape
    }

    /// Its colours, from the start to the end.
    pub fn stops(&self) -> &[(f32, [u8; 4])] {
        &self.stops
    }
}

/// How a line drawn by `Canvas::stroke_path` ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineCap {
    /// In half a circle, past the last point.
    #[default]
    Round,
    /// Flat, at the last point.
    Butt,
    /// Flat, half of its width past the last point.
    Square,
}

/// How the line of a path is.
#[derive(Clone, Debug, PartialEq)]
pub struct PathLine {
    /// How wide it is.
    pub width: f32,
    /// How it ends.
    pub cap: LineCap,
    /// How long each dash and each space are, one after the other; empty is a whole line.
    pub dash: Vec<f32>,
    /// How far into the dashes it starts.
    pub dash_offset: f32,
}

/// What a path is painted with.
#[derive(Clone, Debug, PartialEq)]
pub enum PathInk {
    /// One colour.
    Color([u8; 4]),
    /// A gradient.
    Gradient(Gradient),
}

/// A path as it was drawn: filled, or as a line.
#[derive(Clone, Debug, PartialEq)]
pub struct PathDrawing {
    /// Its lines and curves.
    pub path: Path2d,
    /// What it is painted with.
    pub ink: PathInk,
    /// How much of it shows: 1 is all, 0 is nothing.
    pub alpha: f32,
    /// The line; `None` fills the path.
    pub line: Option<PathLine>,
    /// Whether a part inside another is a hole, whichever way each one goes round.
    pub holes: bool,
}

#[cfg(test)]
#[path = "../test/path/test.rs"]
mod tests;
