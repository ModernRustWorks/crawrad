//! Makepad Button component, drawn on the canvas.

use makepad_widgets::Rect;

use crate::MakepadCtl;
use crate::canvas::Brush;
use crate::components::comum::*;
use crate::components::{ComponentDrawing, Scene, fill_of, own_color, text_color};

#[crawrad_note::note("components-button-classe")]
pub const CLASSE: &str = "Button";

#[crawrad_note::note("components-button-desenho")]
pub struct Desenho;

/// The face of a button in its own colour, or in the theme's, and its outline.
pub(super) fn button_face(p: &mut Brush, c: &MakepadCtl, r: Rect, radius: f64) {
    let edge = own_color(c).map_or(MAKEPAD_BORDER, crate::look::button_edge);
    p.rounded_box(r, fill_of(c, MAKEPAD_WIDGET), edge, radius);
}

impl ComponentDrawing for Desenho {
    fn class_name(&self) -> &'static str {
        CLASSE
    }

    // The button RISES: a face lighter than the paper and an outline around it. It is
    // the value hierarchy required by the owner — without it the button and the text
    // field were the same dark rectangle.
    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, _scene: &Scene) {
        let radius = p.medida(FIELD_RADIUS as f32);
        button_face(p, c, r, radius);
        let dentro = p.inset(r);
        p.write_caption(dentro, &c.text, text_color(c), true);
    }
}
