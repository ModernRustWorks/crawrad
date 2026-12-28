//! `Enabled` is told to the widgets of Makepad when it changes, and only then.

use super::*;

live_design! {
    use link::widgets::*;

    EnabledForm = {{EnabledForm}} { page: <View> {
        button = <Button> {}
        edit = <TextInput> {}
        check = <CheckBox> {}
        radio = <RadioButton> {}
        combo = <DropDown> {}
        slider = <Slider> {}
    } }
}

#[derive(Live, LiveHook)]
struct EnabledForm {
    #[live]
    page: WidgetRef,
}

impl LiveRegister for EnabledForm {}

/// A form with a `Timer` tells every control what it is many times a second. Each time,
/// the button began to fade into what it was, and the form was drawn without end.
#[test]
fn a_control_told_what_it_is_asks_for_no_drawing() {
    let mut cx = Cx::new(Box::new(|_, _| {}));
    EnabledForm::register_main_module(&mut cx);
    makepad_widgets::live_design(&mut cx);
    live_design(&mut cx);
    let mut errors = Vec::new();
    let registry = cx.live_registry.clone();
    registry.borrow_mut().expand_all_documents(&mut errors);
    assert!(errors.is_empty(), "{errors:?}");
    cx.live_scan_dependencies();
    cx.native_load_dependencies();
    let form = EnabledForm::new_main(&mut cx).expect("the form comes from the DSL");

    for control in ["button", "edit", "check", "radio", "combo", "slider"] {
        let path = [LiveId::from_str(control)];
        // The frames asked for are numbered: two in a row have nothing between them
        let mut asked = |enabled| {
            let before = cx.new_next_frame().0;
            apply(&mut cx, &form.page, &path, enabled);
            assert_eq!(form.page.widget(&path).disabled(&cx), !enabled, "{control}");
            cx.new_next_frame().0 - before - 1
        };
        assert_eq!(asked(true), 0, "{control} is enabled from the start");
        assert!(asked(false) > 0, "{control} fades out");
        assert_eq!(asked(false), 0, "{control} is disabled already");
        assert!(asked(true) > 0, "{control} comes back");
        assert_eq!(asked(true), 0, "{control} is enabled already");
    }
}
