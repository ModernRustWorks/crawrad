use crate::{Events, PlatformFamily, Props, Registry};

#[test]
fn main_menu_unavailable_on_mobile_with_reason() {
    let reg = Registry::builtin();
    let menu = reg.get("MainMenu").expect("MainMenu");
    assert!(menu.available_on(PlatformFamily::Desktop));
    assert!(menu.available_on(PlatformFamily::Web));
    assert!(!menu.available_on(PlatformFamily::Mobile));
    assert_eq!(
        menu.unavailable_reason(PlatformFamily::Mobile),
        Some("a phone app has no menu bar")
    );
    assert_eq!(menu.unavailable_reason(PlatformFamily::Desktop), None);
}

#[test]
fn button_available_everywhere() {
    let reg = Registry::builtin();
    let btn = reg.get("Button").expect("Button");
    for f in PlatformFamily::ALL {
        assert!(btn.available_on(*f));
        assert_eq!(btn.unavailable_reason(*f), None);
    }
}

#[test]
fn hover_wheel_and_dblclick_events_unavailable_on_mobile() {
    for ev in [
        Events::MOUSE_ENTER,
        Events::MOUSE_LEAVE,
        Events::MOUSE_MOVE,
        Events::MOUSE_WHEEL,
        Events::MOUSE_DOUBLE_CLICK,
    ] {
        assert!(ev.available_on(PlatformFamily::Desktop));
        assert!(ev.available_on(PlatformFamily::Web));
        assert!(!ev.available_on(PlatformFamily::Mobile));
    }
    assert!(Events::MOUSE_CLICK.available_on(PlatformFamily::Mobile));
}

#[test]
fn cursor_and_hint_props_unavailable_on_mobile() {
    let cursor = Props::cursor(crawrad_ir::Cursor::Default);
    let hint = Props::hint("");
    for p in [cursor, hint] {
        assert!(p.available_on(PlatformFamily::Desktop));
        assert!(p.available_on(PlatformFamily::Web));
        assert!(!p.available_on(PlatformFamily::Mobile));
    }
}

#[test]
fn touch_and_phone_groups_match_their_platforms() {
    for ev in Events::TOUCH {
        assert!(!ev.available_on(PlatformFamily::Desktop));
        assert!(ev.available_on(PlatformFamily::Web));
        assert!(ev.available_on(PlatformFamily::Mobile));
    }
    for ev in Events::PHONE {
        assert!(!ev.available_on(PlatformFamily::Desktop));
        assert!(!ev.available_on(PlatformFamily::Web));
        assert!(ev.available_on(PlatformFamily::Mobile));
    }
    let reg = Registry::builtin();
    let edit = reg.get("Edit").expect("Edit");
    let kb = edit
        .prop("makepad.keyboard")
        .expect("Edit.makepad.keyboard");
    assert!(!kb.available_on(PlatformFamily::Desktop));
    assert!(!kb.available_on(PlatformFamily::Web));
    assert!(kb.available_on(PlatformFamily::Mobile));
    assert!(
        edit.props_for("makepad")
            .any(|p| p.key == "makepad.keyboard")
    );
    assert!(!edit.props_for("egui").any(|p| p.key == "makepad.keyboard"));
    assert!(!edit.props_for("slint").any(|p| p.key == "makepad.keyboard"));
}
