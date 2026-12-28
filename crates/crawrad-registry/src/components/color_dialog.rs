use crate::components::base::{ICON_SIZE, non_visual_props};
use crate::{ComponentDesc, Events, Props, component};

/// `ColorDialog`: asks the person for a colour (Makepad only).
pub fn color_dialog() -> ComponentDesc {
    component!(
        "ColorDialog",
        display: "ColorDialog",
        base_name: "color_dialog",
        palette: "Dialogs",
        prefix: "dlg_color",
        size: (ICON_SIZE.0, ICON_SIZE.1),
        targets: ["makepad"],
        visual: false,
        base: non_visual_props(),
        props: [
            Props::title("Color"),
            Props::color(crawrad_ir::Color::rgb(0, 0, 0)),
        ],
        events: [
            Events::CLOSE,
        ],
    )
}
