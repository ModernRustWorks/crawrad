//! Autorecover: every few minutes the unsaved files and forms are copied
//! to the project's `.crawrad/recover`; the rules are [`crawrad_project::recover`].

use crawrad_host::recovery::copies_were;
use crawrad_project::workspace::read_preferences;

use super::*;
use crawrad_note::note;

impl IdeApp {
    #[note("ide-app-recover-ideapp-follow-recovery")]
    pub(super) fn follow_recovery(&mut self, cx: &mut Cx) {
        let Some(found) = self.recover.follow(self.raiz().as_deref()) else {
            return;
        };
        self.recover_clock = cx.start_timeout(f64::from(read_preferences().recover_minutes) * 60.0);
        let offset = crawrad_os::clock::local_offset_seconds();
        self.recover_offer = RecoveryOffer::new(&found, std::time::SystemTime::now(), offset);
        self.draw_recover(cx);
    }

    #[note("ide-app-recover-ideapp-recovery-tick")]
    pub(super) fn recovery_tick(&mut self, cx: &mut Cx, event: &Event) {
        if self.recover_clock.is_event(event).is_none() {
            return;
        }
        let p = read_preferences();
        self.recover_clock = cx.start_timeout(f64::from(p.recover_minutes) * 60.0);
        let mut edits = self.host.unsaved_texts();
        edits.retain(|_| p.recover_copies);
        if let Err(e) = self.recover.copy(&edits) {
            self.status = Some(format!("Recovery copy failed: {e}"));
        }
    }

    #[note("ide-app-recover-ideapp-answer-recovery")]
    pub(super) fn answer_recovery(&mut self, cx: &mut Cx, files: Vec<PathBuf>, discard: bool) {
        let answered = self.recover.answer(files, discard);
        let mut said = copies_were(answered.len(), "discarded");
        if !discard {
            let back = self.host.recover(answered);
            said = back.said();
            self.recover.keep(back.left());
            for file in back.files {
                self.abrir_no_editor(cx, file);
            }
            if back.forms > 0 {
                self.reacomodar(cx);
                self.reabrir_no_canvas(cx);
                self.show_center(cx, Center::Design);
            }
        }
        self.recover_offer.retain(self.recover.kept());
        self.status = Some(said);
        self.redraw_editor_tabs(cx);
        self.draw_recover(cx);
    }

    #[note("ide-app-recover-ideapp-draw-recover")]
    pub(super) fn draw_recover(&mut self, cx: &mut Cx) {
        let open = !self.recover_offer.rows.is_empty();
        self.show_veil(cx, id!(recover_dialog), open);
        cx.redraw_all();
    }

    #[note("ide-app-recover-ideapp-handle-recover-dialog")]
    pub(super) fn handle_recover_dialog(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.recover_offer.rows.is_empty() {
            return;
        }
        let dlg = self.ui.view(id!(recover_dialog.dlg));
        for (i, item) in dlg.portal_list(id!(rec_list)).items_with_actions(actions) {
            if let Some(on) = item.check_box(id!(marca)).changed(actions) {
                self.recover_offer.check(i, on);
            }
        }
        let checked = self.recover_offer.checked();
        if dlg.button(id!(rec_recover)).clicked(actions) && !checked.is_empty() {
            self.answer_recovery(cx, checked, false);
        } else if dlg.button(id!(rec_discard)).clicked(actions) {
            self.answer_recovery(cx, self.recover_offer.files(), true);
        }
        if dlg.button(id!(rec_later)).clicked(actions)
            || dlg.button(id!(rec_recover)).clicked(actions)
        {
            self.recover_offer = RecoveryOffer::default();
            self.draw_recover(cx);
        }
    }
}
