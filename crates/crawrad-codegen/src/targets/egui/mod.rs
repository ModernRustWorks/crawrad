//! Code generator for the **EGUI / EFRAME** target (formerly RXP).
//!
//! Organized into single-responsibility modules:
//! - `declarado`: A third party's declared drawing turned into egui painting.
//! - `desenho`: Shared code snippets (`desenho_comum.rs`).
//! - `layout`: Geometry, anchors, and visibility.
//! - `main_app`: Executable entry point (`src/main.rs`).
//! - `form`: Form designer (`<form>.designer.rs`).
//! - `stubs`: User file (`<form>.rs`), stubs, and pruning routines.
//! - `componentes`: Emitting each component class in a dedicated file.

pub mod actions;
pub mod components;
pub mod control_events;
pub mod control_keys;
pub use components as componentes;
pub mod declarado;
pub mod desenho;
pub mod form;
pub mod form_events;
pub mod glyph;
pub mod layout;
pub mod main_app;
pub mod state;
pub mod stubs;
pub mod tab_order;

#[cfg(test)]
#[path = "../../test/targets/egui/test.rs"]
mod tests;

use std::path::PathBuf;

pub use desenho::{DESENHO_COMUM, recorte, trecho};
pub use form::ui_rs;
pub use layout::{desenha_por_si, e_visual, emitido, emitido_no};
pub use main_app::{main_rs, main_rs_for_forms, with_window_icon};
pub use stubs::{
    MARCAS_ACEITAS, eh_evento_conhecido, marca_em, podar, podaveis, todos_os_eventos,
    unidade_do_usuario, vinculos,
};

std::thread_local! {
    static LOCALES_ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Sets whether the generated form should emit translation support.
pub fn set_has_locales(active: bool) {
    LOCALES_ACTIVE.with(|c| c.set(active));
}

/// Returns whether translation support is active for this generation thread.
pub fn has_locales() -> bool {
    LOCALES_ACTIVE.with(|c| c.get())
}

/// RAII scope for temporarily enabling or disabling translation support.
pub struct LocalesScope(bool);

impl LocalesScope {
    pub fn new(active: bool) -> Self {
        let prev = has_locales();
        set_has_locales(active);
        Self(prev)
    }
}

impl Drop for LocalesScope {
    fn drop(&mut self) {
        set_has_locales(self.0);
    }
}

use crate::{Arquivo, Dono, Erro, Gerador, SUFIXO_GERADO, identificador};
use crawrad_ir::{Document, Node};
use crawrad_note::note;

#[note("targets-egui-classes")]
pub static CLASSES: std::sync::LazyLock<Vec<&'static str>> =
    std::sync::LazyLock::new(components::classes);

pub struct GeradorRxp;

impl Gerador for GeradorRxp {
    fn alvo(&self) -> &'static str {
        "egui"
    }

    fn classes(&self) -> &'static [&'static str] {
        CLASSES.as_slice()
    }

    fn generate_for_project(
        &self,
        doc: &Document,
        ctx: &crate::ProjectGeneration<'_>,
    ) -> Result<Vec<Arquivo>, Erro> {
        // Every property and event against its class's catalog entry,
        // before planning — whatever path the document came by.
        crawrad_registry::class_property::check(doc, ctx.registry)?;
        let written = doc;
        let heirs = crate::heirs::Translated::new(doc, ctx.bases, ctx.registry);
        let doc = heirs.doc.as_ref();
        let base = crate::resolve_bases(&heirs.bases);
        let base = base.as_ref();
        let raiz = doc.node(&doc.root).ok_or(Erro::SemRaiz)?;
        let form_nome = identificador(raiz.name())?;
        let tipo = crate::tipo_do_form(&form_nome);
        let (main_type, main_root) = if form_nome == ctx.project_forms.main {
            (tipo.clone(), raiz)
        } else if let Some(m_doc) = ctx.main_doc {
            let found = m_doc.node(&m_doc.root).ok_or(Erro::SemRaiz)?;
            (crate::tipo_do_form(&ctx.project_forms.main), found)
        } else {
            return Err(Erro::Message(format!(
                "the project opens on '{0}', and src/{0}.crawform could not be read",
                ctx.project_forms.main
            )));
        };

        let emitidos: Vec<&Node> = doc
            .in_paint_order()
            .iter()
            .filter_map(|id| doc.node(id))
            .filter(|n| emitido_no(doc, n))
            .filter(|n| {
                if let Some(base_doc) = base {
                    !doc.is_inherited(&n.id, base_doc)
                } else {
                    true
                }
            })
            .collect();

        let mut files = vec![
            Arquivo {
                caminho: PathBuf::from("src/main.rs"),
                conteudo: main_rs_for_forms(ctx.project_forms, &main_type, main_root),
                dono: Dono::Gerador,
                adicoes: Vec::new(),
            },
            Arquivo {
                caminho: PathBuf::from(format!("src/{form_nome}{SUFIXO_GERADO}")),
                conteudo: form::ui_rs_with_base(
                    doc,
                    ctx.registry,
                    raiz,
                    &tipo,
                    &emitidos,
                    &heirs.bases,
                    ctx.is_base,
                )?,
                dono: Dono::Gerador,
                adicoes: Vec::new(),
            },
            stubs::stubs_with_base(
                ctx.registry,
                &form_nome,
                &tipo,
                raiz,
                &crate::events::handler_nodes(doc, &emitidos, base),
                base.map(|b| (b, doc)),
            )?,
        ];
        crate::stamp::stamp_project(&mut files, self.alvo(), written, ctx.project_forms)?;
        Ok(files)
    }
}
