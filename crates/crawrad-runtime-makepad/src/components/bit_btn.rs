//! Makepad BitBtn component, drawn on the canvas.

use crawrad_ir::Value;
use makepad_widgets::Rect;

use crate::MakepadCtl;
use crate::anchors::glyph_origin;
use crate::canvas::Brush;
use crate::canvas::atlas::fit_rect;
use crate::components::button::button_face;
use crate::components::comum::*;
use crate::components::{ComponentDrawing, Scene, text_color};
use crate::glyph::{GAP, OFF_ALPHA};
use crawrad_ir::bit_btn::kind_caption;
use crawrad_note::note;

pub const CLASSE: &str = "BitBtn";

pub struct Desenho;

impl ComponentDrawing for Desenho {
    fn class_name(&self) -> &'static str {
        CLASSE
    }

    fn own_points(&self) -> Option<f32> {
        Some(9.0)
    }

    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, _scene: &Scene) {
        let radius = p.medida(FIELD_RADIUS as f32);
        button_face(p, c, r, radius);
        let kind = match c.props.get("kind") {
            Some(Value::Enum(kind)) => kind.as_str(),
            _ => "bkCustom",
        };
        let caption = kind_caption(kind, &c.text, &c.name).unwrap_or(&c.text);
        let dentro = glyph_room(p, c, r, caption);
        p.write_caption(dentro, caption, text_color(c), true);
    }
}

#[note("components-bit-btn-glyph-room")]
pub(crate) fn glyph_room(p: &mut Brush, c: &MakepadCtl, button: Rect, caption: &str) -> Rect {
    let inner = p.inset(button);
    let pic = match c.props.get("glyph") {
        Some(Value::Picture(pic)) if !pic.is_empty() => Some(pic),
        _ => None,
    };
    let Some(pic) = pic else {
        return inner;
    };
    let side = p.medida(16.0).min(inner.size.y);
    // The generated app's own sum, made in its pixels and brought to the canvas scale
    let scale = p.medida(1.0);
    let size = button.size / scale;
    let written = p.measure(caption).x / scale;
    let (left, _) = glyph_origin((0.0, 0.0, size.x, size.y), written);
    let slot = Rect {
        pos: makepad_widgets::dvec2(
            button.pos.x + left * scale,
            inner.pos.y + (inner.size.y - side) / 2.0,
        ),
        size: makepad_widgets::dvec2(side, side),
    };
    let num_glyphs = match c.props.get("num_glyphs") {
        Some(Value::Int(n)) => (*n).max(1) as usize,
        _ => 1,
    };
    let bytes = pic.bytes();
    let mut painted = false;
    if let Some((orig_w, orig_h)) = p.picture_size(bytes) {
        let single_w = (orig_w as f64 / num_glyphs as f64).max(1.0);
        let single_h = orig_h as f64;
        let target = fit_rect(slot, single_w, single_h, true, true, true);
        let part = [0.0, 0.0, 1.0 / num_glyphs as f32, 1.0];
        p.set_picture_alpha(if c.enabled { 1.0 } else { OFF_ALPHA });
        painted = p.picture_part(target, bytes, part);
        p.set_picture_alpha(1.0);
    }
    if !painted {
        p.rounded_box(slot, MAKEPAD_WIDGET_INPUT, MAKEPAD_BORDER, 1.0);
    }
    let after = slot.pos.x + side + GAP * scale;
    let right = (inner.pos.x + inner.size.x).min(after + written * scale);
    Rect {
        pos: makepad_widgets::dvec2(after, inner.pos.y),
        size: makepad_widgets::dvec2((right - after).max(0.0), inner.size.y),
    }
}
