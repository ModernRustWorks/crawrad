//! The completion list's state: open or not, what it shows, what it waits
//! for. Pure — no window — so it lives here; the Makepad shell draws it.

use crate::item::ItemSugestao;
use crawrad_note::note;

impl EditorComplete {
    #[note("list-editorcomplete-to-json")]
    pub fn to_json(&self) -> serde_json::Value {
        let items: Vec<serde_json::Value> = self
            .sugestoes
            .iter()
            .map(|i| {
                serde_json::json!({
                    "label": i.rotulo,
                    "kind": format!("{:?}", i.kind),
                    "detail": i.detalhe,
                    "origin": i.origin,
                    "colour": i.kind.hex_colour(),
                })
            })
            .collect();
        serde_json::json!({
            "open": self.aberto,
            "waiting_for_rust_analyzer": self.esperando_lsp,
            "selected": self.selecionado,
            "top": self.top,
            "at": self.area,
            "word_at": self.word_at,
            "items": items,
            "doc": self.doc.text,
        })
    }
}

#[note("list-editorcomplete")]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EditorComplete {
    pub aberto: bool,
    pub prefixo: String,
    pub start_byte: usize,
    pub sugestoes: Vec<ItemSugestao>,
    pub selecionado: usize,
    pub ignorar_proximo_text_input: bool,
    pub pos_x: f64,
    pub pos_y: f64,
    pub linha_abertura: usize,
    /// The request this list waits on; an answer for another is dropped.
    pub ticket: u64,
    /// rust-analyzer was asked and has not answered yet.
    pub esperando_lsp: bool,
    /// When the pending request went out, to enforce a deadline.
    pub requested_at: Option<std::time::Instant>,
    /// The component's own fields, kept to head the list when the server's
    /// items arrive.
    pub rad: Vec<ItemSugestao>,
    /// Everything the list can show; `sugestoes` is this, filtered by what
    /// is typed (`crate::typing`).
    pub todos: Vec<ItemSugestao>,
    /// rust-analyzer said its list was partial: ask again as the user types.
    pub incompleto: bool,
    /// Why the next request is made (LSP `CompletionContext`), and whether
    /// the box waits for the server's items before it shows.
    pub trigger: crawrad_lsp::complete::Trigger,
    pub quiet: bool,
    /// A quiet request is out and the list may still open when it answers.
    pub quiet_pending: bool,
    /// The first row shown, and the selection it was last drawn for.
    pub top: usize,
    pub top_sel: usize,
    /// Where the box was last drawn, in window coordinates.
    pub area: [f64; 4],
    /// The start of the word the list completes, in window coordinates —
    /// what its left edge is aligned to.
    pub word_at: [f64; 2],
    /// The selected item's documentation beside the list.
    pub doc: crate::item::DocPanel,
}

impl EditorComplete {
    #[note("list-editorcomplete-coletar-itens")]
    pub fn coletar_itens(prefixo: &str, texto: &str, base: Option<&str>) -> Vec<ItemSugestao> {
        crate::item::local_items(prefixo, texto, base)
    }

    #[note("list-editorcomplete-coletar-sugestoes")]
    pub fn coletar_sugestoes(prefixo: &str, texto_documento: &str) -> Vec<String> {
        Self::coletar_itens(prefixo, texto_documento, None)
            .into_iter()
            .map(|it| it.rotulo)
            .collect()
    }

    /// Prepares the completion list state when opening with given items.
    pub fn open_for(
        &mut self,
        items: Vec<ItemSugestao>,
        line: usize,
        start_byte: usize,
        typed: String,
    ) {
        self.linha_abertura = line;
        self.aberto = !items.is_empty();
        self.prefixo = typed;
        self.start_byte = start_byte;
        (self.top, self.top_sel) = (0, 0);
        self.sugestoes = crate::item::filtered(&items, &self.prefixo);
        self.todos = items;
        self.selecionado = 0;
    }

    /// Resets LSP request state when templates or other non-LSP completions take over.
    pub fn cancel_lsp(&mut self) {
        self.ticket += 1;
        self.esperando_lsp = false;
        self.incompleto = false;
        self.requested_at = None;
        self.quiet_pending = false;
    }

    /// Records that an LSP request was dispatched at the current time.
    pub fn mark_asked(&mut self) {
        self.esperando_lsp = true;
        self.requested_at = Some(std::time::Instant::now());
    }

    /// Records that an LSP answer arrived, clearing the waiting state.
    pub fn received_answer(&mut self, incomplete: bool) {
        self.incompleto = incomplete;
        self.esperando_lsp = false;
        self.requested_at = None;
    }

    /// Combines the kept RAD items with incoming LSP items, preserving order and avoiding duplicates.
    pub fn merge_lsp_items(
        &mut self,
        items: Vec<crawrad_lsp::CompletionItem>,
    ) -> Vec<ItemSugestao> {
        let mut list = std::mem::take(&mut self.rad);
        for it in crate::item::from_lsp(items) {
            if !list.iter().any(|i| i.rotulo == it.rotulo) {
                list.push(it);
            }
        }
        list
    }

    /// Checks whether the outstanding request exceeded its deadline at `now`.
    ///
    /// When `now` is past `requested_at + LSP_COMPLETION_DEADLINE`:
    /// - `esperando_lsp` is cleared and `requested_at` is reset;
    /// - `ticket` is incremented so any late answer is dropped;
    /// - `quiet_pending` is reset;
    /// - if the list contains only pending placeholder rows, it is closed.
    ///
    /// Returns `true` if the deadline expired and state was updated.
    pub fn expire_deadline(&mut self, now: std::time::Instant) -> bool {
        if !self.esperando_lsp {
            return false;
        }
        let Some(asked_at) = self.requested_at else {
            return false;
        };
        if now.saturating_duration_since(asked_at) >= LSP_COMPLETION_DEADLINE {
            self.esperando_lsp = false;
            self.requested_at = None;
            self.ticket += 1;
            self.quiet_pending = false;
            if self
                .sugestoes
                .iter()
                .all(|i| i.kind == crate::item::ItemKind::Pending)
            {
                self.aberto = false;
            }
            true
        } else {
            false
        }
    }
}

/// How long the editor waits for rust-analyzer before giving up on the placeholder.
/// Three seconds is long enough for a busy server to complete warm type checking,
/// but short enough that a developer is not left staring at an unresponsive popup.
pub const LSP_COMPLETION_DEADLINE: std::time::Duration = std::time::Duration::from_secs(3);

#[cfg(test)]
#[path = "test/list/test.rs"]
mod tests;
