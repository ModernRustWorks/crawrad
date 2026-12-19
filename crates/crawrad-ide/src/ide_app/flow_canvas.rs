//! Thin IDE glue for the `.crawflow` flow canvas.

use crawrad_runtime_makepad::{CrawradFlowViewRef, CrawradFlowViewWidgetRefExt};

use super::*;

impl IdeApp {
    fn flow_widget(&self) -> CrawradFlowViewRef {
        let design = self.painel(Panel::Design);
        design.crawrad_flow_view(id!(designer_row.flow_container.flow_view))
    }

    /// NOT the active file: that one is the form's, and saving writes the form there.
    pub(crate) fn open_flow(&mut self, cx: &mut Cx, path: &std::path::Path) {
        match crawrad_host::flow_doc::FlowDoc::open(path) {
            Ok(doc) => {
                self.flow_widget().set_picture(cx, doc.picture());
                self.flow_doc = Some(doc);
                self.show_center(cx, Center::Flow);
            }
            Err(said) => self.status = Some(said),
        }
    }

    pub(crate) fn flow_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let (view, Some(doc)) = (self.flow_widget(), self.flow_doc.as_mut()) else {
            return;
        };
        view.selected(actions).inspect(|i| doc.select(*i));
        match view
            .open(actions)
            .map(|(scene, handler)| doc.target(scene, handler))
        {
            Some(Ok((file, Some(handler)))) => _ = self.open_unit_at_handler(cx, file, &handler),
            Some(Ok((file, None))) => self.abrir_no_editor(cx, file),
            Some(Err(said)) => self.status = Some(said),
            None => {}
        }
    }
}
