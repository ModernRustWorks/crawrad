use super::{Focus, rewrite};
use makepad_widgets::makepad_draw::text::selection::Cursor;
use makepad_widgets::*;

fn key(code: KeyCode, shift: bool) -> KeyEvent {
    KeyEvent {
        key_code: code,
        modifiers: KeyModifiers {
            shift,
            ..KeyModifiers::default()
        },
        ..KeyEvent::default()
    }
}

/// The platform's primary modifier: `Cmd` (logo) on Apple, `Ctrl` elsewhere. Shortcuts
/// written `Ctrl+...` follow it, so a test that presses one must press the right key.
const APPLE: bool = cfg!(target_vendor = "apple");

#[test]
fn enter_in_a_memo_reaches_the_widget_as_the_key_that_breaks_the_line() {
    let got =
        rewrite(&key(KeyCode::ReturnKey, false), Focus::Memo).expect("Enter must be rewritten");
    assert_eq!(got.key_code, KeyCode::ReturnKey);
    assert!(
        got.modifiers.shift,
        "makepad breaks the line on Shift+Enter"
    );
}

#[test]
fn shift_enter_in_a_memo_already_breaks_the_line() {
    assert_eq!(rewrite(&key(KeyCode::ReturnKey, true), Focus::Memo), None);
}

#[test]
fn shift_enter_in_an_edit_reaches_it_as_a_plain_enter() {
    let got = rewrite(&key(KeyCode::ReturnKey, true), Focus::Edit)
        .expect("Shift+Enter must be rewritten");
    assert!(
        !got.modifiers.shift,
        "a one-line box never gets the line-break key"
    );
}

#[test]
fn enter_in_an_edit_is_left_alone() {
    assert_eq!(rewrite(&key(KeyCode::ReturnKey, false), Focus::Edit), None);
}

#[test]
fn other_keys_and_other_modifiers_go_through_as_they_are() {
    assert_eq!(rewrite(&key(KeyCode::KeyA, false), Focus::Memo), None);
    let mut ctrl_enter = key(KeyCode::ReturnKey, false);
    ctrl_enter.modifiers.control = true;
    let got = rewrite(&ctrl_enter, Focus::Memo).unwrap();
    assert!(got.modifiers.control, "the other modifiers are kept");
}

#[test]
fn key_by_name_translates_function_keys() {
    use super::key_by_name;
    assert_eq!(key_by_name("F1"), Some(KeyCode::F1));
    assert_eq!(key_by_name("F5"), Some(KeyCode::F5));
    assert_eq!(key_by_name("F12"), Some(KeyCode::F12));
    assert_eq!(key_by_name("F"), Some(KeyCode::KeyF));
    assert_eq!(key_by_name("F0"), None);
    assert_eq!(key_by_name("F13"), None);
}

#[test]
fn key_by_name_translates_alphanumeric_and_named_keys() {
    use super::key_by_name;
    assert_eq!(key_by_name("a"), Some(KeyCode::KeyA));
    assert_eq!(key_by_name("Z"), Some(KeyCode::KeyZ));
    assert_eq!(key_by_name("1"), Some(KeyCode::Key1));
    assert_eq!(key_by_name("Del"), Some(KeyCode::Delete));
    assert_eq!(key_by_name("Delete"), Some(KeyCode::Delete));
    assert_eq!(key_by_name("Esc"), Some(KeyCode::Escape));
    assert_eq!(key_by_name("Return"), Some(KeyCode::ReturnKey));
    assert_eq!(key_by_name("Space"), Some(KeyCode::Space));
    assert_eq!(key_by_name("Left"), Some(KeyCode::ArrowLeft));
    assert_eq!(key_by_name("NumpadAdd"), Some(KeyCode::NumpadAdd));
    assert_eq!(key_by_name("nonexistent_key"), None);
}

#[test]
fn parse_chord_decomposes_modifiers_and_key() {
    use super::{Chord, parse_chord};
    let (key, chord) = parse_chord("Ctrl+Shift+B").expect("valid chord");
    assert_eq!(key, KeyCode::KeyB);
    assert_eq!(
        chord,
        Chord {
            primary: true,
            shift: true,
            alt: false,
        }
    );

    let (key2, chord2) = parse_chord("Alt+F4").expect("valid chord");
    assert_eq!(key2, KeyCode::F4);
    assert_eq!(
        chord2,
        Chord {
            primary: false,
            shift: false,
            alt: true,
        }
    );

    assert_eq!(parse_chord("UnknownKey"), None);
}

