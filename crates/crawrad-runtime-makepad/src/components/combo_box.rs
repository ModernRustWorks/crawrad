//! Makepad ComboBox component, drawn on the canvas.

use makepad_widgets::{Rect, dvec2};

use crate::MakepadCtl;
use crate::canvas::Brush;
use crate::components::comum::*;
use crate::components::{ComponentDrawing, Scene, text_color};
use crate::paint::place_text;

#[crawrad_note::note("components-combo-box-classe")]
pub const CLASSE: &str = "ComboBox";

/// The arrow of a field that opens a list, where the app draws it; answers its
/// left edge, which is where the field's text has to stop.
pub(crate) fn caret(p: &mut Brush, r: Rect, color: [f32; 4]) -> f64 {
    let (w, h, from_right) = CARET;
    let left = r.pos.x + r.size.x - p.medida(from_right);
    let middle = dvec2(left + p.medida(w) * 0.5, r.pos.y + r.size.y * 0.5);
    // the canvas's arrow fills 0.62 of its box across and half of it along
    let size = dvec2(p.medida(w) / 0.62, p.medida(h) * 2.0);
    let area = Rect {
        pos: middle - size * 0.5,
        size,
    };
    p.arrow(area, dvec2(0.0, 1.0), color);
    left
}

#[crawrad_note::note("components-combo-box-desenho")]
pub struct Desenho;

impl ComponentDrawing for Desenho {
    fn class_name(&self) -> &'static str {
        CLASSE
    }

    fn own_points(&self) -> Option<f32> {
        Some(9.0)
    }

    // Closed, as it starts: the recessed field, the chosen item, and the arrow
    // button against the right edge. The button RISES, like any button — and
    // it is what indicates, without reading the text, that this opens a list.
    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, scene: &Scene) {
        let escolhido = self.shown_text(c);
        // The BOX comes from the shared frame (#184): a dropdown carries the
        // floating label for the same reason a text field does -- the label
        // hangs on the frame. It floats over a chosen item and sits inside
        // the box while nothing is chosen.
        crate::components::edit::draw_field_frame(p, c, r, &escolhido, scene, true);
        let left = caret(p, r, text_color(c));
        let dentro = super::edit::text_room(p, r, crawrad_ir::text_margin(&c.props));
        let campo = Rect {
            pos: dentro.pos,
            size: dvec2((left - dentro.pos.x - 2.0).max(0.0), dentro.size.y),
        };
        let room = Some(campo.size.x);
        let (_, shown) = place_text(&escolhido, 0.0, 0.0, room, |t| p.measure(t).x);
        p.write(campo, &shown, text_color(c), false);
    }

    fn carries_floating_label(&self) -> bool {
        true
    }

    fn shown_text(&self, c: &MakepadCtl) -> String {
        let chosen = c.escolhido.and_then(|i| c.itens.get(i));
        chosen.map_or_else(|| c.text.clone(), |item| item.text.clone())
    }
}
