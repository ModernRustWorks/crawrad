//! What a check box and a radio button say of their mark.

use crawrad_ir::{Color, Node, accent_color, mark_size};

/// The left padding Makepad gives both widgets, which their words already have.
const OWN_LEFT: f32 = 6.0;

/// A colour as the DSL writes it.
pub(super) fn dsl(color: Color) -> String {
    crate::targets::shared::hex([color.r, color.g, color.b, 255].map(|v| f32::from(v) / 255.0))
}

/// The widget of a mark, and the lines of its size and colour; both are
/// Makepad's own while the form says nothing.
pub(super) fn mark(node: &Node, widget: &str) -> (String, String) {
    let (size, gap) = mark_size(&node.props);
    let accent = accent_color(&node.props);
    let own_size = [crawrad_ir::accent::BOX_SIZE, crawrad_ir::accent::BOX_GAP]
        .iter()
        .any(|key| node.props.contains_key(*key));
    let mut lines = String::new();
    if own_size || accent.is_some() {
        let left = size + gap - OWN_LEFT;
        lines.push_str(&format!(
            "                    label_walk: {{ margin: {{ left: {left:.1} }} }}\n\
             \x20                   draw_bg: {{ size: {size:.1} }}\n"
        ));
    }
    match accent {
        Some(color) => {
            lines.push_str(&format!(
                "                    draw_bg: {{ accent: {} }}\n",
                dsl(color)
            ));
            (format!("CrawradAccent{widget}"), lines)
        }
        None => (widget.to_string(), lines),
    }
}
