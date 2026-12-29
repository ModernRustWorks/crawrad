//! A search by name finds the form's own component, and not a part of another.

use makepad_widgets::*;

live_design! {
    use link::theme::*;
    use link::widgets::*;
    use crate::check_list::*;
    use crate::data_grid::*;
    use crate::list::*;
    use crate::list_view::*;

    PartsForm = {{PartsForm}} {
        page: <View> {
            left = <View> {
                grid = <CrawradDataGrid> {}
                view = <CrawradListView> {}
                box = <CrawradListBox> {}
                checks = <CrawradCheckListBox> {}
            }
            right = <View> {
                lbl_error = <Label> { text: "mine" }
                list = <Label> { text: "mine" }
            }
        }
    }
}

#[derive(Live, LiveHook)]
struct PartsForm {
    #[live]
    page: WidgetRef,
}

impl LiveRegister for PartsForm {}

#[test]
fn the_parts_of_a_component_are_not_found_by_name() {
    let mut cx = Cx::new(Box::new(|_, _| {}));
    PartsForm::register_main_module(&mut cx);
    makepad_widgets::live_design(&mut cx);
    cx.link(live_id!(theme), live_id!(crawrad_theme_dark));
    crate::live_design(&mut cx);
    live_design(&mut cx);
    let mut errors = Vec::new();
    let registry = cx.live_registry.clone();
    registry.borrow_mut().expand_all_documents(&mut errors);
    assert!(errors.is_empty(), "{errors:?}");
    cx.live_scan_dependencies();
    cx.native_load_dependencies();
    let form = PartsForm::new_main(&mut cx).expect("the form comes from the DSL");

    for name in ["lbl_error", "list"] {
        let path = [LiveId::from_str(name)];
        assert_eq!(form.page.widget(&path).text(), "mine", "{name}");
        assert_eq!(form.page.widgets(&[&path]).iter().count(), 1, "{name}");
    }
    for name in ["grid", "view", "box", "checks"] {
        let there = form.page.widget(&[LiveId::from_str(name)]);
        assert!(!there.is_empty(), "{name}");
    }
}
