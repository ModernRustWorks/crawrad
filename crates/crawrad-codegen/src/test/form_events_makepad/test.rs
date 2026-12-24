//! **The form event comes out as a CALL in the Makepad application too** — the
//! twin of `test/form_events/test.rs`, and the same sweep.
//!
//! # Why the same sweep twice, and not one shared test
//!
//! Because the answer is allowed to differ and MUST be measured on each side.
//! Until 17/09/2026 the two targets disagreed about which events they fired —
//! egui did `on_close` and `on_timer`, Makepad did `on_scroll` and neither did
//! the eight with a parameter — and nobody knew, because no test asked the
//! question of both. A shared test asked once would have hidden exactly that.

use crate::targets::makepad::form_events::{FormEvents, form_events};
use crawrad_ir::{Document, Rect};
use crawrad_registry::Registry;

/// A form with `event` wired to the handler `my_handler`, already through the
/// generator.
fn wired(event: &str) -> FormEvents {
    let mut d = Document::new("form_main", "Form");
    {
        let root = d.node_mut("form_main").expect("the freshly created root");
        root.set_rect(Rect::new(0.0, 0.0, 640.0, 420.0));
        root.events.insert(event.into(), "my_handler".into());
    }
    form_events(d.node("form_main").expect("the root")).expect("the form has a wired event")
}

/// Everything that form writes, in one string.
fn emitted(event: &str) -> String {
    let e = wired(event);
    format!("{}{}{}", e.items, e.on_create, e.handle)
}

/// The same single exception as the other target, and for the same reason: the
/// form IS the window, and it does not hide itself to come back.
const NOT_DISPATCHED: &[&str] = &["on_hide"];

#[test]
fn every_form_event_becomes_a_call_in_the_makepad_application() {
    let r = Registry::builtin();
    let form = r.get("Form").expect("the `Form` class of the catalogue");
    let mut missing = Vec::new();
    for ev in &form.events {
        if !ev.applies_to("makepad") || NOT_DISPATCHED.contains(&ev.name) {
            continue;
        }
        if !emitted(ev.name).contains(".my_handler(") {
            missing.push(ev.name);
        }
    }
    assert!(
        missing.is_empty(),
        "these form events do NOT become a call in the generated MAKEPAD \
         application: {missing:?}\n\n\
         The egui target may well dispatch them — that is precisely the shape \
         of the defect the two targets had before: each fired a different \
         handful, and the same form behaved differently depending on which \
         one generated it."
    );
}

#[test]
fn the_two_targets_dispatch_the_same_events() {
    let r = Registry::builtin();
    let form = r.get("Form").expect("the `Form` class of the catalogue");
    let mut only_one = Vec::new();
    for ev in &form.events {
        // Only compare events declared for both targets; target-scoped events are checked by each target's own test.
        if !ev.applies_to("egui") || !ev.applies_to("makepad") {
            continue;
        }
        let makepad = emitted(ev.name).contains(".my_handler(");
        let egui = {
            let mut d = Document::new("form_main", "Form");
            {
                let root = d.node_mut("form_main").expect("the root");
                root.set_rect(Rect::new(0.0, 0.0, 640.0, 420.0));
                root.events.insert(ev.name.into(), "my_handler".into());
            }
            let e = crate::targets::egui::form_events::form_events(
                d.node("form_main").expect("the root"),
            )
            .expect("wired");
            format!("{}{}{}{}", e.items, e.new_body, e.before, e.after).contains(".my_handler(")
        };
        if makepad != egui {
            only_one.push((ev.name, if egui { "only egui" } else { "only makepad" }));
        }
    }
    assert!(
        only_one.is_empty(),
        "these events fire in ONE target and not in the other: {only_one:?}\n\n\
         The same form, generated twice, would behave in two ways — and the \
         user has no way of knowing which half they are on. Whatever one \
         target cannot do must be written down as not done on BOTH, not left \
         to be discovered."
    );
}

#[test]
fn the_payload_of_the_eight_is_built_with_the_catalogue_type() {
    for (event, tipo) in [
        ("on_key_down", "KeyEvent {"),
        ("on_key_up", "KeyEvent {"),
        ("on_mouse_down", "MouseEvent {"),
        ("on_mouse_up", "MouseEvent {"),
        ("on_mouse_move", "MouseMoveEvent {"),
        ("on_mouse_activate", "MouseActivateEvent {"),
    ] {
        assert!(
            emitted(event).contains(tipo),
            "`{event}` is called without BUILDING the `{tipo}` in the Makepad \
             target"
        );
    }
    assert!(
        emitted("on_key_press").contains("self.form.my_handler(ch);"),
        "`on_key_press` receives the `char` that was typed, and in Makepad \
         that is `Event::TextInput`"
    );
    assert!(
        emitted("on_close_query").contains("self.form.my_handler(&mut can_close);"),
        "`on_close_query` lost the veto in the Makepad target"
    );
}

#[test]
fn the_close_query_veto_reaches_makepad() {
    assert!(
        emitted("on_close_query").contains("e.accept_close.set(false);"),
        "`OnCloseQuery` asks and ignores the answer: without setting \
         `accept_close` the window closes anyway"
    );
}

#[test]
fn the_key_table_only_names_keys_the_contract_has() {
    let known: Vec<&str> = crate::events::key_variants();
    let out = emitted("on_key_down");
    let unknown: Vec<&str> = out
        .lines()
        .filter_map(|l| l.trim().strip_prefix("KeyCode::"))
        .filter_map(|l| l.split("Key::").nth(1))
        .map(|t| t.trim_end_matches(','))
        .filter(|t| !known.contains(t))
        .collect();
    assert!(
        unknown.is_empty(),
        "the Makepad key table names {unknown:?}, which the `Key` of the \
         contract does not have. That does not fail here — it fails in the \
         USER's project, with a name they never typed"
    );
}

