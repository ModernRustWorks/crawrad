//! The Data Explorer centre TABLE tab: toolbar, filter chips, custom-drawn grid, and footer.

use crawrad_data_view::{Command, GridView, QueryPane, QueryView, SqlHighlightKind};
use makepad_widgets::*;

use crate::code_view::CodeView;
use crate::decoration::{Decoration, DecorationType};
use crate::semantic::{SemanticKind, SemanticSpan};
use crate::text::Position;

/// Said after a schema problem: no query reached the database.
const SNAPSHOT_NOTE: &str = "checked against the schema snapshot, before running";

/// Filter operator labels in picker cycle order, matching `crawrad_data_view::FilterOp`.
pub const FILTER_OPS: [&str; 8] = [
    "=", "!=", "contains", "starts", ">", "<", "is null", "not null",
];

/// Header height in logical pixels.
pub const HEADER_HEIGHT: f64 = 28.0;
/// Data row height in logical pixels.
pub const ROW_HEIGHT: f64 = 26.0;
/// Minimum column width in logical pixels.
pub const MIN_COL_WIDTH: f64 = 56.0;
/// Maximum column width in logical pixels.
pub const MAX_COL_WIDTH: f64 = 360.0;
/// Monospace character advance estimate when font metrics are not yet measured.
pub const DEFAULT_CHAR_WIDTH: f64 = 7.2;

/// Actions emitted internally by [`GridBody`].
#[derive(Clone, Debug, DefaultNone, PartialEq)]
enum GridBodyAction {
    None,
    SelectRow(usize),
    EditCell { row: usize, col: usize, rect: Rect },
}

#[derive(Clone, Debug, DefaultNone, PartialEq)]
enum GridWidgetAction {
    None,
    Cmd(Command),
}

/// Pure helper formatting a filter chip label.
/// The width the chips' row needs: a `PortalList` cannot size itself to its
/// items (`Fit` draws nothing), so it is measured from the chip texts. Each
/// chip is its text at the 8 pt face, padding, the ✕ button and a margin.
pub fn chips_width(texts: &[String]) -> f64 {
    const CHAR: f64 = 5.6;
    const CHROME: f64 = 8.0 + 6.0 + 5.0 + 14.0 + 4.0;
    texts
        .iter()
        .map(|t| t.chars().count() as f64 * CHAR + CHROME)
        .sum()
}

pub fn chip_text(column: &str, op_index: usize, value: &str) -> String {
    let op = FILTER_OPS.get(op_index).copied().unwrap_or("=");
    if op_index >= 6 {
        format!("{column} {op}")
    } else {
        format!("{column} {op} {value}")
    }
}

/// Converts a byte offset into `text` into a zero-based `(line_index, byte_index)` [`Position`].
pub fn byte_offset_to_position(text: &str, offset: usize) -> Position {
    let clamped = offset.min(text.len());
    let mut line_index = 0;
    let mut line_start = 0;
    for (i, ch) in text.char_indices() {
        if i >= clamped {
            break;
        }
        if ch == '\n' {
            line_index += 1;
            line_start = i + 1;
        }
    }
    Position {
        line_index,
        byte_index: clamped - line_start,
    }
}

/// Width needed by the `params_list` `PortalList` for `(name, value)` pairs.
pub fn params_width(params: &[(String, String)]) -> f64 {
    const CHAR: f64 = 6.2;
    const INPUT_AND_GAP: f64 = 100.0 + 18.0;
    params
        .iter()
        .map(|(name, _)| (name.chars().count() + 1) as f64 * CHAR + INPUT_AND_GAP)
        .sum()
}

/// Formats the pending-change status text and Save button label.
pub fn pending_labels(count: usize) -> (String, String) {
    if count == 1 {
        ("1 change not saved".into(), "Save 1 change".into())
    } else {
        (
            format!("{count} changes not saved"),
            format!("Save {count} changes"),
        )
    }
}

/// Pure helper computing column widths from headers and cell contents, clamped to 56..=360 px.
/// The last column stretches to fill `total_width` when the sum is narrower.
pub fn compute_column_widths(
    columns: &[String],
    key: &[String],
    rows: &[Vec<Option<String>>],
    char_width: f64,
    total_width: f64,
) -> Vec<f64> {
    if columns.is_empty() {
        return Vec::new();
    }
    let mut widths: Vec<f64> = columns
        .iter()
        .enumerate()
        .map(|(c, header)| {
            let pk_extra = if key.iter().any(|k| k == header) {
                4
            } else {
                0
            };
            let mut max_chars = header.chars().count() + pk_extra;
            for row in rows {
                let len = match row.get(c).and_then(|v| v.as_deref()) {
                    Some(s) => s.chars().count(),
                    None => 4, // "NULL"
                };
                if len > max_chars {
                    max_chars = len;
                }
            }
            (max_chars as f64 * char_width + 20.0).clamp(MIN_COL_WIDTH, MAX_COL_WIDTH)
        })
        .collect();
    let sum: f64 = widths.iter().sum();
    if sum < total_width
        && let Some(last) = widths.last_mut()
    {
        *last += total_width - sum;
    }
    widths
}

/// Clips `text` to at most `max_chars` characters, appending `"…"` when cut.
pub fn clip_text(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        return text.to_string();
    }
    if max_chars == 0 {
        return String::new();
    }
    if max_chars == 1 {
        return "…".to_string();
    }
    let mut out: String = text.chars().take(max_chars - 1).collect();
    out.push('…');
    out
}

/// Pure helper returning the screen-space rectangle of cell `(row, col)`.
pub fn cell_rect(
    row: usize,
    col: usize,
    widths: &[f64],
    header_h: f64,
    row_h: f64,
    origin: DVec2,
    scroll: DVec2,
) -> Option<Rect> {
    let w = *widths.get(col)?;
    let x_off: f64 = widths[..col].iter().sum();
    Some(Rect {
        pos: dvec2(
            origin.x + x_off - scroll.x,
            origin.y + header_h + row as f64 * row_h - scroll.y,
        ),
        size: dvec2(w, row_h),
    })
}

/// Pure hit-test returning `(row, col)` at `point` given column widths, origin, and scroll.
pub fn cell_at_point(
    point: DVec2,
    widths: &[f64],
    row_count: usize,
    header_h: f64,
    row_h: f64,
    origin: DVec2,
    scroll: DVec2,
) -> Option<(usize, usize)> {
    if widths.is_empty() || row_count == 0 {
        return None;
    }
    if point.x < origin.x || point.y < origin.y + header_h {
        return None;
    }
    let local_y = point.y - origin.y - header_h + scroll.y;
    if local_y < 0.0 {
        return None;
    }
    let row = (local_y / row_h).floor() as usize;
    if row >= row_count {
        return None;
    }
    let local_x = point.x - origin.x + scroll.x;
    if local_x < 0.0 {
        return None;
    }
    let mut acc = 0.0;
    for (col, &w) in widths.iter().enumerate() {
        if local_x < acc + w {
            return Some((row, col));
        }
        acc += w;
    }
    None
}

