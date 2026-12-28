//! The component suite in the shell: the folder picker, and what is installed.
//!
//! Verification and copying are in `crate::instalacao`, tested without a window, so an agent
//! installs without a picker (ADR 0033). A refused manifest appears, with its reason.

use super::*;
use crawrad_note::note;

impl IdeApp {
    #[note("ide-app-components-ideapp-instalar-componente")]
    pub(super) fn instalar_componente(&mut self, cx: &mut Cx, folder: Option<PathBuf>) {
        let Some(origem) = folder.or_else(|| ask_path::folder(ESCOLHER_PACOTE)) else {
            return;
        };
        let veredito = crawrad_project::installation::install_now(&origem);
        self.status = Some(veredito.phrase());
        self.reload_registry(cx);
    }

    #[note("ide-app-components-ideapp-show-installed")]
    pub(super) fn show_installed(&mut self, cx: &mut Cx) {
        self.status = Some(crawrad_project::installed::summary());
        self.refresh(cx);
    }

    #[note("ide-app-components-ideapp-reload-registry")]
    pub(super) fn reload_registry(&mut self, cx: &mut Cx) {
        self.designer.registry = Some(crawrad_project::installed::ide_registry());
        self.refresh(cx);
    }
}

#[note("ide-app-components-escolher-pacote")]
pub(super) const ESCOLHER_PACOTE: &str = "Pick the component package folder";

#[cfg(test)]
#[path = "../test/shell_components/test.rs"]
mod test;
