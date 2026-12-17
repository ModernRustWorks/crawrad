//! Makepad `TabBar` component, drawn on the designer canvas.

use crawrad_ir::Value;
use crawrad_ir::icon::IconStep;
use makepad_widgets::{Rect, dvec2};

use crate::MakepadCtl;
use crate::canvas::Brush;
use crate::components::{ComponentDrawing, Scene};

/// Registry class name for `TabBar`.
pub const CLASS: &str = "TabBar";

/// Canvas drawer for `TabBar`.
pub struct Drawing;

const BG_COLOR: [f32; 4] = [0.176, 0.180, 0.196, 1.0]; // #2d2e32
const BORDER_COLOR: [f32; 4] = [0.227, 0.235, 0.255, 1.0]; // #3a3c41
const ACCENT_COLOR: [f32; 4] = [1.0, 0.541, 0.333, 1.0]; // #ff8a55
const INACTIVE_COLOR: [f32; 4] = [0.647, 0.659, 0.678, 1.0]; // #a5a8ad

fn icon_steps_for(name: &str) -> &'static [IconStep] {
    use IconStep::*;
    match name.trim().to_ascii_lowercase().as_str() {
        "home" => &[
            MoveTo(2.0, 7.5),
            LineTo(8.0, 2.0),
            LineTo(14.0, 7.5),
            Stroke,
            Box {
                x: 4.0,
                y: 7.5,
                w: 8.0,
                h: 6.5,
                r: 0.5,
            },
            Stroke,
        ],
        "search" => &[
            Circle {
                x: 6.5,
                y: 6.5,
                r: 4.2,
            },
            Stroke,
            MoveTo(9.6, 9.6),
            LineTo(14.0, 14.0),
            Stroke,
        ],
        "profile" => &[
            Circle {
                x: 8.0,
                y: 5.1,
                r: 2.7,
            },
            Stroke,
            MoveTo(2.6, 14.1),
            LineTo(3.2, 11.5),
            LineTo(5.8, 9.9),
            LineTo(10.2, 9.9),
            LineTo(12.8, 11.5),
            LineTo(13.4, 14.1),
            Stroke,
        ],
        "calendar" => &[
            Box {
                x: 2.0,
                y: 3.0,
                w: 12.0,
                h: 11.0,
                r: 1.5,
            },
            Stroke,
            MoveTo(2.0, 6.5),
            LineTo(14.0, 6.5),
            Stroke,
        ],
        "clock" => &[
            Circle {
                x: 8.0,
                y: 8.0,
                r: 6.0,
            },
            Stroke,
            MoveTo(8.0, 8.0),
            LineTo(11.5, 8.0),
            Stroke,
            MoveTo(8.0, 8.0),
            LineTo(8.0, 4.0),
            Stroke,
        ],
        "close" => &[
            MoveTo(3.5, 3.5),
            LineTo(12.5, 12.5),
            Stroke,
            MoveTo(12.5, 3.5),
            LineTo(3.5, 12.5),
            Stroke,
        ],
        "orders" => &[
            Box {
                x: 3.0,
                y: 2.0,
                w: 10.0,
                h: 12.0,
                r: 1.0,
            },
            Stroke,
            MoveTo(5.5, 6.0),
            LineTo(10.5, 6.0),
            Stroke,
            MoveTo(5.5, 9.5),
            LineTo(10.5, 9.5),
            Stroke,
        ],
        "menu" => &[
            MoveTo(2.5, 4.0),
            LineTo(13.5, 4.0),
            Stroke,
            MoveTo(2.5, 8.0),
            LineTo(13.5, 8.0),
            Stroke,
            MoveTo(2.5, 12.0),
            LineTo(13.5, 12.0),
            Stroke,
        ],
        "cart" => &[
            MoveTo(1.5, 2.5),
            LineTo(4.0, 2.5),
            Stroke,
            Box {
                x: 4.0,
                y: 4.5,
                w: 9.5,
                h: 5.5,
                r: 1.0,
            },
            Stroke,
            Circle {
                x: 6.0,
                y: 12.5,
                r: 1.3,
            },
            Stroke,
            Circle {
                x: 11.5,
                y: 12.5,
                r: 1.3,
            },
            Stroke,
        ],
        "settings" => &[
            MoveTo(2.0, 5.0),
            LineTo(14.0, 5.0),
            Stroke,
            Circle {
                x: 6.0,
                y: 5.0,
                r: 1.8,
            },
            Stroke,
            MoveTo(2.0, 11.0),
            LineTo(14.0, 11.0),
            Stroke,
            Circle {
                x: 10.0,
                y: 11.0,
                r: 1.8,
            },
            Stroke,
        ],
        _ => &[
            Box {
                x: 2.5,
                y: 2.5,
                w: 11.0,
                h: 11.0,
                r: 1.5,
            },
            Stroke,
        ],
    }
}

