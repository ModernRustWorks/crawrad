//! Makepad CheckBox component, drawn on the canvas.

use makepad_widgets::{Rect, dvec2};

use crate::MakepadCtl;
use crate::canvas::Brush;
use crate::components::comum::*;
use crate::components::drawing::color_of;
use crate::components::{ComponentDrawing, Scene, text_color};

#[crawrad_note::note("components-check-box-classe")]
pub const CLASSE: &str = "CheckBox";

#[crawrad_note::note("components-check-box-desenho")]
pub struct Desenho;

impl ComponentDrawing for Desenho {
    fn class_name(&self) -> &'static str {
        CLASSE
    }

    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, _scene: &Scene) {
        marca_com_rotulo(p, c, r, false);
    }
}

#[crawrad_note::note("components-check-box-marca-com-rotulo")]
pub(crate) fn marca_com_rotulo(p: &mut Brush, c: &MakepadCtl, r: Rect, redonda: bool) {
    let (size, gap) = crawrad_ir::mark_size(&c.props);
    let lado = p.medida(size);
    // `Alignment` left puts the caption at the left edge and the box at
    // the right one, as the generated applications draw it
    let left = matches!(
        c.props.get("alignment"),
        Some(crawrad_ir::Value::Enum(a)) if a == "taLeftJustify"
    );
    let box_x = if left {
        r.pos.x + (r.size.x - lado).max(0.0)
    } else {
        r.pos.x
    };
    let marca = Rect {
        pos: dvec2(box_x, r.pos.y + (r.size.y - lado) * 0.5),
        size: dvec2(lado, lado),
    };
    // Round means radius = half the side. `Brush::rounded_box` already corrects the
    // doubled radius of `Sdf2d`, so here the number is the actual radius.
    let raio = if redonda { lado * 0.5 } else { 3.0 };
    if let Some(accent) = color_of(c, crawrad_ir::accent::ACCENT_COLOR) {
        accent_mark(p, marca, accent, c.marcado, redonda);
    } else {
        p.rounded_box(marca, MAKEPAD_WIDGET_INPUT, MAKEPAD_BORDER, raio);
    }
    if c.marcado && color_of(c, crawrad_ir::accent::ACCENT_COLOR).is_none() {
        if redonda {
            // The radio dot: a filled circle with half the side, centered.
            let ponto = crate::canvas::shrink(marca, lado * 0.28);
            p.rounded_box(ponto, MAKEPAD_TEXT, MAKEPAD_TEXT, ponto.size.x * 0.5);
        } else {
            p.check(marca, MAKEPAD_TEXT);
        }
    }
    let vao = p.medida(gap);
    let caption_x = if left {
        r.pos.x
    } else {
        marca.pos.x + lado + vao
    };
    let rotulo = Rect {
        pos: dvec2(caption_x, r.pos.y),
        size: dvec2((r.size.x - lado - vao).max(0.0), r.size.y),
    };
    p.write_caption(rotulo, &c.text, text_color(c), false);
}

/// The mark in a colour of the form's own, as `accent.rs` paints it running.
fn accent_mark(p: &mut Brush, mark: Rect, accent: [f32; 4], checked: bool, round: bool) {
    let side = mark.size.x;
    let line = if checked { accent } else { EMPTY_LINE };
    if round {
        p.rounded_box(mark, EMPTY_FACE, line, side * 0.5);
        if checked {
            let dot = crate::canvas::shrink(mark, side * 0.225);
            p.rounded_box(dot, accent, accent, dot.size.x * 0.5);
        }
        return;
    }
    p.rounded_box(mark, if checked { accent } else { EMPTY_FACE }, line, 2.5);
    if checked {
        let light = accent[0] * 0.299 + accent[1] * 0.587 + accent[2] * 0.114;
        let ink = if light >= 0.55 {
            rgb(0x1A, 0x14, 0x05)
        } else {
            rgb(0xFF, 0xFF, 0xFF)
        };
        p.check(mark, ink);
    }
}

/// What is not chosen yet beside an accent: its face and its line.
pub(super) const EMPTY_FACE: [f32; 4] = rgb(0x3B, 0x3B, 0x3B);
pub(super) const EMPTY_LINE: [f32; 4] = rgb(0x85, 0x85, 0x85);
