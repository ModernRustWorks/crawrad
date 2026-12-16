//! Data Explorer glue: state in `crawrad_host::data_explorer`, drawing in `makepad_code_editor`.

use crawrad_actions::Panel;
use makepad_code_editor::{DataGridViewWidgetRefExt as _, DataTreeViewWidgetRefExt as _};
use makepad_widgets::*;

use super::{IdeApp, layout};

impl IdeApp {
    pub(super) fn open_data_explorer(&mut self, cx: &mut Cx) {
        self.data_explorer.set_waker(SignalToUI::set_ui_signal);
        let doc = self.host.doc().map(|d| d.ir());
        self.data_explorer
            .refresh_connections(doc, self.membro().as_deref());
        self.paint_data_explorer(cx);
    }

    pub(super) fn pump_data_explorer(&mut self, cx: &mut Cx) {
        if self.data_explorer.pump() {
            self.paint_data_explorer(cx);
        }
    }

    pub(super) fn paint_data_explorer(&mut self, cx: &mut Cx) {
        let dock = self.dock();
        dock.item(layout::tab_of(Panel::Data))
            .data_tree_view(id!(data_tree))
            .set_rows(cx, self.data_explorer.tree_rows());
        if self.data_explorer.active_table_name().is_some() {
            dock.item(layout::tab_of(Panel::DataGrid))
                .data_grid_view(id!(data_grid))
                .set_view(cx, self.data_explorer.grid_view());
        }
    }

    pub(super) fn data_explorer_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let dock = self.dock();
        let tree_cmd = dock
            .item(layout::tab_of(Panel::Data))
            .data_tree_view(id!(data_tree))
            .command(actions);
        let grid_cmd = dock
            .item(layout::tab_of(Panel::DataGrid))
            .data_grid_view(id!(data_grid))
            .command(actions);
        let mut any = false;
        for cmd in [tree_cmd, grid_cmd].into_iter().flatten() {
            any = true;
            if self.data_explorer.apply(cmd).show_grid {
                self.show_panel(cx, Panel::DataGrid);
                self.escrever_rotulos_das_abas(cx);
            }
        }
        if any {
            self.paint_data_explorer(cx);
        }
    }
}
