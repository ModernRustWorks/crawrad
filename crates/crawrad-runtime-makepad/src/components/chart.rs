//! A `Chart` on the canvas: the drawing of the program's own chart, with the rows of
//! its Dataset, or with sample values before there are any.

use crawrad_ir::Value;
use crawrad_ir::design_rows::GridRows;
use crawrad_runtime::chart::{
    Anchor, ChartData, ChartKind, ChartLook, LegendPlace, Mark, draw, palette,
};
use makepad_widgets::{Rect, dvec2};

use crate::MakepadCtl;
use crate::canvas::Brush;
use crate::chart::{POINTS, commands, ink};
use crate::components::{ComponentDrawing, Scene};
use crate::faces::Face;
use crate::paint::Command;

pub const CLASS: &str = "Chart";

pub struct Drawing;

impl ComponentDrawing for Drawing {
    fn class_name(&self) -> &'static str {
        CLASS
    }

    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, _scene: &Scene) {
        let look = look_of(c, p.is_light());
        let data = data_of(c, look.kind);
        // Worked out in the form's own points, as the program does, then scaled: at any
        // zoom the same labels are there
        let scale = p.medida(1.0) as f32;
        let size = (r.size.x as f32 / scale, r.size.y as f32 / scale);
        let marks = {
            let pen = std::cell::RefCell::new(&mut *p);
            let width = |text: &str, size: f32, bold: bool| {
                let mut wide = 0.0;
                written(&mut pen.borrow_mut(), size, bold, |p| {
                    wide = p.measure(text).x as f32 / scale;
                });
                wide
            };
            draw(&data, &look, size, None, &width).marks
        };
        p.with_clip(r, |p| paint(p, r, scale, marks));
    }
}

/// `paint` with the pen that writes a text of this size.
fn written(p: &mut Brush, size: f32, bold: bool, paint: impl FnOnce(&mut Brush)) {
    let face = if bold { Face::Bold } else { Face::Regular };
    p.with_font(Some(size * POINTS), None, |p| p.with_face(face, paint));
}

fn paint(p: &mut Brush, r: Rect, scale: f32, marks: Vec<Mark>) {
    let marks: Vec<Mark> = marks.into_iter().map(|m| m.scaled(scale)).collect();
    let shapes: Vec<Command> = marks
        .iter()
        .filter(|m| !matches!(m, Mark::Text { .. }))
        .flat_map(commands)
        .collect();
    for (at, shape) in shapes.iter().enumerate() {
        let before = at.checked_sub(1).and_then(|at| shapes.get(at));
        p.chart_shape(r.pos, shape, (before, shapes.get(at + 1)));
    }
    for mark in &marks {
        let Mark::Text {
            text,
            x,
            y,
            size,
            bold,
            color,
            anchor,
        } = mark
        else {
            continue;
        };
        // The pen has the zoom in it already
        written(p, size / scale, *bold, |p| {
            let ink = p.measure(text);
            let left = match anchor {
                Anchor::Start => 0.0,
                Anchor::Middle => ink.x / 2.0,
                Anchor::End => ink.x,
            };
            let area = Rect {
                pos: r.pos + dvec2(f64::from(*x) - left, f64::from(*y) - ink.y / 2.0),
                size: ink + dvec2(1.0, 0.0),
            };
            p.write(area, text, color.map(|c| f32::from(c) / 255.0), false);
        });
    }
}

fn look_of(c: &MakepadCtl, light: bool) -> ChartLook {
    let text = |key: &str, default: &str| match c.props.get(key) {
        Some(Value::Str(s) | Value::Enum(s)) => s.clone(),
        _ => default.to_string(),
    };
    let on = |key: &str, default: bool| match c.props.get(key) {
        Some(Value::Bool(on)) => *on,
        _ => default,
    };
    let number = |key: &str, default: i64| match c.props.get(key) {
        Some(Value::Int(n)) => *n,
        _ => default,
    };
    ChartLook {
        kind: ChartKind::from_key(&text("chart_kind", "Columns")),
        stacked: on("stacked", false),
        title: text("title", ""),
        subtitle: text("subtitle", ""),
        legend: LegendPlace::from_key(&text("legend", "Top")),
        palette: palette(&text("palette", "")),
        show_values: on("show_values", false),
        value_format: text("value_format", "#,##0"),
        grid_lines: on("grid_lines", true),
        hole_size: number("hole_size", 60),
        max_points: usize::try_from(number("max_points", 0)).unwrap_or(0),
        total_text: text("total_text", "total"),
        other_text: text("other_text", "Other"),
        ink: ink(light),
    }
}

/// The rows the Dataset gave the designer, when the fields chosen are in them.
fn data_of(c: &MakepadCtl, kind: ChartKind) -> ChartData {
    let field = |key: &str| match c.props.get(key) {
        Some(Value::Str(s)) => s.as_str(),
        _ => "",
    };
    let Some(GridRows::Ready { sample, .. }) = &c.design_rows else {
        return ChartData::sample(kind);
    };
    let column = |name: &str| {
        let mut columns = sample.columns.iter();
        columns.position(|c| c.eq_ignore_ascii_case(name))
    };
    let data = ChartData::from_rows(
        sample.rows.len(),
        field("label_field"),
        field("value_fields"),
        |row, name| sample.rows[row].get(column(name)?)?.clone(),
    );
    let known = data
        .series
        .iter()
        .any(|s| s.values.iter().any(Option::is_some));
    if known { data } else { ChartData::sample(kind) }
}

#[cfg(test)]
#[path = "../test/chart/test.rs"]
mod tests;