live_design! {
    use link::shaders::*;
    use link::widgets::*;
    use link::theme::*;
    use crate::code_view::*;
    use crate::group_tabs::*;

    GridBtn = <Button> {
        width: Fit, height: 24.0,
        padding: { left: 9.0, right: 9.0 },
        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #d4d6d9 color_hover: #ffffff }
        draw_bg: { border_radius: 3.0, border_size: 1.0, color: #x26282c, color_hover: #x303338, color_down: #x383b40, border_color_1: #x2e3034, border_color_2: #x2e3034 }
    }

    GridRefreshBtn = <View> {
        width: Fit, height: 24.0,
        flow: Overlay,
        btn = <GridBtn> {
            padding: { left: 24.0, right: 9.0 },
            text: "Refresh"
        }
        icon = <View> {
            width: 22.0, height: 24.0,
            show_bg: true,
            draw_bg: {
                fn pixel(self) -> vec4 {
                    let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                    let c = vec2(12.0, self.rect_size.y * 0.5);
                    // A ring, opened at the top right, with its arrow head there.
                    sdf.circle(c.x, c.y, 4.5);
                    sdf.rect(c.x + 0.5, c.y - 6.0, 6.0, 4.5);
                    sdf.subtract();
                    sdf.stroke(#d4d6d9, 1.3);
                    sdf.move_to(c.x + 1.0, c.y - 6.2);
                    sdf.line_to(c.x + 4.6, c.y - 4.4);
                    sdf.line_to(c.x + 1.6, c.y - 2.0);
                    sdf.stroke(#d4d6d9, 1.3);
                    return sdf.result;
                }
            }
        }
    }

    GridSaveBtn = <GridBtn> {
        draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 8.5 } color: #ffffff color_hover: #ffffff }
        draw_bg: { color: #e8622c, color_hover: #f07340, color_down: #c94e22, border_color_1: #e8622c, border_color_2: #e8622c }
    }

    GridFilterAddTextBtn = <Button> {
        width: Fit, height: 22.0,
        padding: { left: 6.0, right: 6.0 },
        text: "+ Filter"
        draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 8.5 } color: #e8622c color_hover: #ff9c6a }
        draw_bg: { border_size: 0.0, color: #x00000000, color_hover: #x2b2420, color_down: #x3a2a22 }
    }

    GridCloseXBtn = <Button> {
        width: 14.0, height: 14.0, padding: 0.0, margin: 0.0, text: ""
        draw_bg: {
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let c = self.rect_size * 0.5;
                sdf.move_to(c.x - 3.0, c.y - 3.0);
                sdf.line_to(c.x + 3.0, c.y + 3.0);
                sdf.move_to(c.x + 3.0, c.y - 3.0);
                sdf.line_to(c.x - 3.0, c.y + 3.0);
                sdf.stroke(mix(#x8d9095, #ffffff, self.hover), 1.3);
                return sdf.result;
            }
        }
    }

    // One tab per open table, as the editor's file tabs sit inside Design.
    // One tab per open table, as the editor's file tabs sit inside Design.
    // The name IS the button: a `Fill` button inside a `Fit` tab measures 0.
    GridTab = <View> {
        width: Fit, height: Fill,
        flow: Right, align: { y: 0.5 },
        padding: { right: 8.0 },
        spacing: 4.0,
        show_bg: true,
        draw_bg: {
            instance active: 0.0
            fn pixel(self) -> vec4 {
                if self.active > 0.5 && self.pos.y * self.rect_size.y < 2.0 {
                    return #e8622c;
                }
                return mix(#x202124, #x1b1c1e, self.active);
            }
        }
        tab_btn = <Button> {
            width: Fit, height: Fill,
            padding: { left: 14.0, right: 4.0 },
            text: ""
            draw_text: {
                text_style: <THEME_FONT_REGULAR> { font_size: 8.5 }
                color: #d4d6d9, color_hover: #ffffff, color_down: #ffffff
            }
            draw_bg: { border_size: 0.0, color: #x00000000, color_hover: #x00000000, color_down: #x00000000 }
        }
        // Unsaved changes: an orange dot, drawn, never a glyph.
        dirty = <View> {
            visible: false,
            width: 6.0, height: 6.0,
            show_bg: true,
            draw_bg: {
                fn pixel(self) -> vec4 {
                    let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                    sdf.circle(3.0, 3.0, 3.0);
                    sdf.fill(#e8622c);
                    return sdf.result;
                }
            }
        }
        tab_close = <GridCloseXBtn> {}
    }

    GridChip = <RoundedView> {
        width: Fit, height: 22.0,
        padding: { left: 8.0, right: 6.0 },
        spacing: 5.0,
        flow: Right, align: { y: 0.5 },
        margin: { right: 4.0 },
        draw_bg: { border_radius: 10.0, border_size: 1.0, color: #x26282c, border_color: #x2e3034 }
        chip_lbl = <Label> {
            width: Fit, height: Fit,
            draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.0 } color: #d4d6d9 }
            text: ""
        }
        chip_close = <GridCloseXBtn> {}
    }

    QueryParamItem = <View> {
        width: Fit, height: 26.0,
        flow: Right, align: { y: 0.5 },
        spacing: 4.0,
        margin: { right: 8.0 },
        param_lbl = <Label> {
            width: Fit, height: Fit,
            draw_text: { text_style: <THEME_FONT_CODE> { font_size: 8.5 } color: #x6a8759 }
            text: ""
        }
        param_input = <TextInput> {
            width: 100.0, height: 22.0,
            empty_text: "value"
            draw_bg: {
                border_radius: 3.0, border_size: 1.0,
                color: #x18191b, color_hover: #x1e2024, color_focus: #x18191b,
                border_color_1: #x2e3034, border_color_2: #x2e3034,
                border_color_1_focus: #e8622c, border_color_2_focus: #e8622c,
            }
            draw_text: { text_style: <THEME_FONT_CODE> { font_size: 8.5 } color: #d4d6d9, color_focus: #ffffff }
        }
    }

    QueryPaneTab = <Button> {
        width: Fit, height: Fill,
        padding: { left: 12.0, right: 12.0 },
        text: ""
        draw_text: {
            text_style: <THEME_FONT_REGULAR> { font_size: 8.0 }
            color: #x8d9095, color_hover: #ffffff, color_down: #ffffff
        }
        draw_bg: {
            instance active: 0.0
            fn pixel(self) -> vec4 {
                if self.active > 0.5 && self.pos.y * self.rect_size.y < 2.0 {
                    return #e8622c;
                }
                return mix(#x202124, #x1b1c1e, self.active);
            }
        }
    }

    QueryOutputItem = <View> {
        width: Fill, height: 22.0,
        flow: Right, align: { y: 0.5 },
        padding: { left: 12.0, right: 12.0 },
        line_lbl = <Label> {
            width: Fill, height: Fit,
            draw_text: {
                wrap: Line,
                text_style: <THEME_FONT_CODE> { font_size: 9.0 }
                color: #d4d6d9
            }
            text: ""
        }
    }

    pub GridBody = {{GridBody}} {
        width: Fill, height: Fill,
        draw_bg: { color: #x1b1c1e }
        draw_header_text: {
            text_style: <THEME_FONT_BOLD> { font_size: 8.5 }
            color: #x8d9095
        }
        draw_pk_text: {
            text_style: <THEME_FONT_BOLD> { font_size: 7.0 }
            color: #e8622c
        }
        draw_cell_text: {
            text_style: <THEME_FONT_CODE> { font_size: 8.5 }
            color: #d4d6d9
        }
        draw_null_text: {
            text_style: <THEME_FONT_CODE> { font_size: 8.5 }
            color: #x8d9095
        }
    }

    pub DataGridView = {{DataGridView}} {
        width: Fill, height: Fill,
        flow: Overlay,
        show_bg: true,
        draw_bg: { color: #x1b1c1e }

        main = <View> {
            width: Fill, height: Fill,
            flow: Down,

            // A `PortalList` draws no background: its frame does.
            tabs_bar = <View> {
                width: Fill, height: 30.0,
                show_bg: true,
                draw_bg: { color: #x202124 }
                tabs_list = <PortalList> {
                    width: Fill, height: Fill,
                    flow: Right,
                    scroll_bar: <ScrollBar> { bar_size: 0.0 }
                    GridTab = <GridTab> {}
                }
            }

            toolbar = <View> {
                width: Fill, height: 38.0,
                flow: Right, align: { y: 0.5 },
                padding: { left: 10.0, right: 10.0 },
                spacing: 6.0,
                show_bg: true,
                draw_bg: { color: #x202124 }

                refresh_btn = <GridRefreshBtn> {}
                insert_btn = <GridBtn> { text: "+ Insert row" }
                delete_btn = <GridBtn> { text: "Delete row" }
                <View> { width: 1.0, height: 18.0, show_bg: true, draw_bg: { color: #x2e3034 } }

                chips_list = <PortalList> {
                    width: Fit, height: 24.0,
                    flow: Right,
                    scroll_bar: <ScrollBar> { bar_size: 0.0 }
                    GridChip = <GridChip> {}
                }
                add_filter_btn = <GridFilterAddTextBtn> {}

                <View> { width: Fill, height: 1.0 }

                save_group = <View> {
                    visible: false,
                    width: Fit, height: Fit,
                    flow: Right, align: { y: 0.5 },
                    spacing: 6.0,
                    pending_lbl = <Label> {
                        width: Fit, height: Fit,
                        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #e8622c }
                        text: ""
                    }
                    discard_btn = <GridBtn> { text: "Discard" }
                    save_btn = <GridSaveBtn> { text: "Save 1 change" }
                }
            }
            <View> { width: Fill, height: 1.0, show_bg: true, draw_bg: { color: #x2e3034 } }

            filter_row = <View> {
                visible: false,
                width: Fill, height: 32.0,
                flow: Right, align: { y: 0.5 },
                padding: { left: 10.0, right: 10.0 },
                spacing: 6.0,
                show_bg: true,
                draw_bg: { color: #x1f2023 }

                filter_col = <GridBtn> { text: "" }
                filter_op = <GridBtn> { text: "=" }
                filter_val_wrap = <View> {
                    width: Fit, height: Fit,
                    filter_val = <TextInput> {
                        width: 160.0, height: 24.0,
                        empty_text: "value"
                    }
                }
                filter_add = <GridSaveBtn> { text: "Add" }
                filter_cancel = <GridCloseXBtn> { width: 20.0, height: 20.0 }
            }

            query_panel = <View> {
                visible: false,
                width: Fill, height: Fit,
                flow: Down,

                query_toolbar = <View> {
                    width: Fill, height: 38.0,
                    flow: Right, align: { y: 0.5 },
                    padding: { left: 10.0, right: 10.0 },
                    spacing: 8.0,
                    show_bg: true,
                    draw_bg: { color: #x202124 }

                    run_btn = <GridSaveBtn> { text: "▶ Run (Ctrl+Enter)" }
                    <Label> {
                        width: Fit, height: Fit,
                        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #x8d9095 }
                        text: "on"
                    }
                    conn_chip = <RoundedView> {
                        width: Fit, height: 22.0,
                        padding: { left: 8.0, right: 8.0 },
                        align: { y: 0.5 },
                        draw_bg: { border_radius: 4.0, border_size: 1.0, color: #x26282c, border_color: #x2e3034 }
                        conn_lbl = <Label> {
                            width: Fit, height: Fit,
                            draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.0 } color: #d4d6d9 }
                            text: ""
                        }
                    }
                    <View> { width: Fill, height: 1.0 }
                    copy_macro_btn = <GridBtn> { text: "Copy as query!(…)" }
                }
                <View> { width: Fill, height: 1.0, show_bg: true, draw_bg: { color: #x2e3034 } }

                sql_wrap = <View> {
                    width: Fill, height: 230.0,
                    show_bg: true,
                    draw_bg: { color: #x18191b }
                    sql_editor = <CodeView> {
                        editor: {
                            width: Fill, height: Fill,
                            read_only: false,
                            show_gutter: true,
                            plain_tokens: true,
                            empty_page_at_end: false,
                            glyph_margin: 0.0,
                            draw_bg: { color: #x18191b }
                            token_colors: {
                                semantic_keyword: #cc7832,
                                semantic_parameter: #x6a8759,
                            }
                        }
                    }
                }

                problem_wrap = <View> {
                    visible: false,
                    width: Fill, height: Fit,
                    padding: { left: 10.0, right: 10.0, top: 6.0, bottom: 6.0 },
                    show_bg: true,
                    draw_bg: { color: #x1b1c1e }
                    problem_chip = <RoundedView> {
                        width: Fit, height: Fit,
                        padding: { left: 10.0, right: 10.0, top: 4.0, bottom: 4.0 },
                        draw_bg: { border_radius: 4.0, border_size: 1.0, color: #x3b2224, border_color: #x6b2f33 }
                        problem_lbl = <Label> {
                            width: Fit, height: Fit,
                            draw_text: { wrap: Line, text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #ffb4b0 }
                            text: ""
                        }
                    }
                }

                params_row = <View> {
                    visible: false,
                    width: Fill, height: 36.0,
                    flow: Right, align: { y: 0.5 },
                    padding: { left: 10.0, right: 10.0 },
                    spacing: 8.0,
                    show_bg: true,
                    draw_bg: { color: #x1f2023 }

                    params_inputs = <View> {
                        width: Fit, height: Fill,
                        flow: Right, align: { y: 0.5 },
                        spacing: 8.0,
                        <Label> {
                            width: Fit, height: Fit,
                            draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 8.5 } color: #x8d9095 }
                            text: "Parameters"
                        }
                        params_list = <PortalList> {
                            width: 0.0, height: 26.0,
                            flow: Right,
                            scroll_bar: <ScrollBar> { bar_size: 0.0 }
                            QueryParamItem = <QueryParamItem> {}
                        }
                    }
                }
                <View> { width: Fill, height: 1.0, show_bg: true, draw_bg: { color: #x2e3034 } }

                query_pane_bar = <View> {
                    width: Fill, height: 26.0,
                    flow: Right,
                    show_bg: true,
                    draw_bg: { color: #x202124 }
                    results_tab = <QueryPaneTab> { text: "Results" }
                    output_tab = <QueryPaneTab> { text: "Output" }
                }
                <View> { width: Fill, height: 1.0, show_bg: true, draw_bg: { color: #x2e3034 } }
            }

            grid_wrap = <View> {
                width: Fill, height: Fill,
                grid_body = <GridBody> {}
            }

            output_wrap = <View> {
                visible: false,
                width: Fill, height: Fill,
                show_bg: true,
                draw_bg: { color: #x1b1c1e }
                output_list = <PortalList> {
                    width: Fill, height: Fill,
                    flow: Down,
                    QueryOutputItem = <QueryOutputItem> {}
                }
            }

            <View> { width: Fill, height: 1.0, show_bg: true, draw_bg: { color: #x2e3034 } }
            footer = <View> {
                width: Fill, height: 26.0,
                flow: Right, align: { y: 0.5 },
                padding: { left: 12.0, right: 12.0 },
                spacing: 12.0,
                show_bg: true,
                draw_bg: { color: #x202124 }
                footer_lbl = <Label> {
                    width: Fit, height: Fit,
                    draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #x8d9095 }
                    text: ""
                }
                <View> { width: Fill, height: 1.0 }
                query_hint_wrap = <View> {
                    visible: false,
                    width: Fit, height: Fit,
                    query_hint_lbl = <Label> {
                        width: Fit, height: Fit,
                        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #x8d9095 }
                        text: "SELECTs run freely; UPDATE / DELETE / DDL ask for confirmation first"
                    }
                }
                error_wrap = <View> {
                    visible: false,
                    width: Fit, height: Fit,
                    error_lbl = <Label> {
                        width: Fit, height: Fit,
                        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #e2726b }
                        text: ""
                    }
                }
            }
        }

        // `TextInput` has no `visible`: the frame around it carries the
        // visibility and the position.
        cell_frame = <View> {
            visible: false,
            abs_pos: vec2(0.0, 0.0),
            width: 120.0, height: 24.0,
            // Opaque, so the cell's own text never shows through it.
            cell_editor = <TextInput> {
                width: Fill, height: Fill,
                empty_text: ""
                draw_bg: {
                    border_radius: 0.0,
                    color: #x3a2a22, color_hover: #x3a2a22, color_focus: #x3a2a22,
                    color_down: #x3a2a22, color_empty: #x3a2a22,
                    border_color_1: #e8622c, border_color_2: #e8622c,
                    border_color_1_hover: #e8622c, border_color_2_hover: #e8622c,
                    border_color_1_focus: #e8622c, border_color_2_focus: #e8622c,
                    border_color_1_empty: #e8622c, border_color_2_empty: #e8622c,
                }
                draw_text: { color: #fff, color_focus: #fff, text_style: <THEME_FONT_CODE> { font_size: 8.5 } }
            }
        }
    }

    pub CenterDockBar = <View> {
        width: Fill, height: 30.0,
        flow: Right, align: { y: 0.5 },
        padding: { left: 8.0, right: 8.0 },
        show_bg: true,
        draw_bg: { color: #x161819 }
        group_tabs = <GroupTabs> {}
    }

    pub DataGridPanelBody = <View> {
        width: Fill, height: Fill,
        flow: Down,
        center_dock_bar = <CenterDockBar> {}
        data_grid = <DataGridView> {}
    }
}

/// Custom-drawn scrollable table header and cell grid.
#[derive(Live, LiveHook, Widget)]
pub struct GridBody {
    #[walk]
    walk: Walk,
    #[redraw]
    #[live]
    draw_bg: DrawColor,
    #[live]
    draw_header_text: DrawText,
    #[live]
    draw_pk_text: DrawText,
    #[live]
    draw_cell_text: DrawText,
    #[live]
    draw_null_text: DrawText,
    #[area]
    #[rust]
    area: Area,
    #[rust]
    rect: Rect,
    #[rust]
    data: GridView,
    #[rust]
    selected_row: Option<usize>,
    #[rust]
    widths: Vec<f64>,
    #[rust]
    scroll: DVec2,
    #[rust]
    char_width: f64,
}

impl GridBody {
    fn set_data(&mut self, cx: &mut Cx, data: GridView, selected_row: Option<usize>) {
        self.data = data;
        self.selected_row = selected_row;
        self.recompute_widths();
        self.clamp_scroll();
        self.redraw(cx);
    }

    fn recompute_widths(&mut self) {
        let cw = if self.char_width > 0.0 {
            self.char_width
        } else {
            DEFAULT_CHAR_WIDTH
        };
        let total_w = self.rect.size.x.max(400.0);
        self.widths = compute_column_widths(
            &self.data.columns,
            &self.data.key,
            &self.data.rows,
            cw,
            total_w,
        );
    }

    fn clamp_scroll(&mut self) {
        let total_w: f64 = self.widths.iter().sum();
        let max_x = (total_w - self.rect.size.x).max(0.0);
        let total_h = self.data.rows.len() as f64 * ROW_HEIGHT;
        let body_h = (self.rect.size.y - HEADER_HEIGHT).max(0.0);
        let max_y = (total_h - body_h).max(0.0);
        self.scroll.x = self.scroll.x.clamp(0.0, max_x);
        self.scroll.y = self.scroll.y.clamp(0.0, max_y);
    }
}

impl Widget for GridBody {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if let Event::Scroll(se) = event
            && self.rect.contains(se.abs)
        {
            if se.modifiers.shift {
                self.scroll.x += se.scroll.y + se.scroll.x;
            } else {
                self.scroll.x += se.scroll.x;
                self.scroll.y += se.scroll.y;
            }
            self.clamp_scroll();
            self.redraw(cx);
            return;
        }
        if let Hit::FingerDown(fe) = event.hits(cx, self.area)
            && let Some((row, col)) = cell_at_point(
                fe.abs,
                &self.widths,
                self.data.rows.len(),
                HEADER_HEIGHT,
                ROW_HEIGHT,
                self.rect.pos,
                self.scroll,
            )
        {
            if fe.tap_count >= 2 {
                if let Some(rect) = cell_rect(
                    row,
                    col,
                    &self.widths,
                    HEADER_HEIGHT,
                    ROW_HEIGHT,
                    self.rect.pos,
                    self.scroll,
                ) {
                    cx.widget_action(
                        self.widget_uid(),
                        &scope.path,
                        GridBodyAction::EditCell { row, col, rect },
                    );
                }
            } else {
                self.selected_row = Some(row);
                self.redraw(cx);
                cx.widget_action(
                    self.widget_uid(),
                    &scope.path,
                    GridBodyAction::SelectRow(row),
                );
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, Layout::default());
        let rect = cx.turtle().rect();
        self.rect = rect;

        if rect.size.x <= 0.0 || rect.size.y <= 0.0 {
            cx.end_turtle_with_area(&mut self.area);
            return DrawStep::done();
        }

        if self.char_width <= 0.0 {
            self.char_width = DEFAULT_CHAR_WIDTH;
        }
        self.recompute_widths();
        self.clamp_scroll();

        let bg_color = vec4(0.106, 0.110, 0.118, 1.0); // #1b1c1e
        let bar_color = vec4(0.125, 0.129, 0.141, 1.0); // #202124
        let border_color = vec4(0.180, 0.188, 0.204, 1.0); // #2e3034
        let pending_row_color = vec4(0.169, 0.141, 0.125, 1.0); // #2b2420
        let selected_row_color = vec4(0.149, 0.161, 0.180, 1.0);
        let accent_color = vec4(0.910, 0.384, 0.173, 1.0); // #e8622c
        let pk_bg_color = vec4(0.227, 0.165, 0.133, 1.0); // #3a2a22
        let strike_color = vec4(0.553, 0.565, 0.584, 1.0); // #8d9095

        self.draw_bg.color = bg_color;
        self.draw_bg.draw_abs(cx, rect);

        let body_top = rect.pos.y + HEADER_HEIGHT;
        let body_bottom = rect.pos.y + rect.size.y;
        let start_row = (self.scroll.y / ROW_HEIGHT).floor().max(0.0) as usize;
        let visible_rows = ((body_bottom - body_top) / ROW_HEIGHT).ceil().max(0.0) as usize + 1;
        let end_row = (start_row + visible_rows).min(self.data.rows.len());

        // Draw visible body rows.
        for r in start_row..end_row {
            let y = body_top + r as f64 * ROW_HEIGHT - self.scroll.y;
            if y + ROW_HEIGHT <= body_top || y >= body_bottom {
                continue;
            }
            let row_rect = Rect {
                pos: dvec2(rect.pos.x, y),
                size: dvec2(rect.size.x, ROW_HEIGHT),
            };
            let is_pending_row = self.data.pending_rows.contains(&r);
            let is_deleted = self.data.deleted_rows.contains(&r);
            let is_selected = self.selected_row == Some(r);

            if is_pending_row {
                self.draw_bg.color = pending_row_color;
                self.draw_bg.draw_abs(cx, row_rect);
            } else if is_selected {
                self.draw_bg.color = selected_row_color;
                self.draw_bg.draw_abs(cx, row_rect);
            }

            let Some(row) = self.data.rows.get(r) else {
                continue;
            };
            let mut x = rect.pos.x - self.scroll.x;
            for (c, &w) in self.widths.iter().enumerate() {
                if x + w > rect.pos.x && x < rect.pos.x + rect.size.x {
                    let max_chars = ((w - 16.0) / self.char_width).floor().max(1.0) as usize;
                    let text_y = y + (ROW_HEIGHT - 12.0) * 0.5;
                    match row.get(c).and_then(|v| v.as_deref()) {
                        Some(val) => {
                            let clipped = clip_text(val, max_chars);
                            self.draw_cell_text
                                .draw_abs(cx, dvec2(x + 8.0, text_y), &clipped);
                        }
                        None => {
                            let clipped = clip_text("NULL", max_chars);
                            self.draw_null_text
                                .draw_abs(cx, dvec2(x + 8.0, text_y), &clipped);
                        }
                    }

                    // Column separator.
                    self.draw_bg.color = border_color;
                    self.draw_bg.draw_abs(
                        cx,
                        Rect {
                            pos: dvec2(x + w - 1.0, y),
                            size: dvec2(1.0, ROW_HEIGHT),
                        },
                    );

                    // Pending cell orange outline.
                    if self.data.pending_cells.contains(&(r, c)) {
                        self.draw_bg.color = accent_color;
                        let b = 1.5;
                        self.draw_bg.draw_abs(
                            cx,
                            Rect {
                                pos: dvec2(x + 1.0, y + 1.0),
                                size: dvec2(w - 2.0, b),
                            },
                        );
                        self.draw_bg.draw_abs(
                            cx,
                            Rect {
                                pos: dvec2(x + 1.0, y + ROW_HEIGHT - b - 1.0),
                                size: dvec2(w - 2.0, b),
                            },
                        );
                        self.draw_bg.draw_abs(
                            cx,
                            Rect {
                                pos: dvec2(x + 1.0, y + 1.0),
                                size: dvec2(b, ROW_HEIGHT - 2.0),
                            },
                        );
                        self.draw_bg.draw_abs(
                            cx,
                            Rect {
                                pos: dvec2(x + w - b - 1.0, y + 1.0),
                                size: dvec2(b, ROW_HEIGHT - 2.0),
                            },
                        );
                    }
                }
                x += w;
            }

            if is_deleted {
                self.draw_bg.color = strike_color;
                self.draw_bg.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(rect.pos.x + 4.0, y + ROW_HEIGHT * 0.5),
                        size: dvec2(rect.size.x - 8.0, 1.0),
                    },
                );
            }

            // Row bottom separator.
            self.draw_bg.color = border_color;
            self.draw_bg.draw_abs(
                cx,
                Rect {
                    pos: dvec2(rect.pos.x, y + ROW_HEIGHT - 1.0),
                    size: dvec2(rect.size.x, 1.0),
                },
            );
        }

        // Draw header row on top (scrolls horizontally, never vertically).
        self.draw_bg.color = bar_color;
        self.draw_bg.draw_abs(
            cx,
            Rect {
                pos: rect.pos,
                size: dvec2(rect.size.x, HEADER_HEIGHT),
            },
        );
        let mut hx = rect.pos.x - self.scroll.x;
        for (c, &w) in self.widths.iter().enumerate() {
            if hx + w > rect.pos.x && hx < rect.pos.x + rect.size.x {
                if let Some(col_name) = self.data.columns.get(c) {
                    let is_pk = self.data.key.iter().any(|k| k == col_name);
                    let pk_reserve = if is_pk { 28.0 } else { 0.0 };
                    let max_chars =
                        ((w - 16.0 - pk_reserve) / self.char_width).floor().max(1.0) as usize;
                    let clipped = clip_text(col_name, max_chars);
                    let text_y = rect.pos.y + (HEADER_HEIGHT - 12.0) * 0.5;
                    self.draw_header_text
                        .draw_abs(cx, dvec2(hx + 8.0, text_y), &clipped);
                    if is_pk {
                        let badge_x =
                            hx + 8.0 + clipped.chars().count() as f64 * self.char_width + 6.0;
                        let badge_y = rect.pos.y + (HEADER_HEIGHT - 14.0) * 0.5;
                        if badge_x + 22.0 < hx + w {
                            self.draw_bg.color = pk_bg_color;
                            self.draw_bg.draw_abs(
                                cx,
                                Rect {
                                    pos: dvec2(badge_x, badge_y),
                                    size: dvec2(20.0, 14.0),
                                },
                            );
                            self.draw_pk_text.draw_abs(
                                cx,
                                dvec2(badge_x + 3.5, badge_y + 1.5),
                                "PK",
                            );
                        }
                    }
                }
                self.draw_bg.color = border_color;
                self.draw_bg.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(hx + w - 1.0, rect.pos.y + 4.0),
                        size: dvec2(1.0, HEADER_HEIGHT - 8.0),
                    },
                );
            }
            hx += w;
        }
        self.draw_bg.color = border_color;
        self.draw_bg.draw_abs(
            cx,
            Rect {
                pos: dvec2(rect.pos.x, rect.pos.y + HEADER_HEIGHT - 1.0),
                size: dvec2(rect.size.x, 1.0),
            },
        );

        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

/// Centre TABLE tab widget with toolbar, filter chips, custom-drawn grid, and footer.
#[derive(Live, LiveHook, Widget)]
pub struct DataGridView {
    #[deref]
    view: View,
    #[rust]
    data: GridView,
    #[rust]
    selected_row: Option<usize>,
    #[rust]
    editing: Option<(usize, usize)>,
    /// The editor was just shown: it takes the keyboard after its first draw,
    /// when it has an area to focus.
    #[rust]
    focus_editor: bool,
    #[rust]
    filter_open: bool,
    #[rust]
    filter_col_idx: usize,
    #[rust]
    filter_op_idx: usize,
    #[rust]
    filter_dirty: bool,
    #[rust]
    last_output_len: usize,
    #[rust]
    scroll_output_to_end: bool,
}

impl Widget for DataGridView {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if let Event::KeyDown(ke) = event
            && ke.key_code == KeyCode::Escape
            && self.editing.is_some()
        {
            self.close_editor(cx);
            return;
        }
        if let Event::KeyDown(ke) = event
            && ke.key_code == KeyCode::ReturnKey
            && (ke.modifiers.control || ke.modifiers.logo)
            && self.data.query.is_some()
        {
            let sql_focused = self
                .view
                .widget(id!(main.query_panel.sql_wrap.sql_editor))
                .borrow::<CodeView>()
                .is_some_and(|cv| cx.has_key_focus(cv.editor.area()));
            if sql_focused {
                cx.widget_action(
                    self.widget_uid(),
                    &scope.path,
                    GridWidgetAction::Cmd(Command::RunQuery),
                );
                return;
            }
        }
        let actions = cx.capture_actions(|cx| self.view.handle_event(cx, event, scope));
        let body = self.view.widget(id!(main.grid_wrap.grid_body));
        if let Some(gb) = body.borrow_mut::<GridBody>() {
            let body_uid = gb.widget_uid();
            for a in &actions {
                if let Some(w) = a.downcast_ref::<WidgetAction>()
                    && w.widget_uid == body_uid
                    && let Some(ga) = w.action.downcast_ref::<GridBodyAction>()
                {
                    match ga {
                        GridBodyAction::SelectRow(r) => {
                            self.selected_row = Some(*r);
                            self.view
                                .button(id!(main.toolbar.delete_btn))
                                .set_enabled(cx, true);
                        }
                        GridBodyAction::EditCell { row, col, rect } => {
                            let can_edit = self.data.query.is_none()
                                && (!self.data.key.is_empty()
                                    || self.data.pending_rows.contains(row));
                            if can_edit {
                                drop(gb);
                                self.open_editor(cx, *row, *col, *rect);
                                break;
                            }
                        }
                        GridBodyAction::None => {}
                    }
                }
            }
        }
        if self
            .view
            .button(id!(main.query_panel.query_toolbar.copy_macro_btn))
            .clicked(&actions)
            && let Some(q) = &self.data.query
        {
            cx.copy_to_clipboard(&q.macro_text);
        }
        let mut cmd = self.command(&actions);
        if cmd.is_none()
            && let Some(q) = &self.data.query
            && let Some(mut cv) = self
                .view
                .widget(id!(main.query_panel.sql_wrap.sql_editor))
                .borrow_mut::<CodeView>()
            && cv.take_text_changed()
            && let Some(live) = cv.live_text()
            && live != q.sql
        {
            cmd = Some(Command::SetSql { sql: live });
        }
        if matches!(cmd, Some(Command::Edit { .. })) {
            self.close_editor(cx);
        }
        if self.filter_dirty {
            self.filter_dirty = false;
            self.sync_filter_row(cx);
            self.redraw(cx);
        }
        if let Some(cmd) = cmd {
            cx.widget_action(self.widget_uid(), &scope.path, GridWidgetAction::Cmd(cmd));
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let chips_list = self.view.portal_list(id!(main.toolbar.chips_list));
        let tabs_list = self.view.portal_list(id!(main.tabs_bar.tabs_list));
        let params_list =
            self.view
                .portal_list(id!(main.query_panel.params_row.params_inputs.params_list));
        let output_list = self.view.portal_list(id!(main.output_wrap.output_list));
        while let Some(step) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = tabs_list.borrow_mut_if_eq(&step) {
                list.set_item_range(cx, 0, self.data.tabs.len());
                while let Some(i) = list.next_visible_item(cx) {
                    let Some(name) = self.data.tabs.get(i) else {
                        continue;
                    };
                    let item = list.item(cx, i, live_id!(GridTab));
                    let active = if i == self.data.active_tab { 1.0 } else { 0.0 };
                    item.apply_over(cx, live! { draw_bg: { active: (active) } });
                    item.button(id!(tab_btn)).set_text(cx, name);
                    item.view(id!(dirty))
                        .set_visible(cx, self.data.dirty_tabs.contains(&i));
                    item.draw_all(cx, scope);
                }
                continue;
            }
            if let Some(mut list) = chips_list.borrow_mut_if_eq(&step) {
                list.set_item_range(cx, 0, self.data.filters.len());
                while let Some(i) = list.next_visible_item(cx) {
                    let Some((col, op, val)) = self.data.filters.get(i) else {
                        continue;
                    };
                    let item = list.item(cx, i, live_id!(GridChip));
                    item.label(id!(chip_lbl))
                        .set_text(cx, &chip_text(col, *op, val));
                    item.draw_all(cx, scope);
                }
                continue;
            }
            if let Some(mut list) = params_list.borrow_mut_if_eq(&step)
                && let Some(q) = &self.data.query
            {
                list.set_item_range(cx, 0, q.params.len());
                while let Some(i) = list.next_visible_item(cx) {
                    let Some((name, value)) = q.params.get(i) else {
                        continue;
                    };
                    let item = list.item(cx, i, live_id!(QueryParamItem));
                    item.label(id!(param_lbl)).set_text(cx, &format!(":{name}"));
                    let input = item.text_input(id!(param_input));
                    if input.text() != *value {
                        input.set_text(cx, value);
                    }
                    item.draw_all(cx, scope);
                }
                continue;
            }
            if step.widget_uid() == output_list.widget_uid()
                && self.scroll_output_to_end
                && let Some(q) = &self.data.query
                && !q.output.is_empty()
            {
                let viewport_h = self.view.view(id!(main.output_wrap)).area().rect(cx).size.y;
                if viewport_h > 0.0 {
                    self.scroll_output_to_end = false;
                    let visible = (viewport_h / 22.0).floor().max(1.0) as usize;
                    let first = q.output.len().saturating_sub(visible);
                    output_list.set_first_id_and_scroll(first, 0.0);
                }
            }
            if let Some(mut list) = output_list.borrow_mut_if_eq(&step)
                && let Some(q) = &self.data.query
            {
                list.set_item_range(cx, 0, q.output.len());
                while let Some(i) = list.next_visible_item(cx) {
                    let Some(line) = q.output.get(i) else {
                        continue;
                    };
                    let item = list.item(cx, i, live_id!(QueryOutputItem));
                    let lbl = item.label(id!(line_lbl));
                    lbl.set_text(cx, &line.text);
                    let color = if line.error {
                        vec4(1.0, 0.706, 0.690, 1.0) // #ffb4b0
                    } else {
                        vec4(0.831, 0.839, 0.851, 1.0) // #d4d6d9
                    };
                    lbl.apply_over(cx, live! { draw_text: { color: (color) } });
                    item.draw_all(cx, scope);
                }
            }
        }
        if std::mem::take(&mut self.focus_editor) {
            let editor = self.view.text_input(id!(cell_frame.cell_editor));
            editor.set_key_focus(cx);
            // As in a spreadsheet: typing replaces the value, arrows keep it.
            if let Some(mut input) = editor.borrow_mut() {
                input.select_all(cx);
            }
        }
        DrawStep::done()
    }
}

impl DataGridView {
    /// Updates the grid's data and redraws toolbar, grid body, and footer.
    pub fn set_view(&mut self, cx: &mut Cx, data: GridView) {
        self.data = data.clone();
        if self.selected_row.is_some_and(|r| r >= self.data.rows.len()) {
            self.selected_row = None;
        }
        if self.filter_col_idx >= self.data.columns.len() {
            self.filter_col_idx = 0;
        }
        self.view
            .button(id!(main.toolbar.delete_btn))
            .set_enabled(cx, self.selected_row.is_some());
        let chips: Vec<String> = self
            .data
            .filters
            .iter()
            .map(|(col, op, val)| chip_text(col, *op, val))
            .collect();
        let width = chips_width(&chips);
        self.view
            .portal_list(id!(main.toolbar.chips_list))
            .apply_over(cx, live! { width: (width) });

        let has_pending = self.data.pending_count > 0;
        let save_group = self.view.view(id!(main.toolbar.save_group));
        save_group.set_visible(cx, has_pending);
        if has_pending {
            let (status_txt, btn_txt) = pending_labels(self.data.pending_count);
            save_group.label(id!(pending_lbl)).set_text(cx, &status_txt);
            save_group.button(id!(save_btn)).set_text(cx, &btn_txt);
        }

        self.view
            .label(id!(main.footer.footer_lbl))
            .set_text(cx, &self.data.footer);
        let is_query = self.data.query.is_some();
        self.view.view(id!(main.toolbar)).set_visible(cx, !is_query);
        self.view
            .view(id!(main.query_panel))
            .set_visible(cx, is_query);
        self.view
            .view(id!(main.footer.query_hint_wrap))
            .set_visible(cx, is_query && self.data.last_error.is_none());
        if let Some(q) = self.data.query.clone() {
            if self.editing.is_some() {
                self.close_editor(cx);
            }
            self.filter_open = false;
            if q.output.len() != self.last_output_len {
                self.last_output_len = q.output.len();
                self.scroll_output_to_end = !q.output.is_empty();
            }
            let show_output = q.pane == QueryPane::Output;
            self.view
                .view(id!(main.grid_wrap))
                .set_visible(cx, !show_output);
            self.view
                .view(id!(main.output_wrap))
                .set_visible(cx, show_output);
            self.sync_query_panel(cx, &q);
            self.view
                .portal_list(id!(main.output_wrap.output_list))
                .redraw(cx);
        } else {
            self.last_output_len = 0;
            self.scroll_output_to_end = false;
            self.view.view(id!(main.grid_wrap)).set_visible(cx, true);
            self.view.view(id!(main.output_wrap)).set_visible(cx, false);
        }
        let err_wrap = self.view.view(id!(main.footer.error_wrap));
        if let Some(err) = &self.data.last_error {
            err_wrap.set_visible(cx, true);
            err_wrap.label(id!(error_lbl)).set_text(cx, err);
        } else {
            err_wrap.set_visible(cx, false);
        }
        if let Some(mut gb) = self
            .view
            .widget(id!(main.grid_wrap.grid_body))
            .borrow_mut::<GridBody>()
        {
            gb.set_data(cx, data, self.selected_row);
        }
        self.sync_filter_row(cx);
        self.view
            .portal_list(id!(main.toolbar.chips_list))
            .redraw(cx);
        self.redraw(cx);
    }

    fn sync_query_panel(&self, cx: &mut Cx, q: &QueryView) {
        let qp = self.view.view(id!(main.query_panel));
        let run_label = match &q.confirm_keyword {
            Some(kw) => format!("Confirm: run {kw}"),
            None => "▶ Run (Ctrl+Enter)".to_string(),
        };
        qp.button(id!(query_toolbar.run_btn))
            .set_text(cx, &run_label);
        qp.label(id!(query_toolbar.conn_chip.conn_lbl))
            .set_text(cx, &q.connection_label);

        let sql_editor = qp.widget(id!(sql_wrap.sql_editor));
        if let Some(mut cv) = sql_editor.borrow_mut::<CodeView>() {
            if cv.live_text().as_deref() != Some(q.sql.as_str()) {
                cv.replace_text(cx, &q.sql);
            }
            cv.lazy_init_session();
            if let Some(session) = &cv.session {
                let mut doc = session.document().clone();
                doc.clear_decorations();
                for (id, prob) in q.problems.iter().enumerate() {
                    let start = byte_offset_to_position(&q.sql, prob.start);
                    let end = byte_offset_to_position(&q.sql, prob.end);
                    doc.add_decoration(Decoration::new(id, start, end, DecorationType::Error));
                }
                let spans: Vec<SemanticSpan> = q
                    .highlights
                    .iter()
                    .map(|h| SemanticSpan {
                        start: byte_offset_to_position(&q.sql, h.start),
                        end: byte_offset_to_position(&q.sql, h.end),
                        kind: Some(match h.kind {
                            SqlHighlightKind::Keyword => SemanticKind::Keyword,
                            SqlHighlightKind::Parameter => SemanticKind::Parameter,
                        }),
                        struck: false,
                    })
                    .collect();
                doc.set_semantic(spans);
            }
            cv.redraw(cx);
        }

        let prob_wrap = qp.view(id!(problem_wrap));
        if let Some(first) = q.problems.first() {
            prob_wrap.set_visible(cx, true);
            prob_wrap
                .label(id!(problem_chip.problem_lbl))
                .set_text(cx, &format!("{} — {SNAPSHOT_NOTE}", first.message));
        } else if q.confirm_keyword.is_some() {
            prob_wrap.set_visible(cx, true);
            prob_wrap
                .label(id!(problem_chip.problem_lbl))
                .set_text(cx, "This statement changes data. Press again to run it.");
        } else {
            prob_wrap.set_visible(cx, false);
        }

        let show_params_row = !q.params.is_empty();
        let params_row = qp.view(id!(params_row));
        params_row.set_visible(cx, show_params_row);
        if show_params_row {
            let inputs = params_row.view(id!(params_inputs));
            inputs.set_visible(cx, true);
            let pw = params_width(&q.params);
            inputs
                .portal_list(id!(params_list))
                .apply_over(cx, live! { width: (pw) });
            inputs.portal_list(id!(params_list)).redraw(cx);
        }

        let res_active = if q.pane == QueryPane::Results {
            1.0
        } else {
            0.0
        };
        let out_active = if q.pane == QueryPane::Output {
            1.0
        } else {
            0.0
        };
        let res_color = if q.pane == QueryPane::Results {
            vec4(0.831, 0.839, 0.851, 1.0) // #d4d6d9
        } else {
            vec4(0.553, 0.565, 0.584, 1.0) // #8d9095
        };
        let out_color = if q.pane == QueryPane::Output {
            vec4(0.831, 0.839, 0.851, 1.0) // #d4d6d9
        } else {
            vec4(0.553, 0.565, 0.584, 1.0) // #8d9095
        };
        qp.button(id!(query_pane_bar.results_tab)).apply_over(
            cx,
            live! { draw_bg: { active: (res_active) }, draw_text: { color: (res_color) } },
        );
        let output_label = if q.output.is_empty() {
            "Output".to_string()
        } else {
            format!("Output ({})", q.output.len())
        };
        let out_btn = qp.button(id!(query_pane_bar.output_tab));
        out_btn.set_text(cx, &output_label);
        out_btn.apply_over(
            cx,
            live! { draw_bg: { active: (out_active) }, draw_text: { color: (out_color) } },
        );
    }

    fn sync_filter_row(&self, cx: &mut Cx) {
        let row = self.view.view(id!(main.filter_row));
        row.set_visible(cx, self.filter_open && self.data.query.is_none());
        if !self.filter_open || self.data.query.is_some() {
            return;
        }
        let col = self
            .data
            .columns
            .get(self.filter_col_idx)
            .map(String::as_str)
            .unwrap_or("");
        row.button(id!(filter_col)).set_text(cx, col);
        let op = FILTER_OPS.get(self.filter_op_idx).copied().unwrap_or("=");
        row.button(id!(filter_op)).set_text(cx, op);
        row.view(id!(filter_val_wrap))
            .set_visible(cx, self.filter_op_idx < 6);
    }

    fn open_editor(&mut self, cx: &mut Cx, row: usize, col: usize, rect: Rect) {
        let current = self
            .data
            .rows
            .get(row)
            .and_then(|r| r.get(col))
            .and_then(|v| v.as_deref())
            .unwrap_or("");
        self.editing = Some((row, col));
        let editor = self.view.text_input(id!(cell_frame.cell_editor));
        editor.set_text(cx, current);
        let frame = self.view.view(id!(cell_frame));
        frame.apply_over(
            cx,
            live! {
                // `abs_pos` is in window coordinates, like the hit rect.
                abs_pos: (vec2(rect.pos.x as f32, rect.pos.y as f32)),
                width: (rect.size.x),
                height: (rect.size.y)
            },
        );
        frame.set_visible(cx, true);
        self.focus_editor = true;
        self.redraw(cx);
    }

    fn close_editor(&mut self, cx: &mut Cx) {
        self.editing = None;
        self.view.view(id!(cell_frame)).set_visible(cx, false);
        self.redraw(cx);
    }

    /// Extracts the [`Command`] triggered in the current frame.
    pub fn command(&mut self, actions: &Actions) -> Option<Command> {
        for a in actions {
            if let Some(w) = a.downcast_ref::<WidgetAction>()
                && w.widget_uid == self.widget_uid()
                && let Some(GridWidgetAction::Cmd(cmd)) =
                    w.action.downcast_ref::<GridWidgetAction>()
            {
                return Some(cmd.clone());
            }
        }
        if let Some((text, _)) = self
            .view
            .text_input(id!(cell_frame.cell_editor))
            .returned(actions)
            && let Some((row, col)) = self.editing
            && let Some(column) = self.data.columns.get(col).cloned()
        {
            return Some(Command::Edit { row, column, text });
        }
        if self
            .view
            .button(id!(main.toolbar.refresh_btn.btn))
            .clicked(actions)
        {
            return Some(Command::Refresh);
        }
        if self
            .view
            .button(id!(main.toolbar.insert_btn))
            .clicked(actions)
        {
            return Some(Command::InsertRow);
        }
        if self
            .view
            .button(id!(main.toolbar.delete_btn))
            .clicked(actions)
            && let Some(row) = self.selected_row
        {
            return Some(Command::DeleteRow(row));
        }
        if self
            .view
            .button(id!(main.toolbar.save_group.save_btn))
            .clicked(actions)
        {
            return Some(Command::Save);
        }
        if self
            .view
            .button(id!(main.toolbar.save_group.discard_btn))
            .clicked(actions)
        {
            return Some(Command::Discard);
        }
        if self
            .view
            .button(id!(main.toolbar.add_filter_btn))
            .clicked(actions)
        {
            self.filter_open = !self.filter_open;
            self.filter_dirty = true;
        }
        if self.filter_open {
            if self
                .view
                .button(id!(main.filter_row.filter_col))
                .clicked(actions)
                && !self.data.columns.is_empty()
            {
                self.filter_col_idx = (self.filter_col_idx + 1) % self.data.columns.len();
                self.filter_dirty = true;
            }
            if self
                .view
                .button(id!(main.filter_row.filter_op))
                .clicked(actions)
            {
                self.filter_op_idx = (self.filter_op_idx + 1) % FILTER_OPS.len();
                self.filter_dirty = true;
            }
            if self
                .view
                .button(id!(main.filter_row.filter_cancel))
                .clicked(actions)
            {
                self.filter_open = false;
                self.filter_dirty = true;
            }
            if self
                .view
                .button(id!(main.filter_row.filter_add))
                .clicked(actions)
                && let Some(column) = self.data.columns.get(self.filter_col_idx).cloned()
            {
                let value = self
                    .view
                    .text_input(id!(main.filter_row.filter_val_wrap.filter_val))
                    .text();
                self.filter_open = false;
                self.filter_dirty = true;
                return Some(Command::AddFilter {
                    column,
                    op_index: self.filter_op_idx,
                    value,
                });
            }
        }
        let tabs = self.view.portal_list(id!(main.tabs_bar.tabs_list));
        for (i, item) in tabs.items_with_actions(actions) {
            if item.button(id!(tab_close)).clicked(actions) {
                return Some(Command::CloseTab(i));
            }
            if item.button(id!(tab_btn)).clicked(actions) {
                return Some(Command::SelectTab(i));
            }
        }
        let chips = self.view.portal_list(id!(main.toolbar.chips_list));
        for (i, item) in chips.items_with_actions(actions) {
            if item.button(id!(chip_close)).clicked(actions) {
                return Some(Command::RemoveFilter(i));
            }
        }
        if self
            .view
            .button(id!(main.query_panel.query_toolbar.run_btn))
            .clicked(actions)
        {
            return Some(Command::RunQuery);
        }
        if self
            .view
            .button(id!(main.query_panel.query_pane_bar.results_tab))
            .clicked(actions)
        {
            return Some(Command::ShowQueryPane {
                pane: QueryPane::Results,
            });
        }
        if self
            .view
            .button(id!(main.query_panel.query_pane_bar.output_tab))
            .clicked(actions)
        {
            return Some(Command::ShowQueryPane {
                pane: QueryPane::Output,
            });
        }
        let params_list =
            self.view
                .portal_list(id!(main.query_panel.params_row.params_inputs.params_list));
        for (i, item) in params_list.items_with_actions(actions) {
            if let Some(value) = item.text_input(id!(param_input)).changed(actions)
                && let Some(q) = &self.data.query
                && let Some((name, _)) = q.params.get(i)
            {
                return Some(Command::SetParam {
                    name: name.clone(),
                    value,
                });
            }
        }
        None
    }
}

impl DataGridViewRef {
    pub fn set_view(&self, cx: &mut Cx, data: GridView) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_view(cx, data);
        }
    }

    pub fn command(&self, actions: &Actions) -> Option<Command> {
        self.borrow_mut()
            .and_then(|mut inner| inner.command(actions))
    }
}
