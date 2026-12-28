use crate::screens::{
    ScreenRequest, ScreenStack, TRANSITION_DURATION_SECS, clear_requests, close, drain_pages,
    drain_requests, ease_out_cubic, has_pending_requests, push, should_show_back, show_in,
    transition_progress,
};

#[test]
fn push_and_transition_progress() {
    let mut stack = ScreenStack::new();
    assert!(stack.is_empty());
    assert!(!stack.is_animating());

    stack.push("order", 1.0, true);
    assert_eq!(stack.len(), 1);
    assert_eq!(stack.top(), Some(&"order"));
    assert!(stack.is_animating());
    assert!((stack.top_offset_fraction(1.0) - 1.0).abs() < 1e-6);

    let mid = 1.0 + TRANSITION_DURATION_SECS * 0.5;
    let expected_mid = 1.0 - ease_out_cubic(0.5);
    assert!((stack.top_offset_fraction(mid) - expected_mid).abs() < 1e-6);

    let done = 1.0 + TRANSITION_DURATION_SECS;
    assert_eq!(stack.advance(done), None);
    assert!(!stack.is_animating());
    assert!((stack.top_offset_fraction(done) - 0.0).abs() < 1e-6);
}

#[test]
fn nested_push_keeps_all_screens_in_order() {
    let mut stack = ScreenStack::new();
    stack.push("first", 0.0, true);
    stack.push("second", 0.1, true);
    stack.push("third", 0.2, true);

    assert_eq!(stack.len(), 3);
    assert_eq!(stack.screens(), &["first", "second", "third"]);
    assert_eq!(stack.top(), Some(&"third"));

    assert!(stack.close_top(0.5, true));
    assert_eq!(stack.len(), 2);
    assert_eq!(stack.top(), Some(&"second"));
    assert_eq!(stack.closing(), Some(&"third"));

    let dropped = stack.advance(0.5 + TRANSITION_DURATION_SECS);
    assert_eq!(dropped, Some("third"));
    assert_eq!(stack.closing(), None);
}

#[test]
fn close_in_middle_of_opening_transition_slides_back_from_current_position() {
    let mut stack = ScreenStack::with_duration(0.25);
    stack.push("order", 0.0, true);

    // At 0.10 s (40% open), close is requested.
    let open_at_close = transition_progress(0.10, 0.25);
    assert!((open_at_close - 0.4).abs() < 1e-6);
    assert!(stack.close_top(0.10, true));
    assert!(stack.is_empty());
    assert_eq!(stack.closing(), Some(&"order"));
    assert!(stack.is_animating());

    // Immediately at t = 0.10 s, closing offset equals the opening offset (no jump).
    let expected_at_switch = ease_out_cubic(1.0 - open_at_close);
    let actual_at_switch = stack.closing_offset_fraction(0.10).expect("closing");
    assert!((actual_at_switch - expected_at_switch).abs() < 1e-6);

    // Remaining close takes 0.4 * 0.25 = 0.10 s -> finishes at t = 0.20 s.
    assert_eq!(stack.advance(0.19), None);
    assert_eq!(stack.advance(0.20), Some("order"));
    assert!(!stack.is_animating());
    assert_eq!(stack.closing(), None);
}

#[test]
fn close_on_empty_is_noop() {
    let mut stack: ScreenStack<&str> = ScreenStack::new();
    assert!(!stack.close_top(0.0, true));
    assert!(!stack.close_top(0.0, false));
    assert!(stack.is_empty());
    assert!(!stack.is_animating());
    assert_eq!(stack.advance(1.0), None);
}

#[test]
fn un_animated_push_and_close_finish_immediately() {
    let mut stack = ScreenStack::new();
    stack.push("modal", 0.0, false);
    assert!(!stack.is_animating());
    assert_eq!(stack.top_offset_fraction(0.0), 0.0);

    assert!(stack.close_top(0.0, false));
    assert!(stack.is_empty());
    assert!(!stack.is_animating());
    assert_eq!(stack.closing(), None);
}

#[test]
fn request_queue_drains_in_order() {
    clear_requests();
    assert!(!has_pending_requests());

    push(Box::new(42_i32), "Order", 360.0, 480.0);
    close();
    assert!(has_pending_requests());

    let drained = drain_requests();
    assert_eq!(drained.len(), 2);
    assert!(!has_pending_requests());

    match &drained[0] {
        ScreenRequest::Push(p) => {
            assert_eq!(p.title, "Order");
            assert_eq!(p.width, 360.0);
            assert_eq!(p.height, 480.0);
            assert_eq!(p.form.downcast_ref::<i32>(), Some(&42));
        }
        ScreenRequest::Close => panic!("expected Push first"),
    }
    assert!(matches!(drained[1], ScreenRequest::Close));
}

#[test]
fn should_show_back_respects_mode_and_screen_stack() {
    assert!(!should_show_back("Auto", false));
    assert!(should_show_back("Auto", true));
    assert!(should_show_back("Always", false));
    assert!(should_show_back("Always", true));
    assert!(!should_show_back("Never", false));
    assert!(!should_show_back("Never", true));
}

#[test]
fn the_last_form_asked_for_a_panel_is_the_one_shown() {
    show_in("pnl_page", Box::new("start"), "Start", (800.0, 600.0));
    show_in("pnl_side", Box::new("notes"), "Notes", (200.0, 600.0));
    show_in("pnl_page", Box::new("record"), "Record", (900.0, 700.0));

    let shown: Vec<_> = drain_pages()
        .into_iter()
        .map(|r| (r.container, r.page.title, r.page.width))
        .collect();
    assert_eq!(
        shown,
        [
            ("pnl_side".to_string(), "Notes".to_string(), 200.0),
            ("pnl_page".to_string(), "Record".to_string(), 900.0),
        ]
    );
    assert!(drain_pages().is_empty());
}
