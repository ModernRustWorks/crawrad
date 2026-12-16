//! The Data Explorer side panel: connection tree, tables, and columns.

use makepad_widgets::*;

/// Kind of row in the Data Explorer tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataTreeRowKind {
    Connection,
    Group,
    Table,
    Column { pk: bool, not_null: bool },
}

/// One flattened row passed to [`DataTreeView`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataTreeRow {
    pub depth: u8,
    pub label: String,
    pub detail: String,
    pub kind: DataTreeRowKind,
    pub expanded: bool,
    pub selected: bool,
}

/// Actions emitted by [`DataTreeView`].
#[derive(Clone, Debug, DefaultNone, PartialEq)]
pub enum DataTreeAction {
    None,
    Toggle(usize),
    OpenTable(usize),
    Connect,
}

/// Computed presentation attributes for a [`DataTreeRow`].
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

/// Pure layout helper for a single [`DataTreeRow`].
pub fn row_layout(row: &DataTreeRow) -> TreeRowLayout {
    let indent = match row.depth {
        0 => 0.0,
        1 => 16.0,
        2 => 32.0,
        _ => 52.0,
    };
    let show_chevron = !matches!(row.kind, DataTreeRowKind::Column { .. });
    let show_pk = matches!(row.kind, DataTreeRowKind::Column { pk: true, .. });
    let mono = matches!(row.kind, DataTreeRowKind::Column { .. });
    let bold = matches!(row.kind, DataTreeRowKind::Connection);
    let selected_table = row.selected && matches!(row.kind, DataTreeRowKind::Table);
    let detail_text = match row.kind {
        DataTreeRowKind::Connection | DataTreeRowKind::Table if !row.detail.is_empty() => {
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

    DataTreeRowItem = <View> {
        width: Fill, height: 22.0,
        flow: Overlay,
        show_bg: true,
        draw_bg: { color: #x00000000 }
        btn = <Button> {
            width: Fill, height: Fill, margin: 0.0, padding: 0.0, text: ""
            draw_bg: { border_size: 0.0, color: #x00000000, color_hover: #x26292e, color_down: #x26292e }
        }
        face = <View> {
            width: Fill, height: Fill,
            flow: Right, align: { y: 0.5 },
            padding: { left: 8.0, right: 10.0 },
            spacing: 0.0,
            indent_spacer = <View> { width: 0.0, height: 1.0 }
            chevron = <DataTreeChevron> { margin: { right: 4.0 } }
            pk = <DataPkBadge> { visible: false }
            // A `Label` cannot hide (it draws "" as a space): the frame hides.
            name_lbl = <View> {
                visible: false,
                width: Fit, height: Fit,
                text = <Label> {
                    width: Fit, height: Fit,
                    draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } color: #d4d6d9 }
                    text: ""
                }
            }
            // A `Label` cannot hide (it draws "" as a space): the frame hides.
            name_bold = <View> {
                visible: false,
                width: Fit, height: Fit,
                text = <Label> {
                    width: Fit, height: Fit,
                    draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 9.0 } color: #d4d6d9 }
                    text: ""
                }
            }
            // A `Label` cannot hide (it draws "" as a space): the frame hides.
            name_mono = <View> {
                visible: false,
                width: Fit, height: Fit,
                text = <Label> {
                    width: Fit, height: Fit,
                    draw_text: { text_style: <THEME_FONT_CODE> { font_size: 8.5 } color: #d4d6d9 }
                    text: ""
                }
            }
            // A `Label` cannot hide (it draws "" as a space): the frame hides.
            detail_lbl = <View> {
                visible: false,
                width: Fit, height: Fit,
                margin: { left: 6.0 },
                text = <Label> {
                    width: Fit, height: Fit,
                    draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #x8d9095 }
                    text: ""
                }
            }
            // A `Label` cannot hide (it draws "" as a space): the frame hides.
            detail_mono = <View> {
                visible: false,
                width: Fit, height: Fit,
                margin: { left: 6.0 },
                text = <Label> {
                    width: Fit, height: Fit,
                    draw_text: { text_style: <THEME_FONT_CODE> { font_size: 8.5 } color: #x8d9095 }
                    text: ""
                }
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
            DataTreeRowItem = <DataTreeRowItem> {}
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
    rows: Vec<DataTreeRow>,
    #[rust]
    connect_enabled: bool,
}

impl Widget for DataTreeView {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        let actions = cx.capture_actions(|cx| self.view.handle_event(cx, event, scope));
        let act = self.action(&actions);
        if act != DataTreeAction::None {
            cx.widget_action(self.widget_uid(), &scope.path, act);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let rows = &self.rows;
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
                let item = list.item(cx, i, live_id!(DataTreeRowItem));
                let bg = if layout.selected_table {
                    vec4(0.227, 0.165, 0.133, 1.0) // #3a2a22
                } else {
                    vec4(0.0, 0.0, 0.0, 0.0)
                };
                item.apply_over(cx, live! { draw_bg: { color: (bg) } });
                item.view(id!(face.indent_spacer))
                    .apply_over(cx, live! { width: (layout.indent) });
                let chevron_shown = if layout.show_chevron { 1.0 } else { 0.0 };
                let open = if row.expanded { 1.0 } else { 0.0 };
                let chev = item.view(id!(face.chevron));
                chev.set_visible(cx, layout.show_chevron);
                chev.view(id!(chevron_glyph)).apply_over(
                    cx,
                    live! { draw_bg: { open: (open), shown: (chevron_shown) } },
                );
                item.view(id!(face.pk)).set_visible(cx, layout.show_pk);

                let text_color = if layout.selected_table {
                    vec4(1.0, 0.851, 0.780, 1.0) // #ffd9c7
                } else {
                    vec4(0.831, 0.839, 0.851, 1.0) // #d4d6d9
                };

                // One label per face, picked by visibility: a text style cannot be
                // swapped at runtime, only a colour can.
                let face = if layout.bold {
                    id!(face.name_bold.text)
                } else if layout.mono {
                    id!(face.name_mono.text)
                } else {
                    id!(face.name_lbl.text)
                };
                for name in [
                    id!(face.name_lbl.text),
                    id!(face.name_bold.text),
                    id!(face.name_mono.text),
                ] {
                    let lbl = item.label(name);
                    item.view(&name[..2]).set_visible(cx, name == face);
                    lbl.set_text(cx, if name == face { &row.label } else { "" });
                    if name == face {
                        lbl.apply_over(cx, live! { draw_text: { color: (text_color) } });
                    }
                }
                let detail = if layout.mono {
                    id!(face.detail_mono.text)
                } else {
                    id!(face.detail_lbl.text)
                };
                for name in [id!(face.detail_lbl.text), id!(face.detail_mono.text)] {
                    let lbl = item.label(name);
                    let shown = name == detail && !layout.detail_text.is_empty();
                    item.view(&name[..2]).set_visible(cx, shown);
                    lbl.set_text(cx, if shown { &layout.detail_text } else { "" });
                }

                item.draw_all(cx, scope);
            },
        )
    }
}

impl DataTreeView {
    /// Updates the displayed tree rows.
    pub fn set_rows(&mut self, cx: &mut Cx, rows: Vec<DataTreeRow>) {
        self.rows = rows;
        self.view
            .button(id!(header.connect_btn))
            .set_enabled(cx, self.connect_enabled);
        self.view.portal_list(id!(list)).redraw(cx);
        self.redraw(cx);
    }

    /// Extracts the [`DataTreeAction`] triggered in the current frame.
    pub fn action(&mut self, actions: &Actions) -> DataTreeAction {
        for a in actions {
            if let Some(w) = a.downcast_ref::<WidgetAction>()
                && w.widget_uid == self.widget_uid()
                && let Some(act) = w.action.downcast_ref::<DataTreeAction>()
            {
                return act.clone();
            }
        }
        if self.connect_enabled && self.view.button(id!(header.connect_btn)).clicked(actions) {
            return DataTreeAction::Connect;
        }
        let list = self.view.portal_list(id!(list));
        for (i, item) in list.items_with_actions(actions) {
            if item.button(id!(face.chevron.chevron_btn)).clicked(actions) {
                return DataTreeAction::Toggle(i);
            }
            if !item.button(id!(btn)).clicked(actions) {
                continue;
            }
            if let Some(row) = self.rows.get(i) {
                return match row.kind {
                    DataTreeRowKind::Table => DataTreeAction::OpenTable(i),
                    _ => DataTreeAction::Toggle(i),
                };
            }
        }
        DataTreeAction::None
    }
}

impl DataTreeViewRef {
    pub fn set_rows(&self, cx: &mut Cx, rows: Vec<DataTreeRow>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_rows(cx, rows);
        }
    }

    pub fn action(&self, actions: &Actions) -> DataTreeAction {
        self.borrow_mut()
            .map_or(DataTreeAction::None, |mut inner| inner.action(actions))
    }
}
