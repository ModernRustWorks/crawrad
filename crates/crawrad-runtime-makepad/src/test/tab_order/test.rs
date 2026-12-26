//! The Tab sequence's rule (`tab_order.rs`), with no window.

use super::*;

live_design! {
    use link::widgets::*;

    KeyboardForm = {{KeyboardForm}} { page: <View> { off = <TextInput> {} } }
}

#[derive(Live, LiveHook)]
struct KeyboardForm {
    #[live]
    page: WidgetRef,
}

impl LiveRegister for KeyboardForm {}

/// A control of a hidden page was never drawn, and has no place: with nobody at the
/// keyboard it passed for who had it, and took it from the dialog that had just opened.
#[test]
fn a_control_never_drawn_does_not_have_the_keyboard() {
    let mut cx = Cx::new(Box::new(|_, _| {}));
    KeyboardForm::register_main_module(&mut cx);
    makepad_widgets::live_design(&mut cx);
    live_design(&mut cx);
    let registry = cx.live_registry.clone();
    registry.borrow_mut().expand_all_documents(&mut Vec::new());
    cx.live_scan_dependencies();
    cx.native_load_dependencies();
    let form = KeyboardForm::new_main(&mut cx).expect("the form comes from the DSL");
    let off = form.page.widget(id!(off));
    assert!(!off.is_empty() && off.area().is_empty());
    assert!(cx.has_key_focus(Area::Empty), "nobody has it");
    assert!(!release_disabled(
        &mut cx,
        &[(false, false, false, off.clone())]
    ));
    let enter = Event::KeyDown(KeyEvent {
        key_code: KeyCode::ReturnKey,
        ..KeyEvent::default()
    });
    assert!(crate::keys::text_box_enter(&cx, &[], &[off], &enter).is_none());
}

/// Who asks makepad directly has a control never drawn for an answer: it is asked of
/// [`focused`], and only it.
#[test]
fn nobody_else_asks_makepad_who_has_the_keyboard() {
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let files = std::fs::read_dir(source).expect("the sources").flatten();
    for path in files.map(|one| one.path()).filter(|path| path.is_file()) {
        let text = std::fs::read_to_string(&path).expect("a source file");
        let asks = text
            .lines()
            .filter(|line| line.contains(".key_focus(cx)"))
            .count();
        assert_eq!(asks, 0, "{}: ask tabs::focused", path.display());
    }
}

#[test]
fn tab_goes_to_the_next_stop_and_wraps_round() {
    let all = [true, true, true];
    assert_eq!(next(None, &all, true), Some(0), "no focus: the first");
    assert_eq!(next(Some(0), &all, true), Some(1));
    assert_eq!(next(Some(2), &all, true), Some(0), "round from the last");
}

#[test]
fn shift_tab_goes_backwards() {
    let all = [true, true, true];
    assert_eq!(next(None, &all, false), Some(2), "no focus: the last");
    assert_eq!(next(Some(2), &all, false), Some(1));
    assert_eq!(next(Some(0), &all, false), Some(2), "round from the first");
}

#[test]
fn a_hidden_or_disabled_stop_is_skipped() {
    let middle_off = [true, false, true];
    assert_eq!(next(Some(0), &middle_off, true), Some(2));
    assert_eq!(next(Some(2), &middle_off, false), Some(0));
    assert_eq!(next(None, &[false, true], true), Some(1));
}

#[test]
fn with_no_stop_on_nothing_moves() {
    assert_eq!(next(None, &[], true), None);
    assert_eq!(next(None, &[false, false], true), None);
    assert_eq!(next(Some(0), &[true], true), Some(0), "alone, it keeps it");
}

#[test]
fn the_control_the_form_names_takes_the_keyboard() {
    let names = ["left", "right"];
    let ready = [(true, true), (true, true)];
    assert_eq!(asked(Some("right"), &names, &ready), Asked::Take(1));
    assert_eq!(asked(None, &names, &ready), Asked::Release);
}

#[test]
fn a_control_not_drawn_yet_is_waited_for_and_one_that_is_off_is_refused() {
    let names = ["left", "right"];
    let stops = [(true, false), (false, true)];
    assert_eq!(asked(Some("left"), &names, &stops), Asked::Wait);
    assert_eq!(asked(Some("right"), &names, &stops), Asked::Refuse);
    assert_eq!(asked(Some("nobody"), &names, &stops), Asked::Refuse);
}