#[test]
fn the_click_uses_makepads_own_thresholds() {
    let out = emitted("on_dbl_click");
    assert!(
        out.contains("TAP_COUNT_TIME") && out.contains("TAP_COUNT_DISTANCE"),
        "the double click grew numbers of its own. Makepad publishes the two \
         it uses, and a click on the form has to mean what a click on a widget \
         means — otherwise the same gesture counts as two different things on \
         the same screen"
    );
}

#[test]
fn a_form_with_no_event_generates_not_one_line() {
    let mut d = Document::new("form_main", "Form");
    d.node_mut("form_main")
        .expect("the root")
        .set_rect(Rect::new(0.0, 0.0, 640.0, 420.0));
    let e = form_events(d.node("form_main").expect("the root")).expect("no event wired");
    assert!(
        e.empty() && e.items.is_empty() && e.field.is_empty(),
        "a form with no wired event got event code in the Makepad target"
    );
}

#[test]
fn on_create_targets_self_form_for_initial_sync() {
    let e = wired("on_create");
    assert_eq!(e.on_create, "            self.form.my_handler();\n");
}

#[test]
fn form_touch_tap_skips_controls_while_swipe_and_long_press_fire_anywhere() {
    let mut d = Document::new("form_main", "Form");
    {
        let root = d.node_mut("form_main").expect("the root");
        root.set_rect(Rect::new(0.0, 0.0, 640.0, 420.0));
        root.events.insert("on_click".into(), "form_click".into());
        root.events.insert("on_swipe".into(), "form_swipe".into());
        root.events
            .insert("on_long_press".into(), "form_long_press".into());
    }
    let btn = Registry::builtin()
        .instantiate("Button", "btn1", Rect::new(20.0, 20.0, 80.0, 32.0))
        .expect("button");
    d.add_child("form_main", btn).expect("child");

    let e = crate::targets::makepad::form_events::form_events_for(
        d.node("form_main").expect("the root"),
        &["btn1".to_string()],
    )
    .expect("form events");
    assert!(
        e.handle.contains("self.crawrad_form.touch.handle(event)")
            && e.handle.contains("id!(btn1)")
            && e.handle.contains(".area().rect(cx).contains(at)")
            && e.handle.contains("self.form.form_click();"),
        "tap must check controls before calling form_click:\n{}",
        e.handle
    );
    let tap_pos = e
        .handle
        .find("gesture == crawrad_runtime::Gesture::Tap")
        .expect("Tap arm");
    let lp_pos = e
        .handle
        .find("gesture == crawrad_runtime::Gesture::LongPress")
        .expect("LongPress arm");
    let sw_pos = e
        .handle
        .find("crawrad_runtime::Gesture::Swipe(")
        .expect("Swipe arm");
    assert!(
        e.handle[lp_pos..sw_pos.min(tap_pos)].contains("self.form.form_long_press()")
            && !e.handle[lp_pos..sw_pos.min(tap_pos)].contains("contains("),
        "long press must fire anywhere without control guard:\n{}",
        e.handle
    );
    assert!(
        e.handle[sw_pos..tap_pos].contains("self.form.form_swipe(")
            && !e.handle[sw_pos..tap_pos].contains("contains("),
        "swipe must fire anywhere without control guard:\n{}",
        e.handle
    );
    // Only one `Gesture::Tap` arm and one `Event::MouseUp` arm (no double click on touch).
    assert_eq!(e.handle.matches("Gesture::Tap").count(), 1);
    assert_eq!(e.handle.matches("Event::MouseUp").count(), 1);
    assert!(
        !e.handle.contains("TouchState")
            && !e.handle.contains("TouchInput")
            && !e.handle.contains("uid"),
        "generated code must not mention TouchState, TouchInput, or uid:\n{}",
        e.handle
    );
}

#[test]
fn form_with_only_on_click_also_routes_touch_tap_skipping_controls() {
    let mut d = Document::new("form_main", "Form");
    {
        let root = d.node_mut("form_main").expect("the root");
        root.set_rect(Rect::new(0.0, 0.0, 640.0, 420.0));
        root.events.insert("on_click".into(), "form_click".into());
    }
    let e = crate::targets::makepad::form_events::form_events_for(
        d.node("form_main").expect("the root"),
        &["btn1".to_string()],
    )
    .expect("form events");
    assert!(
        e.items.contains("FormTouch")
            && e.handle.contains("self.crawrad_form.touch.handle(event)")
            && e.handle.contains("id!(btn1)")
            && e.handle.contains("self.form.form_click();"),
        "form with only on_click must still handle touch Tap:\n{}",
        e.handle
    );
    assert_eq!(e.handle.matches("Gesture::Tap").count(), 1);
    assert_eq!(e.handle.matches("Event::MouseUp").count(), 1);

    let show_only = wired("on_show");
    assert!(!show_only.items.contains("FormTouch"));
    assert!(!show_only.handle.contains("FormTouch"));
}

#[test]
fn on_resume_emits_plain_resume_arm() {
    let e = wired("on_resume");
    assert!(!e.items.contains("resume_pending"));
    assert!(
        e.handle.contains("if let Event::Resume = event {"),
        "{}",
        e.handle
    );
    assert!(e.handle.contains("self.form.my_handler();"), "{}", e.handle);
    assert!(e.handle.contains("self.sync_ui(cx);"), "{}", e.handle);
}
