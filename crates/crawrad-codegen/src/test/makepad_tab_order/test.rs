//! The Makepad target's Tab call (`targets/makepad/tab_order.rs`).

use super::*;
use crawrad_ir::{Rect, Value};

/// A form with `left` (TabOrder 2) and `right` (0) side by side, and a
/// panel (1) holding `inner` (0).
fn form() -> Document {
    let r = crawrad_registry::Registry::builtin();
    let mut d = Document::new("form_main", "Form");
    d.node_mut("form_main")
        .unwrap()
        .set_rect(Rect::new(0.0, 0.0, 640.0, 300.0));
    let mut add = |parent: &str, class: &str, name: &str, order: i64, x: f32| {
        let mut n = r
            .instantiate(class, name, Rect::new(x, 10.0, 120.0, 60.0))
            .unwrap();
        n.set_name(name);
        n.props.insert("tab_order".into(), Value::Int(order));
        d.add_child(parent, n).unwrap();
    };
    add("form_main", "Edit", "left", 2, 10.0);
    add("form_main", "Edit", "right", 0, 300.0);
    add("form_main", "Panel", "box", 1, 150.0);
    add("box", "Edit", "inner", 0, 5.0);
    d
}

fn call() -> String {
    let d = form();
    let r = crawrad_registry::Registry::builtin();
    let emitted: Vec<&Node> = d.nodes.values().filter(|n| n.id != d.root).collect();
    tab_key_call(&r, &d, &emitted, false).unwrap()
}

#[test]
fn the_stops_come_in_tab_order_container_by_container() {
    let code = call();
    let at = |name: &str| {
        code.find(&format!("id!({name})"))
            .unwrap_or_else(|| panic!("`{name}` is no stop:\n{code}"))
    };
    assert!(
        at("right") < at("inner"),
        "right (0) before the panel (1)'s edit"
    );
    assert!(at("inner") < at("left"), "the panel's edit before left (2)");
    assert!(code.contains("// TabOrder &[1, 0]"), "{code}");
}

#[test]
fn a_container_is_no_stop() {
    assert!(
        !call().contains("id!(box)"),
        "the panel's view holds no keyboard"
    );
}

