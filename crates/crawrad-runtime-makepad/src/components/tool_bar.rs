//! Makepad ToolBar component, drawn on the canvas.

use makepad_widgets::Rect;

use crate::MakepadCtl;
use crate::canvas::Brush;
use crate::components::comum::*;
use crate::components::{ComponentDrawing, Scene};

pub const CLASSE: &str = "ToolBar";

pub struct Desenho;

impl ComponentDrawing for Desenho {
    fn class_name(&self) -> &'static str {
        CLASSE
    }

    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, _scene: &Scene) {
        let is_app_bar = matches!(
            c.props.get("makepad.style"),
            Some(crawrad_ir::Value::Enum(s) | crawrad_ir::Value::Str(s)) if s == "AppBar"
        );
        if !is_app_bar {
            p.rounded_box(r, MAKEPAD_PANEL, MAKEPAD_PANEL_BORDER, 1.0);
            return;
        }
        p.rounded_box(r, MAKEPAD_PANEL, MAKEPAD_PANEL_BORDER, 0.0);
        let show_back = match c.props.get("makepad.show_back") {
            Some(crawrad_ir::Value::Enum(s) | crawrad_ir::Value::Str(s)) => s.as_str(),
            _ => "Auto",
        };
        let mut left_pad = p.medida(12.0);
        if show_back == "Always" {
            let side = p.medida(14.0);
            let arrow_rect = Rect {
                pos: makepad_widgets::dvec2(
                    r.pos.x + p.medida(12.0),
                    r.pos.y + (r.size.y - side) * 0.5,
                ),
                size: makepad_widgets::dvec2(side, side),
            };
            p.badge_icon(
                arrow_rect,
                &[
                    crawrad_ir::icon::IconStep::MoveTo(13.0, 8.0),
                    crawrad_ir::icon::IconStep::LineTo(3.5, 8.0),
                    crawrad_ir::icon::IconStep::Stroke,
                    crawrad_ir::icon::IconStep::MoveTo(7.5, 3.5),
                    crawrad_ir::icon::IconStep::LineTo(3.0, 8.0),
                    crawrad_ir::icon::IconStep::LineTo(7.5, 12.5),
                    crawrad_ir::icon::IconStep::Stroke,
                ],
                MAKEPAD_TEXT,
            );
            left_pad = p.medida(36.0);
        }
        let title = match c.props.get("makepad.title") {
            Some(crawrad_ir::Value::Str(s)) if !s.is_empty() => s.as_str(),
            _ => c.name.as_str(),
        };
        let title_rect = Rect {
            pos: makepad_widgets::dvec2(r.pos.x + left_pad, r.pos.y),
            size: makepad_widgets::dvec2((r.size.x - left_pad - p.medida(12.0)).max(0.0), r.size.y),
        };
        p.write_caption(title_rect, title, MAKEPAD_TEXT, false);
    }
}