#[test]
fn arrow_direction_reports_unit_signs() {
    use super::arrow_direction;
    assert_eq!(arrow_direction(KeyCode::ArrowLeft), Some((-1.0, 0.0)));
    assert_eq!(arrow_direction(KeyCode::ArrowRight), Some((1.0, 0.0)));
    assert_eq!(arrow_direction(KeyCode::ArrowUp), Some((0.0, -1.0)));
    assert_eq!(arrow_direction(KeyCode::ArrowDown), Some((0.0, 1.0)));
    assert_eq!(arrow_direction(KeyCode::Space), None);
}

#[test]
fn digit_of_extracts_bookmark_numbers() {
    use super::digit_of;
    assert_eq!(digit_of(KeyCode::Key1), Some(1));
    assert_eq!(digit_of(KeyCode::Key5), Some(5));
    assert_eq!(digit_of(KeyCode::Key9), Some(9));
    assert_eq!(digit_of(KeyCode::Key0), None);
    assert_eq!(digit_of(KeyCode::KeyA), None);
}

#[test]
fn matches_shortcut_requires_exact_modifiers() {
    use super::matches_shortcut;
    let mods = KeyModifiers {
        control: !APPLE,
        logo: APPLE,
        ..Default::default()
    };
    assert!(matches_shortcut("Ctrl+Z", KeyCode::KeyZ, &mods));

    let mut shift_mods = mods;
    shift_mods.shift = true;
    assert!(!matches_shortcut("Ctrl+Z", KeyCode::KeyZ, &shift_mods));
}

live_design! {
    use link::widgets::*;

    FieldForm = {{FieldForm}} { page: <View> { field = <TextInput> {} } }
}

#[derive(Live, LiveHook)]
struct FieldForm {
    #[live]
    page: WidgetRef,
}

impl LiveRegister for FieldForm {}

/// Makepad 1.0.0 had no case for these keys: they did nothing in an Edit, a Memo, a
/// grid cell and the fields of the IDE. The fix is in `vendor/makepad-widgets` (#556).
#[test]
fn the_keys_that_go_further_than_one_letter_move_select_and_take_in_a_field() {
    let mut cx = Cx::new(Box::new(|_, _| {}));
    FieldForm::register_main_module(&mut cx);
    makepad_widgets::live_design(&mut cx);
    live_design(&mut cx);
    let registry = cx.live_registry.clone();
    registry.borrow_mut().expand_all_documents(&mut Vec::new());
    cx.live_scan_dependencies();
    cx.native_load_dependencies();
    let form = FieldForm::new_main(&mut cx).expect("the form comes from the DSL");
    let field = form.page.text_input(id!(field));
    let mut field = field.borrow_mut().expect("a text field");
    let text = "um pão\ndois  três";
    field.set_text(&mut cx, text);
    let mut leap = |from, key_code, word: bool| {
        let cursor = Cursor {
            index: from,
            prefer_next_row: false,
        };
        field.set_cursor(&mut cx, cursor, false);
        let modifiers = KeyModifiers {
            control: word && !APPLE,
            alt: word && APPLE,
            ..Default::default()
        };
        let key = KeyEvent {
            key_code,
            modifiers,
            ..Default::default()
        };
        field.caret_leap(&key).map(|to| to.index)
    };

    assert_eq!(leap(10, KeyCode::Home, false), Some(8));
    assert_eq!(leap(10, KeyCode::End, false), Some(text.len()));
    assert_eq!(leap(2, KeyCode::End, false), Some(7), "the end of its line");
    assert_eq!(leap(text.len(), KeyCode::ArrowLeft, true), Some(14));
    assert_eq!(leap(14, KeyCode::ArrowLeft, true), Some(8));
    assert_eq!(leap(8, KeyCode::ArrowLeft, true), Some(3));
    assert_eq!(leap(0, KeyCode::ArrowLeft, true), Some(0));
    assert_eq!(leap(3, KeyCode::ArrowRight, true), Some(8));
    assert_eq!(leap(8, KeyCode::ArrowRight, true), Some(14));
    assert_eq!(leap(14, KeyCode::ArrowRight, true), Some(text.len()));
    if !APPLE {
        assert_eq!(leap(10, KeyCode::Home, true), Some(0));
        assert_eq!(leap(2, KeyCode::End, true), Some(text.len()));
    }
    assert_eq!(
        leap(3, KeyCode::ArrowLeft, false),
        None,
        "one letter: the field's"
    );
}
