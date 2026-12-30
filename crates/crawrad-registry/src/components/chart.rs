//! The catalogue entry of `Chart`.

use crate::{ComponentDesc, Events, Props, component};

/// Lines, columns, bars, areas and pies over the rows of a `Dataset`.
///
/// # Examples
///
/// ```
/// let chart = crawrad_registry::components::chart();
/// assert_eq!(chart.palette, "Data");
/// assert!(chart.props.iter().any(|p| p.key == "value_fields"));
/// ```
pub fn chart() -> ComponentDesc {
    component!(
        "Chart",
        display: "Chart",
        base_name: "chart",
        palette: "Data",
        prefix: "chart",
        size: (400.0, 300.0),
        targets: ["makepad"],
        props: [
            Props::chart_kind("Columns"),
            Props::stacked(false),
            Props::title(""),
            Props::subtitle(""),
            Props::chart_dataset(),
            Props::label_field(""),
            Props::value_fields(""),
            Props::max_points(0),
            Props::legend("Top"),
            Props::palette("#338ced, #e76624, #00a888, #d28e05, #e24d8b"),
            Props::show_values(false),
            Props::value_format("#,##0"),
            Props::grid_lines(true),
            Props::hole_size(60),
            Props::total_text("total"),
            Props::other_text("Other"),
        ],
        events: [
            Events::POINT_CLICK,
        ],
    )
}
