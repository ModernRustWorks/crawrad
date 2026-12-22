//! Makepad SpeedButton component, drawn on the canvas.

use makepad_widgets::Rect;

use crate::MakepadCtl;
use crate::canvas::Brush;
use crate::components::comum::*;
use crate::components::{ComponentDrawing, Scene, text_color};

pub const CLASSE: &str = "SpeedButton";

pub struct Desenho;

impl ComponentDrawing for Desenho {
    fn class_name(&self) -> &'static str {
        CLASSE
    }

    fn own_points(&self) -> Option<f32> {
        Some(9.0)
    }

    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, _scene: &Scene) {
        // Flat (the default) has no face, and the app draws its frame only under
        // the pointer; here the outline stays, to say where the button is.
        let flat = !matches!(c.props.get("flat"), Some(crawrad_ir::Value::Bool(false)));
        let face = if flat { [0.0; 4] } else { MAKEPAD_WIDGET };
        let radius = p.medida(FIELD_RADIUS as f32);
        p.rounded_box(r, face, MAKEPAD_BORDER, radius);
        let dentro = super::bit_btn::glyph_room(p, c, p.inset(r));
        p.write_caption(dentro, &c.text, text_color(c), true);
    }
}
