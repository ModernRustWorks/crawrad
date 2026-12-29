//! An open box keeps from the form behind it what the person does.

use super::*;
use crawrad_runtime::dialogs::show_message;

#[test]
fn a_click_and_a_key_stay_with_the_box_until_it_is_answered() {
    let mut cx = Cx::new(Box::new(|_, _| {}));
    let view = WidgetRef::empty();
    let click = Event::MouseMove(MouseMoveEvent {
        abs: dvec2(10.0, 10.0),
        window_id: CxWindowPool::id_zero(),
        modifiers: KeyModifiers::default(),
        time: 0.0,
        handled: Default::default(),
    });
    let key = |key_code| {
        Event::KeyDown(KeyEvent {
            key_code,
            is_repeat: false,
            modifiers: KeyModifiers::default(),
            time: 0.0,
        })
    };
    assert!(!handle_dialog_key(&mut cx, &view, &click));

    show_message("Delete it?");
    assert!(handle_dialog_key(&mut cx, &view, &click));
    assert!(handle_dialog_key(&mut cx, &view, &key(KeyCode::Tab)));
    assert!(is_dialog_open(), "neither is an answer");
    // What is not the person's goes on: the clock, the drawing, the lost keyboard.
    assert!(!handle_dialog_key(&mut cx, &view, &Event::Startup));

    assert!(handle_dialog_key(&mut cx, &view, &key(KeyCode::Escape)));
    assert!(!is_dialog_open());
    assert!(!handle_dialog_key(&mut cx, &view, &click));
}
