use crate::item::{ItemKind, ItemSugestao};
use crate::list::{EditorComplete, LSP_COMPLETION_DEADLINE};
use std::time::{Duration, Instant};

#[test]
fn pending_placeholder_closes_after_deadline_when_no_answer_arrives() {
    let mut complete = EditorComplete {
        aberto: true,
        esperando_lsp: true,
        sugestoes: vec![ItemSugestao::novo("rust-analyzer…", ItemKind::Pending)],
        todos: vec![ItemSugestao::novo("rust-analyzer…", ItemKind::Pending)],
        ticket: 42,
        ..Default::default()
    };
    let t0 = Instant::now();
    complete.requested_at = Some(t0);

    // Before deadline: request is still waiting and the list is still open.
    let before_deadline = t0 + Duration::from_millis(500);
    assert!(!complete.expire_deadline(before_deadline));
    assert!(
        complete.esperando_lsp,
        "should still be waiting before deadline"
    );
    assert!(complete.aberto, "list should still be open before deadline");
    assert_eq!(complete.ticket, 42);

    // At/after deadline: request stops waiting, ticket moves on, and list closes.
    let at_deadline = t0 + LSP_COMPLETION_DEADLINE;
    let expired = complete.expire_deadline(at_deadline);
    assert!(expired, "expire_deadline should return true at deadline");
    assert!(
        !complete.esperando_lsp,
        "should not be waiting after deadline"
    );
    assert!(
        !complete.aberto,
        "pending placeholder list should be closed after deadline"
    );
    assert_eq!(complete.requested_at, None);
    assert_eq!(complete.ticket, 43, "stale ticket must be ignored");
}

#[test]
fn list_with_non_pending_items_stays_open_when_lsp_times_out() {
    let mut complete = EditorComplete {
        aberto: true,
        esperando_lsp: true,
        sugestoes: vec![ItemSugestao::novo("btn_ok", ItemKind::Field)],
        todos: vec![ItemSugestao::novo("btn_ok", ItemKind::Field)],
        ticket: 10,
        ..Default::default()
    };
    let t0 = Instant::now();
    complete.requested_at = Some(t0);

    let at_deadline = t0 + LSP_COMPLETION_DEADLINE;
    let expired = complete.expire_deadline(at_deadline);
    assert!(expired);
    assert!(!complete.esperando_lsp, "stops waiting for lsp");
    assert!(complete.aberto, "list with real items stays open");
    assert_eq!(complete.ticket, 11);
}
