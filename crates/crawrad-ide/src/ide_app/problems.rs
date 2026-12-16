//! The Problems panel glue: draws the rows, the chips and the stop reason.

use crawrad_actions::Panel;
use crawrad_host::problems::{Filter, Row};
use makepad_code_editor::CodeDocument;
use makepad_code_editor::code_view::CodeView;
use makepad_code_editor::decoration::{Decoration, DecorationType::Error};
use makepad_code_editor::text::Position;
use makepad_widgets::*;
use std::time::Duration;

use super::{IdeApp, icon};
use crawrad_note::note;

const CHIPS: [(&[LiveId], Filter); 3] = [
    (id!(problems_header.chip_errors), Filter::Errors),
    (id!(problems_header.chip_panics), Filter::Panics),
    (id!(problems_header.chip_warnings), Filter::Warnings),
];

impl IdeApp {
    #[note("ide-app-problems-ideapp-refresh-problems")]
    pub(super) fn refresh_problems(&mut self, cx: &mut Cx, failed: Option<(bool, Duration)>) {
        let root = self.alvo_do_cargo().map(|(root, _)| root);
        let diagnostics = self.diagnosticos.as_deref().unwrap_or_default();
        self.problems.populate(diagnostics, root.as_deref());
        self.problems.reason = failed
            .map(|(run, elapsed)| self.problems.stop_text(run, elapsed))
            .unwrap_or_default();
        if self.painel_a_vista(&self.arranjo(), Panel::Problems) {
            self.write_problems(cx);
        }
    }

    /// The Output tab: the last build's whole output.
    pub(super) fn write_output(&mut self, cx: &mut Cx) {
        let view = self.painel(Panel::Output).widget(id!(out_view));
        makepad_code_editor::output_view::OutputViewWidgetRefExt::as_output_view(&view)
            .set_lines(cx, &self.problems.log);
    }

    /// The Device log tab: live `adb logcat` lines and `<app id> · <device>` header.
    pub(super) fn write_device_log(&mut self, cx: &mut Cx) {
        let panel = self.painel(Panel::DeviceLog);
        let header = self.android_run.running_header().unwrap_or_default();
        panel.label(id!(dl_header.title)).set_text(cx, &header);
        let view = panel.widget(id!(dl_view));
        let lines = self.android_run.log_tail(2000);
        makepad_code_editor::output_view::OutputViewWidgetRefExt::as_output_view(&view)
            .set_lines(cx, &lines);
        self.android_log_version = self.android_run.log_version();
    }

    pub(super) fn write_problems(&mut self, cx: &mut Cx) {
        let panel = self.painel(Panel::Problems);
        let reason = panel.label(id!(problems_header.reason));
        reason.set_text(cx, &self.problems.reason);
        for (chip, filter) in CHIPS {
            let (text, active) = self.problems.chip(filter);
            let on = f64::from(u8::from(active));
            panel.button(chip).set_text(cx, &text);
            let shown = filter != Filter::Panics || !self.problems.panics.is_empty();
            panel.button(chip).set_visible(cx, shown);
            panel
                .button(chip)
                .apply_over(cx, live! { draw_bg: { active: (on) } });
        }
        let list = id!(problems_body.problems_list);
        self.redraw_panel_list(cx, Panel::Problems, list);
    }

    pub(super) fn write_problem_row(
        cx: &mut Cx,
        item: &WidgetRef,
        row: &Row,
        brush: &(Texture, f64),
    ) {
        if let Some(error) = row.error_icon() {
            let papel = [icon::Chrome::Warning, icon::Chrome::Error][usize::from(error)];
            let face = item.view(id!(face.icon));
            crate::ide_app::class_icon_strip::chrome_into(cx, &face, papel, brush);
        }
        for (path, text) in row.labels() {
            let path: Vec<LiveId> = path.split('.').map(LiveId::from_str).collect();
            item.label(&path).set_text(cx, &text);
        }
    }

    pub(super) fn problems_list_clicks(&mut self, cx: &mut Cx, actions: &Actions) {
        let panel = self.painel(Panel::Problems);
        if let Some((_, filter)) = CHIPS.iter().find(|(c, _)| panel.button(c).clicked(actions)) {
            self.problems.set_filter(*filter);
            return self.write_problems(cx);
        }
        let list = panel.portal_list(id!(problems_body.problems_list));
        if !list.any_items_with_actions(actions) {
            return;
        }
        let rows = self.problems.rows();
        let fixing = |item: &WidgetRef| item.view(id!(face.fix)).finger_up(actions).is_some();
        let picked = list
            .items_with_actions(actions)
            .into_iter()
            .find(|(_, item)| fixing(item) || item.button(id!(target)).clicked(actions))
            .and_then(|(i, item)| Some((rows.get(i).cloned()?, fixing(&item))));
        if let Some((Row::Problem { index, .. }, true)) = picked {
            return self.fix_problem(cx, index);
        }
        let place = picked.and_then(|(row, _)| self.problems.row_place(&row));
        if let Some(place) = place {
            self.go_to_place(cx, place);
        }
    }

    /// A problem's Fix (#167): in the editor when its file is in front.
    fn fix_problem(&mut self, cx: &mut Cx, index: usize) {
        let view = self.editavel.as_deref();
        let unsaved = |f: &_| self.host.buffer(f).is_some();
        let (text, said) = self.problems.fix(index, |f| self.text_of(f), view, unsaved);
        if let (Some(text), Some(mut cv)) = (text, self.code_view().borrow_mut::<CodeView>()) {
            cv.replace_all(cx, &text);
        }
        self.status = Some(said);
    }

    /// The app ended in a panic: the panel leads with it, the editor
    /// opens at its line and marks it.
    pub(super) fn report_panics(&mut self, cx: &mut Cx, end: crawrad_project::app_run::AppEnd) {
        let Some(first) = end.panics.first() else {
            return;
        };
        self.status = Some(first.headline(&end.package));
        self.problems
            .show_panics(end.panics, &end.stderr, &end.root);
        self.show_panel(cx, Panel::Problems);
        self.write_problems(cx);
        if let Some(place) = self.problems.panic_place(0, None) {
            self.go_to_place(cx, place);
        }
        self.apply_diagnostics_decorations(cx);
        self.refresh(cx);
    }

    /// Underlines each panic in the open file and returns its line messages.
    pub(super) fn mark_panics(&self, doc: &mut CodeDocument) -> Vec<(usize, String, u8)> {
        let file = self.abas.active_file();
        let marks = file.map(|f| [self.problems.panic_marks(f), self.tests.tree.marks(f)].concat());
        let mut messages = Vec::new();
        for (i, (line, byte, text)) in marks.unwrap_or_default().into_iter().enumerate() {
            let at = |byte_index| Position {
                line_index: line,
                byte_index,
            };
            doc.add_decoration(Decoration::new(9000 + i, at(byte), at(byte + 8), Error));
            messages.push((line, text, 0));
        }
        messages
    }
}
