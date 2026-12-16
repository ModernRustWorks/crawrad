//! Data Explorer glue: state in `crawrad_host::data_explorer`, drawing in `makepad_code_editor`.

use crawrad_actions::Panel;
use makepad_code_editor::data_grid_view::DataGridViewRef;
use makepad_code_editor::data_tree_view::DataTreeViewRef;
use makepad_code_editor::{DataGridViewWidgetRefExt as _, DataTreeViewWidgetRefExt as _};
use makepad_widgets::*;

use super::{IdeApp, layout};

impl IdeApp {
    pub(super) fn open_data_explorer(&mut self, cx: &mut Cx) {
        self.data_explorer.set_waker(SignalToUI::set_ui_signal);
        let (doc, dir) = (self.host.doc().map(|d| d.ir()), self.membro());
        self.data_explorer.refresh_connections(doc, dir.as_deref());
        self.paint_data_explorer(cx);
    }

    pub(super) fn pump_data_explorer(&mut self, cx: &mut Cx) {
        if self.data_explorer.pump() {
            self.paint_data_explorer(cx);
        }
    }

    fn data_views(&self) -> (DataTreeViewRef, DataGridViewRef) {
        let item = |p| self.dock().item(layout::tab_of(p));
        let tree = item(Panel::Data).data_tree_view(id!(data_tree));
        (tree, item(Panel::DataGrid).data_grid_view(id!(data_grid)))
    }

    pub(super) fn paint_data_explorer(&mut self, cx: &mut Cx) {
        let (tree, grid) = self.data_views();
        tree.set_rows(cx, self.data_explorer.tree_rows());
        grid.set_view(cx, self.data_explorer.grid_view());
    }

    pub(super) fn data_explorer_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let (tree, grid) = self.data_views();
        for cmd in [tree.command(actions), grid.command(actions)]
            .into_iter()
            .flatten()
        {
            let show_grid = self.data_explorer.apply(cmd).show_grid;
            self.after_data_change(cx, show_grid);
        }
    }

    fn after_data_change(&mut self, cx: &mut Cx, show_grid: bool) {
        if show_grid {
            self.show_panel(cx, Panel::DataGrid);
        }
        self.paint_data_explorer(cx);
    }
}
