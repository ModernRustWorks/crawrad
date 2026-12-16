//! The Data Explorer side panel: connection tree, tables, and columns.

use crawrad_data_view::{Command, TreeRow, TreeRowKind};
use makepad_widgets::*;

/// Computed presentation attributes for a [`TreeRow`].
#[derive(Clone, Debug, PartialEq)]
pub struct TreeRowLayout {
    pub indent: f64,
    pub show_chevron: bool,
    pub show_pk: bool,
    pub detail_text: String,
    pub mono: bool,
    pub bold: bool,
    pub selected_table: bool,
}

/// Advance of one character of the 8.5 pt code face, in px.
pub const CODE_CHAR_WIDTH: f64 = 7.0;

/// The name column of each run of column rows: as wide as that table's
/// longest column name, so every type starts at the same x. Rows that are
/// not columns answer 0.
pub fn column_name_widths(rows: &[TreeRow]) -> Vec<f64> {
    let mut widths = vec![0.0; rows.len()];
    let mut i = 0;
    while i < rows.len() {
        if !matches!(rows[i].kind, TreeRowKind::Column { .. }) {
            i += 1;
            continue;
        }
        let start = i;
        while i < rows.len() && matches!(rows[i].kind, TreeRowKind::Column { .. }) {
            i += 1;
        }
        let longest = rows[start..i]
            .iter()
            .map(|r| r.label.chars().count())
            .max()
            .unwrap_or(0);
        let width = longest as f64 * CODE_CHAR_WIDTH + 12.0;
        widths[start..i].fill(width);
    }
    widths
}

/// Pure layout helper for a single [`TreeRow`].
pub fn row_layout(row: &TreeRow) -> TreeRowLayout {
    let indent = match row.depth {
        0 => 0.0,
        1 => 16.0,
        2 => 32.0,
        _ => 52.0,
    };
    let show_chevron = !matches!(row.kind, TreeRowKind::Column { .. });
    let show_pk = matches!(row.kind, TreeRowKind::Column { pk: true, .. });
    let mono = matches!(row.kind, TreeRowKind::Column { .. });
    let bold = matches!(row.kind, TreeRowKind::Connection);
    let selected_table = row.selected && matches!(row.kind, TreeRowKind::Table);
    let detail_text = match row.kind {
        TreeRowKind::Connection | TreeRowKind::Table if !row.detail.is_empty() => {
            format!("· {}", row.detail)
        }
        _ => row.detail.clone(),
    };
    TreeRowLayout {
        indent,
        show_chevron,
        show_pk,
        detail_text,
        mono,
        bold,
        selected_table,
    }
}

#[derive(Clone, Debug, DefaultNone, PartialEq)]
enum TreeWidgetAction {
    None,
    Cmd(Command),
}