#[test]
fn the_active_control_is_named_in_the_order_of_the_stops() {
    let d = form();
    let r = crawrad_registry::Registry::builtin();
    let emitted: Vec<&Node> = d.nodes.values().filter(|n| n.id != d.root).collect();
    let (code, field) = active_control_call(&r, &d, &emitted).unwrap();
    assert!(code.contains(r#"&["right", "inner", "left"]"#), "{code}");
    assert!(field.contains("crawrad_active: Option<String>"));
    assert_eq!(
        active_control_call(&r, &d, &[]).unwrap(),
        (String::new(), "")
    );
}

/// **A form that hears `OnExit` hears it also when its own code leaves the
/// keyboard with nobody.**
#[test]
fn leaving_the_keyboard_reaches_the_focus_events() {
    let d = form();
    let r = crawrad_registry::Registry::builtin();
    let emitted: Vec<&Node> = d.nodes.values().filter(|n| n.id != d.root).collect();
    let (code, _) = active_control_call(&r, &d, &emitted).unwrap();
    let told = and_leave(&code);
    assert!(
        told.starts_with("        if crawrad_runtime_makepad::"),
        "{told}"
    );
    assert!(
        told.contains(") {\n            self.crawrad_focus.leave();\n        }\n"),
        "{told}"
    );
    assert_eq!(and_leave(""), "");
}

#[test]
fn a_form_with_no_control_that_takes_the_focus_has_no_call() {
    let d = Document::new("form_main", "Form");
    let r = crawrad_registry::Registry::builtin();
    assert_eq!(tab_key_call(&r, &d, &[], false).unwrap(), "");
}

#[test]
fn page_control_with_tab_stop_enters_tab_order_addressing_active_tab() {
    let r = crawrad_registry::Registry::builtin();
    let mut d = Document::new("form_main", "Form");
    d.node_mut("form_main")
        .unwrap()
        .set_rect(Rect::new(0.0, 0.0, 640.0, 480.0));

    let mut edit = r
        .instantiate("Edit", "edit1", Rect::new(10.0, 10.0, 100.0, 24.0))
        .unwrap();
    edit.set_name("edit1");
    edit.props.insert("tab_order".into(), Value::Int(0));
    d.add_child("form_main", edit).unwrap();

    let mut pc = r
        .instantiate(
            "PageControl",
            "page_control1",
            Rect::new(10.0, 50.0, 320.0, 200.0),
        )
        .unwrap();
    pc.set_name("page_control1");
    pc.props.insert("tab_order".into(), Value::Int(1));
    d.add_child("form_main", pc).unwrap();

    let mut t1 = r
        .instantiate("TabSheet", "tab1", Rect::new(0.0, 0.0, 320.0, 176.0))
        .unwrap();
    t1.set_name("tab1");
    d.add_child("page_control1", t1).unwrap();

    let mut t2 = r
        .instantiate("TabSheet", "tab2", Rect::new(0.0, 0.0, 320.0, 176.0))
        .unwrap();
    t2.set_name("tab2");
    d.add_child("page_control1", t2).unwrap();

    let emitted: Vec<&Node> = d.nodes.values().filter(|n| n.id != d.root).collect();
    let code = tab_key_call(&r, &d, &emitted, false).unwrap();

    let at_edit = code.find("id!(edit1)").expect("edit in tab stops");
    let at_pc = code
        .find("self.form.page_control1.active_page")
        .expect("page control addresses active page");
    assert!(at_edit < at_pc, "edit before page control");
    assert!(
        code.contains("page_control1.tabs_header.tab_0"),
        "references tab_0"
    );
    assert!(
        code.contains("page_control1.tabs_header.tab_1"),
        "references tab_1"
    );
}

#[test]
fn page_control_with_tab_stop_false_has_no_stop() {
    let r = crawrad_registry::Registry::builtin();
    let mut d = Document::new("form_main", "Form");
    d.node_mut("form_main")
        .unwrap()
        .set_rect(Rect::new(0.0, 0.0, 640.0, 480.0));

    let mut pc = r
        .instantiate(
            "PageControl",
            "page_control1",
            Rect::new(10.0, 50.0, 320.0, 200.0),
        )
        .unwrap();
    pc.set_name("page_control1");
    pc.props.insert("tab_order".into(), Value::Int(0));
    pc.props.insert("tab_stop".into(), Value::Bool(false));
    d.add_child("form_main", pc).unwrap();

    let mut t1 = r
        .instantiate("TabSheet", "tab1", Rect::new(0.0, 0.0, 320.0, 176.0))
        .unwrap();
    t1.set_name("tab1");
    d.add_child("page_control1", t1).unwrap();

    let emitted: Vec<&Node> = d.nodes.values().filter(|n| n.id != d.root).collect();
    let code = tab_key_call(&r, &d, &emitted, false).unwrap();
    assert!(
        !code.contains("page_control1"),
        "no stop when tab_stop is false"
    );
}

/// The call that takes the keyboard back reads the array the Tab call
/// declared, so the two can never disagree about which control can hold it.
#[test]
fn the_keyboard_is_taken_back_from_a_disabled_stop() {
    let d = form();
    let r = crawrad_registry::Registry::builtin();
    let emitted: Vec<&Node> = d.nodes.values().filter(|n| n.id != d.root).collect();
    let call = release_disabled_call(&r, &d, &emitted);
    assert!(
        call.contains("crawrad_runtime_makepad::tab_order::release_disabled(cx, &crawrad_tab);"),
        "{call}"
    );
}

#[test]
fn a_form_with_no_stop_reads_no_list() {
    let d = form();
    let r = crawrad_registry::Registry::builtin();
    assert!(
        tab_key_call(&r, &d, &[], false).unwrap().is_empty(),
        "no stop declares no list"
    );
    assert!(
        release_disabled_call(&r, &d, &[]).is_empty(),
        "and nothing may read a list that was never declared"
    );
}

/// Tab and the form's code bring the keyboard with the text selected, to be typed over;
/// a `Memo` keeps its caret.
#[test]
fn a_field_of_one_line_comes_with_its_text_selected() {
    let r = crawrad_registry::Registry::builtin();
    let mut d = Document::new("form_main", "Form");
    for class in ["Edit", "MaskEdit", "SpinEdit", "Memo", "Button"] {
        let at = Rect::new(0.0, 0.0, 90.0, 30.0);
        let node = r
            .instantiate(class, class.to_lowercase().as_str(), at)
            .unwrap();
        d.add_child("form_main", node).unwrap();
    }
    let emitted: Vec<&Node> = d.nodes.values().filter(|n| n.id != d.root).collect();
    let code = tab_key_call(&r, &d, &emitted, false).unwrap();
    let selects = |name: &str| {
        let on = format!("self.form.{name}.visible && self.form.{name}.enabled, ");
        let line = code.lines().find(|line| line.contains(&on));
        let line = line.unwrap_or_else(|| panic!("`{name}` is no stop: {code}"));
        line.split(", ").nth(2) == Some("true")
    };
    for name in ["edit", "maskedit", "spinedit"] {
        assert!(selects(name), "{name}: {code}");
    }
    assert!(!selects("memo") && !selects("button"), "{code}");
}
