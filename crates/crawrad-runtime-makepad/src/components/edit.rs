//! Makepad Edit / TextInput component, drawn on the canvas.

use crawrad_ir::Value;
use makepad_widgets::Rect;
use makepad_widgets::makepad_math::dvec2;

use crate::MakepadCtl;
use crate::canvas::Brush;
use crate::components::comum::*;
use crate::components::{ComponentDrawing, Scene, text_color};

#[crawrad_note::note("components-edit-classe")]
pub const CLASSE: &str = "Edit";

#[crawrad_note::note("components-edit-desenho")]
pub struct Desenho;

impl ComponentDrawing for Desenho {
    fn class_name(&self) -> &'static str {
        CLASSE
    }

    // The field SINKS: background darker than the paper, with an outline. And its
    // text does NOT pass through `sem_acelerador` — typed content is content, and
    // an `&` there is an `&`, as in the RXP (`crawrad-runtime-egui/src/lib.rs:2492-2498`).
    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, _scene: &Scene) {
        draw_text_box(p, c, r, &c.text);
    }
}

#[crawrad_note::note("components-edit-draw-text-box")]
pub fn draw_text_box(p: &mut Brush, c: &MakepadCtl, r: Rect, text: &str) {
    p.rounded_box(r, MAKEPAD_WIDGET_INPUT, MAKEPAD_BORDER, 2.0);
    let dentro = p.inset(r);

    let alignment = match c.props.get("alignment") {
        Some(Value::Enum(s)) | Some(Value::Str(s)) => s.as_str(),
        _ => "taLeftJustify",
    };

    let pwd_char = match c.props.get("password_char") {
        Some(Value::Str(s)) if !s.is_empty() => s.chars().next(),
        _ => None,
    };

    // ---- the field's own floating label (#33) -------------------------------
    //
    // Where it goes is NOT decided here: it comes from
    // `crawrad_component::text_line::floating_label`, the very function the
    // Makepad emitter turns into the generated `padding`. One sum, two
    // drawers — the rule #582 was opened for.
    //
    // Nothing has focus on a designer canvas, so what it shows is the OTHER
    // half of Flutter's `auto`: the label is up over content, and inside while
    // the field is empty.
    let label = match c.props.get("makepad.TextLabel") {
        Some(Value::Str(s)) => s.as_str(),
        _ => "",
    };
    let geometry = crawrad_component::text_line::floating_label(r.size.y as f32, p.font_points());
    let floats = !label.is_empty() && geometry.is_some() && !text.is_empty();
    // Both lines get an area one pixel tall: `write_aligned` centres the text
    // in the area it is given and clamps at zero, so a short area pins the
    // line's TOP at `pos.y` — which is what the generated `padding` does to
    // the same line in the app.
    let dentro = match geometry {
        Some(g) if floats => {
            // The label's left edge is the INPUT's padding, 6 px, and not the
            // canvas's own 4 px inset: it has to stand where the app stands it.
            let band = Rect {
                pos: dvec2(r.pos.x + p.medida(6.0), r.pos.y + p.medida(g.label_top)),
                size: dvec2(dentro.size.x, 1.0),
            };
            let line = Rect {
                pos: dvec2(dentro.pos.x, r.pos.y + p.medida(g.text_top)),
                size: dvec2(dentro.size.x, 1.0),
            };
            p.with_font(Some(g.points), Some(MAKEPAD_TEXT_DIM), |p| {
                p.write_aligned(band, label, MAKEPAD_TEXT_DIM, "taLeftJustify");
            });
            line
        }
        _ => dentro,
    };

    if !text.is_empty() {
        let display_text = if let Some(ch) = pwd_char {
            ch.to_string().repeat(text.chars().count())
        } else {
            text.to_string()
        };
        p.write_aligned(dentro, &display_text, text_color(c), alignment);
    } else {
        let text_hint = match c.props.get("text_hint") {
            Some(Value::Str(s)) => s.as_str(),
            _ => "",
        };
        // Unfloated, the LABEL is the placeholder, and the hint only gets the
        // inside once the label has left it — the same order the generated
        // `empty_text` follows.
        let placeholder = if label.is_empty() { text_hint } else { label };
        if !placeholder.is_empty() {
            p.write_aligned(dentro, placeholder, MAKEPAD_TEXT_DIM, alignment);
        }
    }
}
