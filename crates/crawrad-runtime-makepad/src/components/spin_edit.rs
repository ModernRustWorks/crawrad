//! A `SpinEdit` on the designer canvas: the field with its `Value`,
//! and the up and down buttons at its right, where the generated
//! applications put them.

use crawrad_ir::Value;
use makepad_widgets::{Rect, dvec2};

use crate::MakepadCtl;
use crate::canvas::Brush;
use crate::components::comum::*;
use crate::components::{ComponentDrawing, Scene, text_color};

#[crawrad_note::note("components-spin-edit-class")]
pub const CLASS: &str = "SpinEdit";

#[crawrad_note::note("components-spin-edit-drawing")]
pub struct Drawing;

impl ComponentDrawing for Drawing {
    fn class_name(&self) -> &'static str {
        CLASS
    }

    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, scene: &Scene) {
        let value = self.shown_text(c);
        // The BOX comes from the shared frame (#184), so this field gets the
        // floating label the `Edit` got in #33 without a line about labels
        // here. A SpinEdit always shows a number, so the label always floats.
        crate::components::edit::draw_field_frame(p, c, r, &value, scene, true);
        let steps = p.medida(SPIN_STEPS).min(r.size.x);
        let field = Rect {
            pos: r.pos,
            size: dvec2((r.size.x - steps).max(0.0), r.size.y),
        };
        p.write(
            crate::components::edit::text_room(p, field, crawrad_ir::text_margin(&c.props)),
            &value,
            text_color(c),
            false,
        );
        // Side by side, up then down, as the app lays them out.
        let half = steps * 0.5;
        let size = dvec2(p.medida(13.5).min(half), p.medida(9.0));
        for (i, dir) in [dvec2(0.0, -1.0), dvec2(0.0, 1.0)].into_iter().enumerate() {
            let middle = dvec2(
                r.pos.x + r.size.x - steps + half * (i as f64 + 0.5),
                r.pos.y + r.size.y * 0.5,
            );
            let square = Rect {
                pos: middle - size * 0.5,
                size,
            };
            p.arrow(square, dir, text_color(c));
        }
    }

    fn carries_floating_label(&self) -> bool {
        true
    }

    fn shown_text(&self, c: &MakepadCtl) -> String {
        match c.props.get("value") {
            Some(Value::Int(v)) => v.to_string(),
            _ => "0".to_string(),
        }
    }
}
