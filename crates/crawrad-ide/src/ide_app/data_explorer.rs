//! The Data Explorer glue: state in `crawrad_host::data_explorer`,
//! drawing in `data_tree_view` and `data_grid_view`; here only the wires.

use crawrad_actions::Panel;
use crawrad_host::data_explorer::TreeRowKind as HKind;
use makepad_code_editor::data_grid_view::{
    DataGridAction as GA, DataGridViewData, DataGridViewWidgetRefExt,
};
use makepad_code_editor::data_tree_view::{
    DataTreeAction as TA, DataTreeRow, DataTreeRowKind as WKind, DataTreeViewWidgetRefExt,
};
use makepad_widgets::*;

use super::{IdeApp, layout};

impl IdeApp {
    pub(super) fn open_data_explorer(&mut self, cx: &mut Cx) {
        let doc = self.host.doc().map(|d| d.ir());
        let dir = self.membro();
        self.data_explorer.refresh_connections(doc, dir.as_deref());
        self.paint_data_explorer(cx);
    }

    pub(super) fn pump_data_explorer(&mut self, cx: &mut Cx) {
        if self.data_explorer.pump() {
            self.paint_data_explorer(cx);
        }
    }

    pub(super) fn paint_data_explorer(&mut self, cx: &mut Cx) {
        let rows = self
            .data_explorer
            .tree_rows()
            .into_iter()
            .map(|r| DataTreeRow {
                depth: r.depth,
                label: r.label,
                detail: r.detail,
                kind: match r.kind {
                    HKind::Connection => WKind::Connection,
                    HKind::Group => WKind::Group,
                    HKind::Table => WKind::Table,
                    HKind::Column { pk, not_null } => WKind::Column { pk, not_null },
                },
                expanded: r.expanded,
                selected: r.selected,
            })
            .collect();
        let dock = self.dock();
        dock.item(layout::tab_of(Panel::Data))
            .data_tree_view(id!(data_tree))
            .set_rows(cx, rows);
        if let Some(g) = self.data_explorer.grid_view_data() {
            let data = DataGridViewData {
                columns: g.columns,
                key: g.key,
                rows: g.rows,
                pending_cells: g.pending_cells,
                pending_rows: g.pending_rows,
                deleted_rows: g.deleted_rows,
                filters: g.filter_parts,
                pending_count: g.pending_count,
                footer: g.footer,
                last_error: g.last_error,
            };
            dock.item(layout::tab_of(Panel::DataGrid))
                .data_grid_view(id!(data_grid))
                .set_view(cx, data);
        }
    }

    pub(super) fn data_explorer_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let dock = self.dock();
        let tree_act = dock
            .item(layout::tab_of(Panel::Data))
            .data_tree_view(id!(data_tree))
            .action(actions);
        let grid_act = dock
            .item(layout::tab_of(Panel::DataGrid))
            .data_grid_view(id!(data_grid))
            .action(actions);
        let mut changed = true;
        match tree_act {
            TA::Toggle(i) => self.data_explorer.toggle_tree_row(i),
            TA::OpenTable(i) => {
                if self.data_explorer.open_table_at(i) {
                    self.show_panel(cx, Panel::DataGrid);
                    self.escrever_rotulos_das_abas(cx);
                }
            }
            TA::Connect | TA::None => changed = false,
        }
        match grid_act {
            GA::Refresh => self.data_explorer.refresh(),
            GA::InsertRow => self.data_explorer.insert_row(),
            GA::DeleteRow(r) => self.data_explorer.delete_row(r),
            GA::RemoveFilter(i) => self.data_explorer.remove_filter(i),
            GA::AddFilter {
                column,
                op_index,
                value,
            } => self.data_explorer.add_filter_parts(column, op_index, value),
            GA::Edit { row, column, text } => self.data_explorer.edit(row, &column, &text),
            GA::Save => self.data_explorer.save(),
            GA::Discard => self.data_explorer.discard(),
            GA::None => {
                if !changed {
                    return;
                }
            }
        }
        self.paint_data_explorer(cx);
    }
}
