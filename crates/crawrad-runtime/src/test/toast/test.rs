use crate::toast::{
    DEFAULT_DURATION_SECS, ToastQueue, ToastRequest, bar_width, clear_all, drain_requests,
    has_pending_requests, notify_action, show, take_action,
};

#[test]
fn new_toast_replaces_current_and_expires_after_duration() {
    let mut q = ToastQueue::new();
    assert!(!q.is_active());

    q.push(
        ToastRequest {
            source_id: 1,
            text: "First".to_string(),
            action: String::new(),
            duration_secs: DEFAULT_DURATION_SECS as f64,
        },
        10.0,
    );
    assert!(q.is_active());
    assert_eq!(q.current().unwrap().text, "First");

    // A new toast replaces the current one immediately.
    q.push(
        ToastRequest {
            source_id: 2,
            text: "Second".to_string(),
            action: "Undo".to_string(),
            duration_secs: 2.0,
        },
        11.0,
    );
    assert_eq!(q.current().unwrap().text, "Second");
    assert_eq!(q.current().unwrap().action, "Undo");
    assert!(!q.advance(12.5));
    assert!(q.is_active());

    assert!(q.advance(13.0));
    assert!(!q.is_active());
    assert!(q.current().is_none());
}

#[test]
fn show_and_action_queues_roundtrip_by_source_id() {
    clear_all();
    assert!(!has_pending_requests());

    show(42, "Saved", "Open", 3.0);
    assert!(has_pending_requests());
    let reqs = drain_requests();
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].source_id, 42);
    assert_eq!(reqs[0].text, "Saved");
    assert_eq!(reqs[0].action, "Open");
    assert!(!has_pending_requests());

    notify_action(42);
    assert!(!take_action(99));
    assert!(take_action(42));
    assert!(!take_action(42));
}

#[test]
fn a_press_on_the_toast_survives_the_draws_between_down_and_up() {
    use crate::toast::{PressOwner, PressStep};

    let mut owner = PressOwner::default();
    assert!(owner.take(PressStep::Down { inside: true }));
    assert!(!owner.take(PressStep::Unrelated));
    assert!(owner.take(PressStep::Move));
    assert!(owner.take(PressStep::Up), "the release is the toast's too");
    assert!(!owner.take(PressStep::Up), "and only that one");
}

#[test]
fn a_press_that_began_elsewhere_is_never_the_toasts() {
    use crate::toast::{PressOwner, PressStep};

    let mut owner = PressOwner::default();
    assert!(!owner.take(PressStep::Down { inside: false }));
    assert!(!owner.take(PressStep::Move));
    assert!(!owner.take(PressStep::Up));
}

#[test]
fn the_toast_is_the_whole_width_of_a_phone_and_as_wide_as_its_text_on_a_desktop() {
    assert_eq!(bar_width(400.0, "Saved", ""), 372.0);
    assert_eq!(bar_width(1440.0, "Saved", ""), 344.0, "never a sliver");
    let long = "The recording was saved in the Videos folder of this computer";
    let (plain, with_action) = (
        bar_width(1440.0, long, ""),
        bar_width(1440.0, long, "Show me"),
    );
    assert!(plain > 344.0 && plain < with_action && with_action <= 672.0);
    assert_eq!(bar_width(1440.0, &long.repeat(3), ""), 672.0);
    assert_eq!(bar_width(640.0, &long.repeat(3), ""), 612.0);
}