live_design! {
    use link::shaders::*;
    use link::widgets::*;
    use link::theme::*;

    DataTreeChevron = <View> {
        width: 14.0, height: 14.0,
        flow: Overlay,
        chevron_glyph = <View> {
            width: 14.0, height: 14.0,
            show_bg: true,
            draw_bg: {
                instance open: 1.0
                instance shown: 1.0
                fn pixel(self) -> vec4 {
                    let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                    let c = self.rect_size * 0.5;
                    if self.open > 0.5 {
                        sdf.move_to(c.x - 3.0, c.y - 1.5);
                        sdf.line_to(c.x, c.y + 1.5);
                        sdf.line_to(c.x + 3.0, c.y - 1.5);
                    } else {
                        sdf.move_to(c.x - 1.5, c.y - 3.0);
                        sdf.line_to(c.x + 1.5, c.y);
                        sdf.line_to(c.x - 1.5, c.y + 3.0);
                    }
                    sdf.stroke(#x8d9095 * self.shown, 1.2);
                    return sdf.result;
                }
            }
        }
        chevron_btn = <Button> {
            width: Fill, height: Fill, margin: 0.0, padding: 0.0, text: ""
            draw_bg: { border_size: 0.0, color: #x00000000, color_hover: #x00000000, color_down: #x00000000 }
        }
    }

    DataPkBadge = <RoundedView> {
        width: Fit, height: 14.0,
        margin: { right: 6.0 },
        padding: { left: 4.0, right: 4.0 },
        align: { y: 0.5 },
        draw_bg: { border_radius: 2.0, color: #x3a2a22 }
        <Label> {
            width: Fit, height: Fit,
            draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 7.5 } color: #e8622c }
            text: "PK"
        }
    }

    // One template per kind of row: a text style cannot be swapped at
    // runtime, and a `Label` cannot hide, so each kind carries its own faces.
    DataTreeRowBase = <View> {
        width: Fill, height: 22.0,
        flow: Overlay,
        show_bg: true,
        draw_bg: { color: #x00000000 }
        btn = <Button> {
            width: Fill, height: Fill, margin: 0.0, padding: 0.0, text: ""
            draw_bg: { border_size: 0.0, color: #x00000000, color_hover: #x26292e, color_down: #x26292e }
        }
    }

    DataTreeConnRow = <DataTreeRowBase> {
        face = <View> {
            width: Fill, height: Fill,
            flow: Right, align: { y: 0.5 },
            padding: { left: 8.0, right: 10.0 },
            indent_spacer = <View> { width: 0.0, height: 1.0 }
            chevron = <DataTreeChevron> { margin: { right: 4.0 } }
            name_lbl = <Label> {
                width: Fit, height: Fit,
                draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 9.0 } color: #xe6e7e9 }
                text: ""
            }
            detail_lbl = <Label> {
                width: Fit, height: Fit,
                margin: { left: 6.0 },
                draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #x8d9095 }
                text: ""
            }
        }
    }

    DataTreePlainRow = <DataTreeRowBase> {
        face = <View> {
            width: Fill, height: Fill,
            flow: Right, align: { y: 0.5 },
            padding: { left: 8.0, right: 10.0 },
            indent_spacer = <View> { width: 0.0, height: 1.0 }
            chevron = <DataTreeChevron> { margin: { right: 4.0 } }
            name_lbl = <Label> {
                width: Fit, height: Fit,
                draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } color: #d4d6d9 }
                text: ""
            }
            detail_lbl = <Label> {
                width: Fit, height: Fit,
                margin: { left: 6.0 },
                draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #x8d9095 }
                text: ""
            }
        }
    }

    // A column: three fixed columns -- the PK slot, the name, the type.
    DataTreeColumnRow = <DataTreeRowBase> {
        face = <View> {
            width: Fill, height: Fill,
            flow: Right, align: { y: 0.5 },
            padding: { left: 8.0, right: 10.0 },
            indent_spacer = <View> { width: 52.0, height: 1.0 }
            pk_slot = <View> {
                width: 28.0, height: Fit,
                pk = <DataPkBadge> {}
            }
            name_box = <View> {
                width: 80.0, height: Fit,
                name_lbl = <Label> {
                    width: Fit, height: Fit,
                    draw_text: { text_style: <THEME_FONT_CODE> { font_size: 8.5 } color: #d4d6d9 }
                    text: ""
                }
            }
            detail_lbl = <Label> {
                width: Fit, height: Fit,
                draw_text: { text_style: <THEME_FONT_CODE> { font_size: 8.5 } color: #x8d9095 }
                text: ""
            }
        }
    }

    pub DataTreeView = {{DataTreeView}} {
        width: Fill, height: Fill,
        flow: Down,
        show_bg: true,
        draw_bg: { color: #x1f2023 }

        header = <View> {
            width: Fill, height: 34.0,
            flow: Right, align: { y: 0.5 },
            padding: { left: 12.0, right: 10.0 },
            show_bg: true,
            draw_bg: { color: #x202124 }
            heading = <Label> {
                width: Fill, height: Fit,
                draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 8.5 } color: #x8d9095 }
                text: "DATA EXPLORER"
            }
            connect_btn = <Button> {
                width: Fit, height: 22.0,
                padding: { left: 8.0, right: 8.0 },
                text: "+ Connect"
                draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #x8d9095 color_hover: #x8d9095 }
                draw_bg: { border_radius: 3.0, border_size: 1.0, color: #x202124, color_hover: #x202124, color_down: #x202124, border_color_1: #x2e3034, border_color_2: #x2e3034 }
            }
        }
        <View> { width: Fill, height: 1.0, show_bg: true, draw_bg: { color: #x2e3034 } }

        list = <PortalList> {
            width: Fill, height: Fill,
            scroll_bar: <ScrollBar> {}
            DataTreeConnRow = <DataTreeConnRow> {}
            DataTreePlainRow = <DataTreePlainRow> {}
            DataTreeColumnRow = <DataTreeColumnRow> {}
        }

        <View> { width: Fill, height: 1.0, show_bg: true, draw_bg: { color: #x2e3034 } }
        footer = <View> {
            width: Fill, height: Fit,
            padding: { left: 12.0, right: 12.0, top: 8.0, bottom: 8.0 },
            show_bg: true,
            draw_bg: { color: #x202124 }
            footer_label = <Label> {
                width: Fill, height: Fit,
                draw_text: {
                    wrap: Word,
                    text_style: <THEME_FONT_REGULAR> { font_size: 8.0 }
                    color: #x8d9095
                }
                text: "Connections come from the project's forms (conn1) or are added here. Passwords stay in the OS keychain, never in the project."
            }
        }
    }
}

/// Side panel tree widget for Data Explorer connections, tables, and columns.
#[derive(Live, LiveHook, Widget)]
pub struct DataTreeView {
    #[deref]
    view: View,
    #[rust]
    rows: Vec<TreeRow>,
    #[rust]
    connect_enabled: bool,
}

impl Widget for DataTreeView {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        let actions = cx.capture_actions(|cx| self.view.handle_event(cx, event, scope));
        if let Some(cmd) = self.command(&actions) {
            cx.widget_action(self.widget_uid(), &scope.path, TreeWidgetAction::Cmd(cmd));
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let rows = &self.rows;
        let name_widths = column_name_widths(rows);
        crate::portal_rows::draw_portal_rows(
            &mut self.view,
            cx,
            scope,
            walk,
            rows.len(),
            |cx, scope, list, i| {
                let Some(row) = rows.get(i) else {
                    return;
                };
                let layout = row_layout(row);
                let template = match row.kind {
                    TreeRowKind::Connection => live_id!(DataTreeConnRow),
                    TreeRowKind::Column { .. } => live_id!(DataTreeColumnRow),
                    _ => live_id!(DataTreePlainRow),
                };
                let item = list.item(cx, i, template);
                let bg = if layout.selected_table {
                    vec4(0.227, 0.165, 0.133, 1.0) // #3a2a22
                } else {
                    vec4(0.0, 0.0, 0.0, 0.0)
                };
                item.apply_over(cx, live! { draw_bg: { color: (bg) } });
                item.label(id!(face.detail_lbl))
                    .set_text(cx, &layout.detail_text);
                if let TreeRowKind::Column { .. } = row.kind {
                    item.view(id!(face.pk_slot.pk))
                        .set_visible(cx, layout.show_pk);
                    let width = name_widths.get(i).copied().unwrap_or(80.0);
                    item.view(id!(face.name_box))
                        .apply_over(cx, live! { width: (width) });
                    item.label(id!(face.name_box.name_lbl))
                        .set_text(cx, &row.label);
                } else {
                    item.view(id!(face.indent_spacer))
                        .apply_over(cx, live! { width: (layout.indent) });
                    let open = if row.expanded { 1.0 } else { 0.0 };
                    item.view(id!(face.chevron.chevron_glyph))
                        .apply_over(cx, live! { draw_bg: { open: (open), shown: 1.0 } });
                    let text_color = if layout.selected_table {
                        vec4(1.0, 0.851, 0.780, 1.0) // #ffd9c7
                    } else if layout.bold {
                        vec4(0.902, 0.906, 0.914, 1.0) // #e6e7e9
                    } else {
                        vec4(0.831, 0.839, 0.851, 1.0) // #d4d6d9
                    };
                    let name = item.label(id!(face.name_lbl));
                    name.set_text(cx, &row.label);
                    name.apply_over(cx, live! { draw_text: { color: (text_color) } });
                }

                item.draw_all(cx, scope);
            },
        )
    }
}

impl DataTreeView {
    /// Updates the displayed tree rows.
    pub fn set_rows(&mut self, cx: &mut Cx, rows: Vec<TreeRow>) {
        self.rows = rows;
        self.view
            .button(id!(header.connect_btn))
            .set_enabled(cx, self.connect_enabled);
        self.view.portal_list(id!(list)).redraw(cx);
        self.redraw(cx);
    }

    /// Extracts the [`Command`] triggered in the current frame.
    pub fn command(&self, actions: &Actions) -> Option<Command> {
        for a in actions {
            if let Some(w) = a.downcast_ref::<WidgetAction>()
                && w.widget_uid == self.widget_uid()
                && let Some(TreeWidgetAction::Cmd(cmd)) =
                    w.action.downcast_ref::<TreeWidgetAction>()
            {
                return Some(cmd.clone());
            }
        }
        if self.connect_enabled && self.view.button(id!(header.connect_btn)).clicked(actions) {
            return Some(Command::Connect);
        }
        let list = self.view.portal_list(id!(list));
        for (i, item) in list.items_with_actions(actions) {
            if item.button(id!(face.chevron.chevron_btn)).clicked(actions) {
                return Some(Command::ToggleRow(i));
            }
            if !item.button(id!(btn)).clicked(actions) {
                continue;
            }
            if let Some(row) = self.rows.get(i) {
                return Some(match row.kind {
                    TreeRowKind::Table => Command::OpenTable(i),
                    _ => Command::ToggleRow(i),
                });
            }
        }
        None
    }
}

impl DataTreeViewRef {
    pub fn set_rows(&self, cx: &mut Cx, rows: Vec<TreeRow>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_rows(cx, rows);
        }
    }

    pub fn command(&self, actions: &Actions) -> Option<Command> {
        self.borrow().and_then(|inner| inner.command(actions))
    }
}
