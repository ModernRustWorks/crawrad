//! **Which edges a component holds on to, and what grows with the form.**
//!
//! `Anchors` are held to the edges of the PARENT, as in classic RAD: a control
//! inside a panel follows the panel, and the panel follows the form. The app
//! and the designer both ask here, so the two cannot disagree.

use crate::{Document, Node, Value};

/// The edges of its parent a component keeps its distance to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Held {
    pub left: bool,
    pub top: bool,
    pub right: bool,
    pub bottom: bool,
}

/// The edges `node` holds: the ones its `Align` implies, else its `Anchors`,
/// else left and top.
pub fn held(node: &Node) -> Held {
    let edges = |left, top, right, bottom| Held {
        left,
        top,
        right,
        bottom,
    };
    if let Some(Value::Enum(align)) = node.props.get("align") {
        match align.as_str() {
            "Top" => return edges(true, true, true, false),
            "Bottom" => return edges(true, false, true, true),
            "Left" => return edges(true, true, false, true),
            "Right" => return edges(false, true, true, true),
            "Client" => return edges(true, true, true, true),
            _ => {}
        }
    }
    let edge = |key: &str, default: bool| match node.props.get("anchors") {
        Some(Value::Map(m)) => match m.get(key) {
            Some(Value::Bool(on)) => *on,
            _ => default,
        },
        _ => default,
    };
    edges(
        edge("left", true),
        edge("top", true),
        edge("right", false),
        edge("bottom", false),
    )
}

/// Whether the area the parent of `id` offers grows with the form: in width,
/// and in height. It does while every container up to the form is held on both
/// sides of that axis, and then it grows by exactly as much as the form.
pub fn parent_grows(doc: &Document, id: &str) -> (bool, bool) {
    let (mut wide, mut tall) = (true, true);
    for (level, above) in doc.ancestors(id).into_iter().enumerate() {
        if above == doc.root {
            continue;
        }
        let Some(container) = doc.node(&above) else {
            continue;
        };
        match container.class.as_str() {
            // A page is always as large as its PageControl lets it be
            "TabSheet" => continue,
            // A bar puts its own buttons in a row
            "ToolBar" if level == 0 => return (false, false),
            _ => {}
        }
        let held = held(container);
        wide &= held.left && held.right;
        tall &= held.top && held.bottom;
    }
    (wide, tall)
}

#[cfg(test)]
#[path = "test/anchoring/test.rs"]
mod tests;
