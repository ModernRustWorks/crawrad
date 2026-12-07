//! **Run on which platform?** -- the question a multi-platform project asks
//! once (#182).
//!
//! The owner described it in his own words: *"a IDE vai ter que perguntar:
//! você criou um tipo que é misto, você quer compilar em quê?"*. So it is
//! asked, and then it is not asked again: the answer is written inside the
//! project and the next Run uses it. A project of one platform never sees
//! this dialog, and nothing about it changes.

use super::super::*;
use crawrad_note::note;
use crawrad_project::platforms::{PlatformFamily, families_of_member};

/// What the dialog is asking about: the project, and what it declares.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AskingPlatform {
    /// The project folder the answer belongs to.
    pub(crate) member: PathBuf,
    /// The families it declares, in the order it declares them.
    pub(crate) families: Vec<PlatformFamily>,
}

impl IdeApp {
    /// **Does this Run have to ask first?**
    ///
    /// The decision is `platforms::must_ask`, which is where it can be
    /// tested; here is only the open project and what it declares.
    #[note("ide-app-dialogs-platform-ideapp-must-ask-the-platform")]
    pub(in super::super) fn must_ask_the_platform(&self) -> Option<AskingPlatform> {
        let member = self.active_member_folder()?;
        if !crawrad_project::platforms::must_ask(&member) {
            return None;
        }
        let families = families_of_member(&member);
        Some(AskingPlatform { member, families })
    }

    #[note("ide-app-dialogs-platform-ideapp-draw-platform")]
    pub(in super::super) fn draw_platform(&mut self, cx: &mut Cx) {
        let aberto = self.asking_platform.is_some();
        self.show_veil(cx, id!(platform_dialog), aberto);
        let Some(asking) = self.asking_platform.clone() else {
            return;
        };
        let nome = asking
            .member
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let dlg = self.ui.view(id!(platform_dialog.dlg));
        dlg.label(id!(platform_question))
            .set_text(cx, &format!("{nome} builds for more than one platform."));
        // A button per family the project DECLARES: offering a platform this
        // project cannot build for would be a button that only says no.
        for (family, button) in [
            (PlatformFamily::Desktop, id!(platform_desktop)),
            (PlatformFamily::Web, id!(platform_web)),
            (PlatformFamily::Mobile, id!(platform_mobile)),
        ] {
            dlg.button(button)
                .set_visible(cx, asking.families.contains(&family));
        }
    }

    #[note("ide-app-dialogs-platform-ideapp-answer-platform")]
    pub(in super::super) fn answer_platform(&mut self, cx: &mut Cx, actions: &Actions) {
        let Some(asking) = self.asking_platform.clone() else {
            return;
        };
        let dlg = self.ui.view(id!(platform_dialog.dlg));
        if dlg.button(id!(platform_cancel)).clicked(actions) {
            // Cancel answers nothing and runs nothing: the question comes
            // back at the next Run, which is what cancelling means.
            self.asking_platform = None;
            self.refresh(cx);
            return;
        }
        for (family, button) in [
            (PlatformFamily::Desktop, id!(platform_desktop)),
            (PlatformFamily::Web, id!(platform_web)),
            (PlatformFamily::Mobile, id!(platform_mobile)),
        ] {
            if !dlg.button(button).clicked(actions) {
                continue;
            }
            self.asking_platform = None;
            if let Err(erro) = crawrad_project::platforms::remember_family(&asking.member, family) {
                self.status = Some(erro);
                self.refresh(cx);
                return;
            }
            self.status = Some(format!("running for {}", family.label()));
            self.run_or_continue(cx);
            return;
        }
    }
}
