use crate::components::base::{appearance_props, control_props};
use crate::{ComponentDesc, Events, Props, component};

/// Component descriptor for `TabBar` (bottom navigation bar, Makepad only).
pub fn tab_bar() -> ComponentDesc {
    let mut d = component!(
        "TabBar",
        display: "TabBar",
        base_name: "tab_bar",
        palette: "Additional",
        prefix: "tbb",
        size: (390.0, 56.0),
        targets: ["makepad"],
        platforms: [Mobile, Web, Desktop],
        base: control_props(),
        props: [
            Props::tabs_sample(),
            Props::active_tab(0),
            Props::page_control(),
        ],
        events: [
            Events::CHANGE,
        ],
    );
    if let Some(p) = d.props.iter_mut().find(|p| p.key == "align") {
        p.default = crawrad_ir::Value::Enum("Bottom".to_string());
    }
    d.props.extend(appearance_props());
    d
}
