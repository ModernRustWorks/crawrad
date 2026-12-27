//! A `MultiSelect` component on the designer canvas.

use crawrad_ir::Value;
use makepad_widgets::{Rect, dvec2};

use crate::MakepadCtl;
use crate::canvas::Brush;
use crate::components::comum::*;
use crate::components::{ComponentDrawing, Scene, fill_of};
use crate::multi_select::multi_select_summary;
use crate::paint::place_text;
use crawrad_note::note;

#[note("components-multi-select-class")]
pub const CLASS: &str = "MultiSelect";

#[note("components-multi-select-drawing")]
pub struct Drawing;

impl ComponentDrawing for Drawing {
    fn class_name(&self) -> &'static str {
        CLASS
    }

    fn own_points(&self) -> Option<f32> {
        Some(9.0)
    }

    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, _scene: &Scene) {
        let alpha = if c.enabled { 1.0 } else { 0.5 };
        let mut bg = fill_of(c, MAKEPAD_WIDGET_INPUT);
        let mut border = MAKEPAD_BORDER;
        let mut text_col = MAKEPAD_TEXT;
        bg[3] *= alpha;
        border[3] *= alpha;
        text_col[3] *= alpha;

        // 1. Field background and border
        let radius = p.medida(FIELD_RADIUS as f32);
        p.rounded_box(r, bg, border, radius);

        // 2. Chevron indicator at the right
        let chevron_w = p.medida(20.0);
        let margin = p.medida(crawrad_ir::text_margin(&c.props));
        super::combo_box::caret(p, r, text_col);

        // 3. Summary text
        let items: Vec<String> = c.itens.iter().map(|it| it.text.clone()).collect();
        let selected: Vec<String> = match c.props.get("selected_items") {
            Some(v) => crawrad_ir::Item::list_from(v)
                .into_iter()
                .map(|it| it.text)
                .collect(),
            None => Vec::new(),
        };
        let hint = match c.props.get("text_hint") {
            Some(Value::Str(s)) => s.as_str(),
            _ => "Select…",
        };
        let max_text_w = (r.size.x - chevron_w - margin).max(0.0) as f32;
        let summary = multi_select_summary(&items, &selected, hint, |s| {
            (p.measure(s).x as f32) <= max_text_w
        });

        let text_area = Rect {
            pos: dvec2(r.pos.x + margin, r.pos.y),
            size: dvec2(max_text_w as f64, r.size.y),
        };
        let room = Some(text_area.size.x);
        let (_, shown) = place_text(&summary, 0.0, 0.0, room, |t| p.measure(t).x);
        p.write(text_area, &shown, text_col, false);
    }
}
