//! About dialog wiring. It holds no facts: `crawrad_project::about` has them.
use super::super::*;
use crawrad_note::note;
use makepad_code_editor::about_view::{AboutViewAction, AboutViewWidgetRefExt};

impl IdeApp {
    #[note("ide-app-dialogs-about-ideapp-open-about")]
    pub(in super::super) fn open_about(&mut self, cx: &mut Cx) {
        self.about_open = true;
        self.draw_about(cx);
        self.refresh(cx);
    }

    #[note("ide-app-dialogs-about-ideapp-draw-about")]
    pub(in super::super) fn draw_about(&mut self, cx: &mut Cx) {
        self.ui
            .widget(id!(about_dialog))
            .set_visible(cx, self.about_open);
        if self.about_open {
            let about = crate::ABOUT;
            let view = self.ui.about_view(id!(about_dialog.view));
            let crab = crawrad_runtime_makepad::welcome::WELCOME_CRAB_PNG;
            view.set_view(cx, &about.heading(), &about.rows(), crab);
        }
    }

    #[note("ide-app-dialogs-about-ideapp-atender-about")]
    pub(in super::super) fn atender_about(&mut self, cx: &mut Cx, actions: &Actions) {
        if !self.about_open {
            return;
        }
        match self.ui.about_view(id!(about_dialog.view)).action(actions) {
            AboutViewAction::None => return,
            AboutViewAction::OpenHome => {
                crawrad_runtime::shell::open_url(crate::ABOUT.home);
            }
            AboutViewAction::Close => self.about_open = false,
        }
        self.draw_about(cx);
        self.refresh(cx);
    }
}
