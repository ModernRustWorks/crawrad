//! Thin IDE glue for the `.crawflow` flow canvas.

use crawrad_runtime_makepad::flow_view::FlowViewAction;
use crawrad_runtime_makepad::{
    CrawradFlowInspectorRef, CrawradFlowInspectorWidgetRefExt, CrawradFlowViewRef,
    CrawradFlowViewWidgetRefExt,
};

use super::*;
use crawrad_host::flow_tool::Answer;
use serde_json::Value as Json;

impl IdeApp {
    fn flow_widget(&self) -> CrawradFlowViewRef {
        let design = self.painel(Panel::Design);
        design.crawrad_flow_view(id!(designer_row.flow_container.flow_view))
    }

    fn flow_inspector(&self) -> CrawradFlowInspectorRef {
        let side = self.painel(Panel::Inspector);
        side.crawrad_flow_inspector(id!(flow_inspector))
    }

    /// Writes the flow on the canvas and in the Inspector.
    fn show_flow(&self, cx: &mut Cx) {
        if let Some(doc) = &self.flow_doc {
            self.flow_widget().set_picture(cx, doc.picture());
            self.flow_inspector().set_picture(cx, doc.picture());
        }
    }

    /// A scene is open, in front or behind its code: the Toolbox has its pieces.
    pub(crate) fn scene_is_open(&self) -> bool {
        self.flow_at_hand().is_some_and(|doc| doc.field_is_open())
    }

    /// Opening a scene brings the Toolbox, with its pieces, and closing it the Explorer.
    fn follow_scene(&mut self, cx: &mut Cx, was_open: bool) {
        let panel = match self.scene_is_open() {
            true => Panel::Components,
            false => Panel::Explorer,
        };
        if self.scene_is_open() != was_open {
            self.show_panel(cx, panel);
        }
        self.sincronizar(cx);
    }

    /// Takes a piece of the Toolbox in hand for the open scene; `false` when none is.
    pub(super) fn take_piece(&mut self, cx: &mut Cx, class: &str) -> bool {
        let open = self.scene_is_open();
        if open && let Some(doc) = self.flow_doc.as_mut() {
            doc.take(class);
            self.show_flow(cx);
            self.say_on_status(cx, "Click the scene to place it".to_string());
        }
        open
    }

    /// In a game the Inspector is about the flow; with a form in front, about it.
    pub(super) fn sync_flow_inspector(&mut self, cx: &mut Cx) {
        let on = self.flow_at_hand().is_some();
        let (side, flow) = (self.painel(Panel::Inspector), self.flow_inspector());
        if flow.is_visible() == on {
            return;
        }
        flow.set_visible(cx, on);
        for part in [
            id!(inspector_picker),
            id!(inspector_tabs),
            id!(inspector_panel),
        ] {
            side.view(part).set_visible(cx, !on);
        }
        side.redraw(cx);
    }

    /// The zoom of the View menu, over the flow.
    pub(super) fn zoom_flow(&mut self, cx: &mut Cx, asked: crawrad_actions::Zoom) {
        use crawrad_actions::Zoom;
        let view = self.flow_widget();
        let next = |up| f64::from(crawrad_runtime::adjacent_zoom(view.zoom() as f32, up));
        let scale = match asked {
            Zoom::In => Some(next(true)),
            Zoom::Out => Some(next(false)),
            Zoom::Reset => Some(1.0),
            Zoom::Fit => None,
        };
        view.set_zoom(cx, scale);
        self.status = Some(format!("zoom {}%", (view.zoom() * 100.0).round()));
    }

    /// What is on the canvas in front, and how large it is drawn.
    pub(super) fn canvas_zoom(&self) -> (&'static str, f64) {
        match self.flow_in_front() {
            Some(_) => ("Flow", self.flow_widget().zoom()),
            None => ("Form", f64::from(self.zoom)),
        }
    }

    /// NOT the active file: that one is the form's, and saving writes the form there.
    pub(crate) fn open_flow(&mut self, cx: &mut Cx, path: &std::path::Path) {
        match crawrad_host::flow_doc::FlowDoc::open(path) {
            Ok(doc) => {
                self.flow_doc = Some(doc);
                self.show_flow(cx);
                self.show_center(cx, Center::Flow);
                self.sync_flow_inspector(cx);
            }
            Err(said) => self.status = Some(said),
        }
    }

    pub(crate) fn flow_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let (view, side) = (self.flow_widget(), self.flow_inspector().action(actions));
        let was_open = self.scene_is_open();
        let Some(doc) = self.flow_doc.as_mut() else {
            return;
        };
        let picked = view.selected(actions).inspect(|i| doc.select(*i));
        let (edit, open) = match side {
            FlowViewAction::Edit(e) => (Some(e), None),
            FlowViewAction::Open(s, h) => (None, Some((s, h))),
            _ => (view.edit(actions), view.open(actions)),
        };
        let edited = edit.is_some();
        let opened = match edit.map(|e| doc.edit(e)) {
            Some(done) => done.transpose(),
            None => open.map(|(s, h)| doc.target(s, h)),
        };
        if edited || picked.is_some() {
            self.show_flow(cx);
        }
        if edited {
            self.status = None;
            self.follow_scene(cx, was_open);
            self.paint_form_check(cx);
        }
        match opened {
            Some(Ok((file, Some(handler)))) => _ = self.open_unit_at_handler(cx, file, &handler),
            Some(Ok((file, None))) => self.abrir_no_editor(cx, file),
            Some(Err(said)) => self.say_on_status(cx, said),
            None => {}
        }
        self.refresh_footer(cx);
    }

    /// The flow the panels are about: with a form open too, only while it is in front.
    pub(super) fn flow_at_hand(&self) -> Option<&crawrad_host::flow_doc::FlowDoc> {
        let alone = self.host.doc().is_none() || self.center() == Center::Flow;
        self.flow_doc.as_ref().filter(|_| alone)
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
            Some(Ok(Some(_))) => self.show_flow(cx),
            Some(Err(said)) => self.say_on_status(cx, said),
            _ => {}
        }
        self.paint_form_check(cx);
    }

    pub(super) fn flow_tool(&mut self, cx: &mut Cx, name: &str, args: &Json) -> Option<Answer> {
        let was_open = self.scene_is_open();
        let answer = crawrad_host::flow_tool::run(self.flow_doc.as_mut(), name, args)?;
        if answer.is_ok() && self.flow_doc.is_some() {
            self.show_flow(cx);
            self.follow_scene(cx, was_open);
            self.paint_form_check(cx);
        }
        Some(answer)
    }
}
