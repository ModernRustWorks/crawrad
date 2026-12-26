//! The caption a menu item shows.

use super::{body_of, caption, entry, placed, without_accelerator};
use makepad_widgets::*;

live_design! {
    use link::widgets::*;

    MenuForms = {{MenuForms}} {
        main: <Window> { body = <View> { list = <View> {} } }
        page: <View> { list = <View> {} }
    }
}

#[derive(Live, LiveHook)]
struct MenuForms {
    #[live]
    main: WidgetRef,
    #[live]
    page: WidgetRef,
}

impl LiveRegister for MenuForms {}

/// A page has no `body` of its own: its menus opened at the corner of the window.
#[test]
fn a_menu_opens_in_the_page_that_holds_it() {
    let mut cx = Cx::new(Box::new(|_, _| {}));
    MenuForms::register_main_module(&mut cx);
    makepad_widgets::live_design(&mut cx);
    live_design(&mut cx);
    let mut errors = Vec::new();
    let registry = cx.live_registry.clone();
    registry.borrow_mut().expand_all_documents(&mut errors);
    assert!(errors.is_empty(), "{errors:?}");
    cx.live_scan_dependencies();
    cx.native_load_dependencies();
    let forms = MenuForms::new_main(&mut cx).expect("the forms come from the DSL");
    let window = body_of(&forms.main);
    assert!(window == forms.main.widget(id!(body)) && !window.is_empty());
    assert!(body_of(&forms.page) == forms.page);
    for form in [&forms.main, &forms.page] {
        assert!(!body_of(form).widget(id!(list)).is_empty());
    }
}

#[test]
fn a_list_opens_whole_in_the_form() {
    let place = |x, y| placed(dvec2(x, y), (140.0, 100.0), dvec2(400.0, 300.0));
    assert_eq!(place(50.0, 60.0), dvec2(50.0, 60.0));
    assert_eq!(place(390.0, 290.0), dvec2(260.0, 200.0), "in the corner");
    assert_eq!(place(-5.0, 60.0), dvec2(0.0, 60.0));
    let small = placed(dvec2(10.0, 10.0), (140.0, 100.0), dvec2(90.0, 50.0));
    assert_eq!(small, dvec2(0.0, 0.0), "a form smaller than the list");
}

#[test]
fn the_accelerator_mark_is_not_shown() {
    assert_eq!(without_accelerator("&File"), "File");
    assert_eq!(without_accelerator("Save && Close"), "Save & Close");
    assert_eq!(caption("&Open", false, ""), "    Open");
    assert_eq!(entry("&Edit", false, ""), "Edit");
}

#[test]
fn the_caption_carries_the_mark_and_the_shortcut() {
    assert_eq!(caption("Save", false, ""), "    Save");
    assert_eq!(caption("Save", false, "Ctrl+S"), "    Save    Ctrl+S");
    assert_eq!(caption("Wrap", true, ""), "\u{2713} Wrap");
}

#[test]
fn a_bar_entry_takes_no_room_for_an_absent_mark() {
    assert_eq!(entry("File", false, ""), "File");
    assert_eq!(entry("Wrap", true, "Ctrl+W"), "\u{2713} Wrap    Ctrl+W");
}
