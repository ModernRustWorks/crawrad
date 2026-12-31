//! **Paths turned into a picture**, with soft edges, at the pixels of the screen.
//!
//! The same for every framework, so a drawing looks the same in all of them.

use super::path::{GradientShape, LineCap, PathDrawing, PathInk, PathStep};
use tiny_skia::{
    Color, FillRule, GradientStop, LineJoin, LinearGradient, Paint, Path, PathBuilder, Pixmap,
    Point, RadialGradient, Shader, SpreadMode, Stroke, StrokeDash, Transform,
};

/// The largest side of a picture, in pixels: what every graphics card takes.
const LARGEST: f32 = 8192.0;

/// Where the box of a drawing is, and how many pixels of the screen it has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RasterBox {
    /// Its width and height, in points. What is outside is not drawn.
    pub size: (f32, f32),
    /// How many pixels there are in a point.
    pub scale: f32,
    /// Where its corner is in the pixel it falls on, from 0 to 1.
    pub corner: (f32, f32),
}

/// A picture of some paths.
#[derive(Clone, Debug, PartialEq)]
pub struct Raster {
    /// Its left side, in pixels from the pixel the corner of the box falls on.
    pub left: usize,
    /// Its top, in pixels.
    pub top: usize,
    /// How wide it is, in pixels.
    pub width: usize,
    /// How tall it is, in pixels.
    pub height: usize,
    /// Red, green, blue and alpha of each pixel, the colours already multiplied by it.
    pub pixels: Vec<u8>,
}

/// Draws `drawings`, one over the other. `None` when nothing of them is in the box.
///
/// # Examples
///
/// ```
/// use crawrad_runtime::painting::{Canvas, PaintCommand, Path2d, RasterBox, rasterize};
///
/// let mut square = Path2d::new();
/// square.rect(2.0, 2.0, 4.0, 4.0);
/// let mut canvas = Canvas::new(10.0, 10.0);
/// canvas.set_fill_style([255, 0, 0, 255]);
/// canvas.fill_path(&square);
/// let drawings: Vec<_> = canvas
///     .commands()
///     .iter()
///     .filter_map(|c| match c {
///         PaintCommand::Path(drawing) => Some(drawing),
///         _ => None,
///     })
///     .collect();
/// let place = RasterBox { size: (10.0, 10.0), scale: 2.0, corner: (0.0, 0.0) };
/// let picture = rasterize(&drawings, place).expect("it is in the box");
/// let middle = (picture.height / 2 * picture.width + picture.width / 2) * 4;
/// assert_eq!(picture.pixels[middle..middle + 4], [255, 0, 0, 255]);
/// ```
pub fn rasterize(drawings: &[&PathDrawing], place: RasterBox) -> Option<Raster> {
    let RasterBox {
        size,
        scale,
        corner,
    } = place;
    let ready: Vec<(&PathDrawing, Path)> = drawings
        .iter()
        .filter_map(|drawing| Some((*drawing, built(drawing)?)))
        .collect();
    let (mut from, mut to) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    for (drawing, path) in &ready {
        // The ends of a square line reach further than half of its width
        let room = drawing.line.as_ref().map_or(0.0, |line| line.width);
        let bounds = path.bounds();
        from = [
            from[0].min(bounds.left() - room),
            from[1].min(bounds.top() - room),
        ];
        to = [
            to[0].max(bounds.right() + room),
            to[1].max(bounds.bottom() + room),
        ];
    }
    let pixels = |low: f32, high: f32, size: f32, corner: f32| {
        let low = (low.max(0.0) * scale + corner).floor();
        let high = (high.min(size) * scale + corner).ceil();
        // Not a number, nothing, or outside the box
        (high > low && high.is_finite()).then(|| (low as usize, (high - low).min(LARGEST) as u32))
    };
    let (left, width) = pixels(from[0], to[0], size.0, corner.0)?;
    let (top, height) = pixels(from[1], to[1], size.1, corner.1)?;
    let mut picture = Pixmap::new(width, height)?;
    let place = Transform::from_row(
        scale,
        0.0,
        0.0,
        scale,
        corner.0 - left as f32,
        corner.1 - top as f32,
    );
    for (drawing, path) in &ready {
        draw(&mut picture, drawing, path, place);
    }
    Some(Raster {
        left,
        top,
        width: width as usize,
        height: height as usize,
        pixels: picture.take(),
    })
}

fn draw(picture: &mut Pixmap, drawing: &PathDrawing, path: &Path, place: Transform) {
    let Some(shader) = shader(&drawing.ink, drawing.alpha) else {
        return;
    };
    let paint = Paint {
        shader,
        ..Paint::default()
    };
    match &drawing.line {
        None => {
            let rule = if drawing.holes {
                FillRule::EvenOdd
            } else {
                FillRule::Winding
            };
            picture.fill_path(path, &paint, rule, place, None);
        }
        Some(line) => {
            // An odd number of dashes goes round twice, as in Canvas 2D
            let mut dash = line.dash.clone();
            if dash.len() % 2 == 1 {
                dash.extend_from_within(..);
            }
            let stroke = Stroke {
                width: line.width,
                line_cap: match line.cap {
                    LineCap::Round => tiny_skia::LineCap::Round,
                    LineCap::Butt => tiny_skia::LineCap::Butt,
                    LineCap::Square => tiny_skia::LineCap::Square,
                },
                line_join: LineJoin::Round,
                dash: StrokeDash::new(dash, line.dash_offset),
                ..Stroke::default()
            };
            picture.stroke_path(path, &paint, &stroke, place, None);
        }
    }
}

/// `None` when there is nothing to draw: no steps, no width, or a number that is not one.
fn built(drawing: &PathDrawing) -> Option<Path> {
    if drawing.line.as_ref().is_some_and(|line| line.width <= 0.0) {
        return None;
    }
    let mut path = PathBuilder::new();
    for step in drawing.path.steps() {
        match *step {
            PathStep::Move([x, y]) => path.move_to(x, y),
            PathStep::Line([x, y]) => path.line_to(x, y),
            PathStep::Quad([a, b], [x, y]) => path.quad_to(a, b, x, y),
            PathStep::Cubic([a, b], [c, d], [x, y]) => path.cubic_to(a, b, c, d, x, y),
            PathStep::Close => path.close(),
        }
    }
    path.finish()
}

fn shader(ink: &PathInk, alpha: f32) -> Option<Shader<'static>> {
    let color = |[r, g, b, a]: [u8; 4]| {
        let mut color = Color::from_rgba8(r, g, b, a);
        color.apply_opacity(alpha);
        color
    };
    let gradient = match ink {
        PathInk::Color(c) => return Some(Shader::SolidColor(color(*c))),
        PathInk::Gradient(gradient) => gradient,
    };
    let stops: Vec<GradientStop> = gradient
        .stops()
        .iter()
        .map(|(at, c)| GradientStop::new(*at, color(*c)))
        .collect();
    let last = gradient.stops().last()?.1;
    let point = |[x, y]: [f32; 2]| Point::from_xy(x, y);
    let made = match gradient.shape() {
        GradientShape::Linear(from, to) => LinearGradient::new(
            point(from),
            point(to),
            stops,
            SpreadMode::Pad,
            Transform::identity(),
        ),
        GradientShape::Radial(centre, r) => RadialGradient::new(
            point(centre),
            point(centre),
            r,
            stops,
            SpreadMode::Pad,
            Transform::identity(),
        ),
    };
    // One with no length is all past its end
    Some(made.unwrap_or(Shader::SolidColor(color(last))))
}

#[cfg(test)]
#[path = "../test/raster/test.rs"]
mod tests;
