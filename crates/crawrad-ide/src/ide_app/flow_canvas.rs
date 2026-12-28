//! Thin IDE glue for the `.crawflow` flow canvas.

use crawrad_runtime_makepad::{CrawradFlowViewRef, CrawradFlowViewWidgetRefExt};

use super::*;
use crawrad_host::flow_tool::Answer;
use serde_json::Value as Json;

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
        let opened = match view.edit(actions).map(|e| doc.edit(e)) {
            Some(edited) => edited
                .inspect(|_| view.set_picture(cx, doc.picture()))
                .transpose(),
            None => view.open(actions).map(|(s, h)| doc.target(s, h)),
        };
        if view.edit(actions).is_some() {
            self.paint_form_check(cx);
        }
        match opened {
            Some(Ok((file, Some(handler)))) => _ = self.open_unit_at_handler(cx, file, &handler),
            Some(Ok((file, None))) => self.abrir_no_editor(cx, file),
            Some(Err(said)) => self.say_on_status(cx, said),
            None => {}
        }
    }

    /// The flow on the canvas, when that is what the center shows.
    pub(super) fn flow_in_front(&self) -> Option<&crawrad_host::flow_doc::FlowDoc> {
        self.flow_doc
            .as_ref()
            .filter(|_| self.center() == Center::Flow)
    }

    /// `Some(undo?)` when Undo/Redo belongs to the open flow.
    pub(super) fn flow_history_action(&self, id: &str) -> Option<bool> {
        crawrad_host::flow_doc::history_of(id).filter(|_| self.flow_in_front().is_some())
    }

    pub(super) fn flow_history(&mut self, cx: &mut Cx, undo: bool) {
        match self.flow_doc.as_mut().map(|doc| doc.step(undo)) {
            Some(Ok(Some(picture))) => self.flow_widget().set_picture(cx, picture),
            Some(Err(said)) => self.say_on_status(cx, said),
            _ => {}
        }
        self.paint_form_check(cx);
    }

    pub(super) fn flow_tool(&mut self, cx: &mut Cx, name: &str, args: &Json) -> Option<Answer> {
        let answer = crawrad_host::flow_tool::run(self.flow_doc.as_mut(), name, args)?;
        if let (Ok(_), Some(doc)) = (&answer, &self.flow_doc) {
            self.flow_widget().set_picture(cx, doc.picture());
            self.paint_form_check(cx);
        }
        Some(answer)
    }
}
