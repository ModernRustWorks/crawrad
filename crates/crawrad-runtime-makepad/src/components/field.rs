//! A `Field` -- one persistent field of a dataset (#126).
//!
//! Non-visual, and owned by its `Dataset`: it is an item of the dataset's
//! collection, edited in the collection dialog, so it puts nothing on the
//! canvas. Without a drawing of its own it was painted as a badge stacked
//! on the dataset's own, which then read as an "F".

use makepad_widgets::Rect;

use crate::MakepadCtl;
use crate::canvas::Brush;
use crate::components::{ComponentDrawing, Scene};

pub struct Drawing;

impl ComponentDrawing for Drawing {
    fn class_name(&self) -> &'static str {
        "Field"
    }

    fn visual(&self) -> bool {
        false
    }

    fn drawn_by_owner(&self) -> Option<&'static str> {
        Some("Dataset")
    }

    fn draw(&self, _p: &mut Brush, _c: &MakepadCtl, _r: Rect, _scene: &Scene) {}
}
