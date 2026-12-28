//! Makepad Label component, drawn on the canvas.

use crawrad_ir::Value;
use crawrad_runtime::grid::wrap_text;
use makepad_widgets::{DVec2, Rect, dvec2};

use crate::MakepadCtl;
use crate::canvas::Brush;
use crate::components::comum::sem_acelerador;
use crate::components::{ComponentDrawing, Scene, own_color, text_color};
use crawrad_note::note;

#[note("components-label-classe")]
pub const CLASSE: &str = "Label";

#[note("components-label-desenho")]
pub struct Desenho;

impl ComponentDrawing for Desenho {
    fn class_name(&self) -> &'static str {
        CLASSE
    }

    // The label has no box: it is loose text over the form paper, and
    // therefore writes across the entire rectangle, without indent.
    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, _scene: &Scene) {
        if let Some(fill) = own_color(c) {
            p.rounded_box(r, fill, fill, 0.0);
        }
        let is_on = |key: &str| matches!(c.props.get(key), Some(Value::Bool(true)));
        // the app breaks the text only in a box of a fixed size
        if is_on("word_wrap") && !is_on("auto_size") {
            write_wrapped(p, c, r);
            return;
        }
        let size = p.measure(&sem_acelerador(&c.text));
        let line = placed(r, size, choice(c, "alignment"), choice(c, "layout"));
        p.write_caption(line, &c.text, text_color(c), false);
    }
}

/// The value of an enum property, or nothing for its default.
fn choice<'a>(c: &'a MakepadCtl, key: &str) -> &'a str {
    match c.props.get(key) {
        Some(Value::Enum(v) | Value::Str(v)) => v,
        _ => "",
    }
}

/// Where a text of `size` sits in the box, as `Alignment` and `Layout` say:
/// the same two fractions the running app hands to Makepad.
fn placed(r: Rect, size: DVec2, alignment: &str, layout: &str) -> Rect {
    let (ax, ay) = crate::label::align_of(alignment, layout);
    let size = dvec2(size.x.min(r.size.x), size.y.min(r.size.y));
    Rect {
        pos: r.pos + dvec2((r.size.x - size.x) * ax, (r.size.y - size.y) * ay),
        // a hair more than measured, or rounding would cut the last letter
        size: dvec2((size.x + 0.5).min(r.size.x), size.y),
    }
}

fn write_wrapped(p: &mut Brush, c: &MakepadCtl, r: Rect) {
    let text = sem_acelerador(&c.text);
    let line_h = p.measure("M").y.max(1.0);
    let most = (r.size.y / line_h).floor().max(1.0) as usize;
    let lines = wrap_text(&text, r.size.x, most, false, |t| p.measure(t).x);
    let block = placed(
        r,
        dvec2(r.size.x, line_h * lines.len() as f64),
        "",
        choice(c, "layout"),
    );
    for (i, line) in lines.iter().enumerate() {
        let area = Rect {
            pos: dvec2(r.pos.x, block.pos.y + i as f64 * line_h),
            size: dvec2(r.size.x, line_h),
        };
        p.write_aligned(area, line, text_color(c), choice(c, "alignment"));
    }
}