/// The bar's `Color`, when it does not take the form's.
fn own_color(c: &MakepadCtl) -> Option<[f32; 4]> {
    if !matches!(c.props.get("parent_color"), Some(Value::Bool(false))) {
        return None;
    }
    match c.props.get("color") {
        Some(Value::Color(own)) if own.a > 0 => {
            Some([own.r, own.g, own.b, own.a].map(|channel| f32::from(channel) / 255.0))
        }
        _ => None,
    }
}

fn extract_tabs(c: &MakepadCtl) -> Vec<(String, String)> {
    if let Some(Value::List(items)) = c.props.get("tabs") {
        let out: Vec<(String, String)> = items
            .iter()
            .filter_map(|v| match v {
                Value::Map(m) => {
                    let text = match m.get("text") {
                        Some(Value::Str(s)) => s.clone(),
                        _ => String::new(),
                    };
                    let icon = match m.get("icon") {
                        Some(Value::Str(s)) => s.clone(),
                        _ => String::new(),
                    };
                    Some((text, icon))
                }
                _ => None,
            })
            .collect();
        if !out.is_empty() {
            return out;
        }
    }
    vec![
        ("Home".to_string(), "home".to_string()),
        ("Search".to_string(), "search".to_string()),
        ("Profile".to_string(), "profile".to_string()),
    ]
}

impl ComponentDrawing for Drawing {
    fn class_name(&self) -> &'static str {
        CLASS
    }

    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, _scene: &Scene) {
        let background = own_color(c).unwrap_or(BG_COLOR);
        p.rounded_box(r, background, background, 0.0);
        p.stroke(
            Rect {
                pos: r.pos,
                size: dvec2(r.size.x, p.medida(1.0).max(1.0)),
            },
            BORDER_COLOR,
        );

        let tabs = extract_tabs(c);
        let active = match c.props.get("active_tab") {
            Some(Value::Int(i)) if *i >= 0 => *i as usize,
            _ => 0,
        };
        let count = tabs.len();
        if count == 0 {
            return;
        }
        let tab_w = r.size.x / count as f64;
        for (i, (label, icon)) in tabs.iter().enumerate() {
            let color = if i == active {
                ACCENT_COLOR
            } else {
                INACTIVE_COLOR
            };
            let cell_x = r.pos.x + i as f64 * tab_w;
            if !icon.is_empty() {
                let side = p.medida(20.0);
                let icon_rect = Rect {
                    pos: dvec2(cell_x + (tab_w - side) * 0.5, r.pos.y + p.medida(6.0)),
                    size: dvec2(side, side),
                };
                p.badge_icon(icon_rect, icon_steps_for(icon), color);
            }
            if !label.is_empty() {
                let text_rect = Rect {
                    pos: dvec2(cell_x, r.pos.y + p.medida(30.0)),
                    size: dvec2(tab_w, (r.size.y - p.medida(30.0)).max(12.0)),
                };
                p.write(text_rect, label, color, true);
            }
        }
    }
}

#[cfg(test)]
#[path = "../test/tab_bar_icons/test.rs"]
mod tests;
