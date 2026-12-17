use crate::components::base::{ICON_SIZE, non_visual_props};
use crate::{ComponentDesc, EventDesc, Props, component};

/// Component descriptor for `Toast` (non-visual transient notification, Makepad only).
pub fn toast() -> ComponentDesc {
    component!(
        "Toast",
        display: "Toast",
        base_name: "toast",
        palette: "Additional",
        prefix: "tst",
        size: (ICON_SIZE.0, ICON_SIZE.1),
        targets: ["makepad"],
        visual: false,
        base: non_visual_props(),
        props: [
            Props::text(""),
            Props::action_text(""),
            Props::duration(3),
        ],
        events: [
            EventDesc::new("on_action", "OnAction", "fn(&mut self)"),
        ],
    )
}
