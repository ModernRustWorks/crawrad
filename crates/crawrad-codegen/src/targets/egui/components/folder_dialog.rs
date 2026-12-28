use super::codegen::{EguiComponentCodegen, StateText};
use super::{Compartilhado, ContextoEmissao, ResultadoComponente};
use crate::Erro;

pub struct FolderDialogCodegen;

impl EguiComponentCodegen for FolderDialogCodegen {
    fn class(&self) -> &'static str {
        "FolderDialog"
    }

    fn state_text(&self) -> Option<StateText> {
        Some(ESTADO_FOLDERDIALOG)
    }

    fn emit(&self, ctx: &ContextoEmissao) -> Result<ResultadoComponente, Erro> {
        let field = ctx.nome;
        let n = ctx.node;
        let desc = ctx
            .reg
            .get("FolderDialog")
            .expect("FolderDialog descriptor");

        Ok(ResultadoComponente {
            campo: format!("    pub {field}: FolderDialog,\n"),
            padrao: format!(
                "            {field}: {},\n",
                crate::targets::egui::state::init_of(n, desc, ctx.doc)
            ),
            constante: String::new(),
            corpo: String::new(),
            tipo_usado: "FolderDialog",
            precisa_timer: false,
            precisa_item: false,
            compartilhado: Compartilhado::default(),
        })
    }
}

const ESTADO_FOLDERDIALOG: StateText = StateText {
    head: r#"
/// An `FolderDialog` on the form.
#[derive(Clone, Debug, Default)]
"#,
    tail: r#"
impl FolderDialog {
    /// Opens the system folder dialog; `true` when a folder was chosen
    /// (`folder`).
    pub fn execute(&mut self) -> bool {
        let start = if self.folder.is_empty() { &self.initial_dir } else { &self.folder };
        let req = crawrad_runtime::file_dialog::FileDialogRequest {
            title: self.title.clone(),
            initial_dir: start.clone(),
            ..Default::default()
        };
        let Some(path) = crawrad_runtime::file_dialog::pick_folder(&req) else {
            return false;
        };
        self.folder = path.to_string_lossy().into_owned();
        true
    }
}
"#,
};
