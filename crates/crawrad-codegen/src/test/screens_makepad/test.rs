use crate::targets::makepad::GeradorMakepad;
use crate::{Gerador, ProjectForms, ProjectGeneration};
use crawrad_ir::{Document, Node, Rect};
use crawrad_registry::Registry;

fn make_form(name: &str, w: f32, h: f32) -> Document {
    let mut doc = Document::new(name, "Form");
    if let Some(root) = doc.node_mut(name) {
        root.set_name(name);
        root.set_rect(Rect::new(0.0, 0.0, w, h));
        root.set_text(name);
    }
    doc
}

#[test]
fn two_form_project_emits_screen_host_and_secondary_push_without_window() {
    let reg = Registry::builtin();
    let mut main_doc = make_form("form_main", 390.0, 844.0);
    let events = &mut main_doc.node_mut("form_main").expect("the root").events;
    events.insert("on_activate".to_string(), "come_back".to_string());
    events.insert("on_deactivate".to_string(), "leave".to_string());
    let field = reg
        .instantiate("Edit", "edit1", Rect::new(8.0, 8.0, 90.0, 24.0))
        .unwrap();
    main_doc.add_child("form_main", field).unwrap();
    let mut order_doc = make_form("form_order", 360.0, 640.0);
    if let Some(root) = order_doc.node_mut("form_order") {
        root.events
            .insert("on_back".to_string(), "form_order_back".to_string());
    }
    let mut btn = Node::new("btn_ok", "Button");
    btn.set_name("btn_ok");
    btn.set_rect(Rect::new(16.0, 16.0, 100.0, 32.0));
    order_doc.add_child("form_order", btn).unwrap();

    let project_forms = ProjectForms {
        forms: vec!["form_main".to_string(), "form_order".to_string()],
        main: "form_main".to_string(),
    };
    let generator = GeradorMakepad;

    let main_files = generator
        .generate_for_project(
            &main_doc,
            &ProjectGeneration {
                crate_name: "orders_app",
                registry: &reg,
                bases: &[],
                is_base: false,
                project_forms: &project_forms,
                main_doc: None,
            },
        )
        .expect("main form generation");
    let main_designer = main_files
        .iter()
        .find(|f| f.caminho.to_str() == Some("src/form_main.designer.rs"))
        .expect("main designer")
        .conteudo
        .as_str();

    assert!(main_designer.contains("ui: <Window> {"));
    assert!(main_designer.contains("crawrad_screen_host = <CrawradScreenHost> {}"));
    assert!(main_designer.contains("crate::form_order_designer::live_design(cx);"));
    assert!(main_designer.contains("crawrad_screens.handle_back(cx);"));
    assert!(main_designer.contains("app_main!(App);"));
    assert!(main_designer.contains("use crate::form_order_designer::FormOrderScreen;"));
    // The slide out of the LAST screen runs with the stack already empty: the
    // host must get the timer outside the `has_screens` block.
    let block = main_designer
        .split("if crawrad_screens.has_screens() {")
        .nth(1)
        .and_then(|rest| rest.split("\n        }\n").next())
        .expect("the routing block");
    assert!(!block.contains("handle_background_event"), "{block}");
    assert!(main_designer.contains("crawrad_screens.handle_background_event(cx, event);"));
    // The form hears that another one covered it, and that it closed (#576)
    let turns = main_designer
        .split("let crawrad_turn = crawrad_screens.take_turn();")
        .nth(1)
        .expect("the main form asks for its turn");
    let runs = |turn: &str, handler: &str| {
        let body = turns.split(turn).nth(1).expect("the turn is answered");
        body.trim_start().starts_with(handler)
    };
    assert!(runs("Some(true) {", "self.form.come_back();"), "{turns}");
    assert!(runs("Some(false) {", "self.form.leave();"), "{turns}");
    // Forms shown in a Panel are placed before the event reaches the widgets
    // and after the handlers ran; the main form leaves them Tab and the cursor.
    assert_eq!(
        main_designer
            .matches("pages::show_requested(cx, &self.ui, crawrad_create_screen);")
            .count(),
        2
    );
    assert!(main_designer.contains(
        "if !crawrad_runtime_makepad::pages::has_keyboard(cx) && crawrad_runtime_makepad::tab_order::tab_key("
    ));
    assert!(main_designer.contains(
        "if let Event::MouseMove(e) = event && !crawrad_runtime_makepad::pages::took_pointer() {"
    ));
    // Each form is made in a function of its own, never in the one they share: that one
    // kept room on the stack for every form of the project, and a debug build ran out.
    let factory = main_designer
        .split("fn crawrad_create_screen(")
        .nth(1)
        .expect("the factory");
    assert!(factory.contains("return crawrad_runtime_makepad::screens::open("));
    assert!(!main_designer.contains("App as LiveNew>::new_main"));
    // Makepad panics on a live file registered twice.
    assert_eq!(
        main_designer
            .matches("makepad_widgets::live_design(cx);")
            .count(),
        1
    );
    assert!(!main_designer.contains("pub fn push(self)"));

    let order_files = generator
        .generate_for_project(
            &order_doc,
            &ProjectGeneration {
                crate_name: "orders_app",
                registry: &reg,
                bases: &[],
                is_base: false,
                project_forms: &project_forms,
                main_doc: Some(&main_doc),
            },
        )
        .expect("secondary form generation");
    let order_designer = order_files
        .iter()
        .find(|f| f.caminho.to_str() == Some("src/form_order.designer.rs"))
        .expect("order designer")
        .conteudo
        .as_str();

    assert!(!order_designer.contains("<Window>"));
    assert!(order_designer.contains("ui: <View> {"));
    assert!(!order_designer.contains("app_main!(App);"));
    assert!(
        order_designer
            .contains("/// Pushes this form onto the screen stack over the current screen.")
    );
    assert!(order_designer.contains("pub fn push(self)"));
    assert!(order_designer.contains("pub fn show_in(self, panel: &str)"));
    assert!(!order_designer.contains("crawrad_runtime_makepad::pages::"));
    assert!(order_designer.contains("impl crawrad_runtime_makepad::screens::ScreenApp for App"));
    assert!(order_designer.contains(
        "fn handle_back(&mut self, cx: &mut Cx) -> bool {\n        self.form.form_order_back();"
    ));
}

#[test]
fn single_form_project_has_no_screen_host_or_push() {
    let reg = Registry::builtin();
    let main_doc = make_form("form_main", 640.0, 480.0);
    let generator = GeradorMakepad;
    let files = generator
        .gerar(&main_doc, "single_app", &reg)
        .expect("single form generation");
    let designer = files
        .iter()
        .find(|f| f.caminho.to_str() == Some("src/form_main.designer.rs"))
        .expect("designer")
        .conteudo
        .as_str();

    assert!(!designer.contains("CrawradScreenHost"));
    assert!(!designer.contains("crawrad_screen_host"));
    assert!(!designer.contains("crawrad_runtime_makepad::pages::"));
    assert!(!designer.contains("pub fn push(self)"));
    assert!(designer.contains("app_main!(App);"));
}

#[test]
fn a_form_with_no_border_is_only_what_it_holds() {
    let reg = Registry::builtin();
    let project_forms = ProjectForms {
        forms: vec!["form_main".to_string(), "form_box".to_string()],
        main: "form_main".to_string(),
    };
    let designer = |name: &str, border: &str, color: Option<crawrad_ir::Color>| {
        let mut doc = make_form(name, 390.0, 300.0);
        let props = &mut doc.node_mut(name).unwrap().props;
        let border = crawrad_ir::Value::Enum(border.to_string());
        props.insert("border_style".to_string(), border);
        if let Some(color) = color {
            props.insert("color".to_string(), crawrad_ir::Value::Color(color));
        }
        let main_doc = make_form("form_main", 390.0, 300.0);
        GeradorMakepad
            .generate_for_project(
                &doc,
                &ProjectGeneration {
                    crate_name: "box_app",
                    registry: &reg,
                    bases: &[],
                    is_base: false,
                    project_forms: &project_forms,
                    main_doc: (name != "form_main").then_some(&main_doc),
                },
            )
            .expect("generates")
            .into_iter()
            .find(|f| f.caminho.to_string_lossy().ends_with(".designer.rs"))
            .expect("the designer")
            .conteudo
    };

    let usual = designer("form_box", "bsSizeable", None);
    assert!(usual.contains("screens::push(Box::new(self)"));
    assert!(usual.contains("show_bg: true,\n            draw_bg: { color: "));

    let bare = designer("form_box", "bsNone", None);
    assert!(bare.contains("screens::push_frameless(Box::new(self)"));
    assert!(bare.contains("show_bg: false,\n            draw_bg: { color: "));

    let painted = designer("form_box", "bsNone", Some(crawrad_ir::Color::rgb(1, 2, 3)));
    assert!(painted.contains("show_bg: true,\n            draw_bg: { color: "));

    assert!(designer("form_main", "bsSizeable", None).contains("caption::make_room("));
    assert!(designer("form_main", "bsNone", None).contains("caption::hide("));
}

/// **`MinWidth` and `MinHeight` reach the window**, which opens no smaller than
/// they say; a form that sets neither limits nothing.
#[test]
fn the_window_does_not_get_smaller_than_the_form_says() {
    let designer = |smallest: &[(&str, i64)]| {
        let mut doc = make_form("form_main", 390.0, 300.0);
        let props = &mut doc.node_mut("form_main").unwrap().props;
        for (key, side) in smallest {
            props.insert(key.to_string(), crawrad_ir::Value::Int(*side));
        }
        GeradorMakepad
            .gerar(&doc, "small_app", &Registry::builtin())
            .expect("generates")
            .into_iter()
            .find(|f| f.caminho.to_string_lossy().ends_with(".designer.rs"))
            .expect("the designer")
            .conteudo
    };
    assert!(!designer(&[]).contains("caption::limit("));

    let limited = designer(&[("min_width", 500), ("min_height", 200)]);
    assert!(
        limited.contains("caption::limit(cx, &self.ui, e.window_id, dvec2(500.0, 200.0));"),
        "{limited}"
    );
    assert!(limited.contains("caption::make_room(cx, &self.ui, dvec2(500.0, 300.0));"));
}

/// **A form shown over another does not place the window**, which is the other's:
/// opening it moved the program back to the middle of the monitor.
#[test]
fn only_the_form_that_owns_the_window_places_it() {
    let project_forms = ProjectForms {
        forms: vec!["form_main".to_string(), "form_order".to_string()],
        main: "form_main".to_string(),
    };
    let designer = |name: &str, state: &str| {
        let mut doc = make_form(name, 390.0, 300.0);
        let props = &mut doc.node_mut(name).unwrap().props;
        for (key, value) in [("position", "poScreenCenter"), ("window_state", state)] {
            props.insert(key.to_string(), crawrad_ir::Value::Enum(value.to_string()));
        }
        let main_doc = make_form("form_main", 390.0, 300.0);
        GeradorMakepad
            .generate_for_project(
                &doc,
                &ProjectGeneration {
                    crate_name: "small_app",
                    registry: &Registry::builtin(),
                    bases: &[],
                    is_base: false,
                    project_forms: &project_forms,
                    main_doc: (name != "form_main").then_some(&main_doc),
                },
            )
            .expect("generates")
            .into_iter()
            .find(|f| f.caminho.to_string_lossy().ends_with(".designer.rs"))
            .expect("the designer")
            .conteudo
    };
    let main = designer("form_main", "wsMaximized");
    assert!(main.contains("window::centre(") && main.contains("CxOsOp::MaximizeWindow"));

    let over = designer("form_lists", "wsMaximized");
    assert!(
        !over.contains("window::centre(") && !over.contains("CxOsOp::MaximizeWindow"),
        "{over}"
    );
}

/// A second screen closes by the runtime's `ModalResult`: a dialog on it uses
/// the same type, or the screen does not compile (#568).
#[test]
fn a_screen_with_a_dialog_has_one_type_of_answer() {
    let reg = Registry::builtin();
    let main_doc = make_form("form_main", 390.0, 844.0);
    let mut lists_doc = make_form("form_lists", 360.0, 640.0);
    let asks = reg
        .instantiate("MessageDialog", "dlg1", Rect::new(8.0, 8.0, 28.0, 28.0))
        .unwrap();
    lists_doc.add_child("form_lists", asks).unwrap();
    let files = GeradorMakepad
        .generate_for_project(
            &lists_doc,
            &ProjectGeneration {
                crate_name: "lists_app",
                registry: &reg,
                bases: &[],
                is_base: false,
                project_forms: &ProjectForms {
                    forms: vec!["form_main".to_string(), "form_lists".to_string()],
                    main: "form_main".to_string(),
                },
                main_doc: Some(&main_doc),
            },
        )
        .expect("the second screen");
    let designer = files
        .iter()
        .find(|f| f.caminho.ends_with("form_lists.designer.rs"))
        .expect("its designer");
    let text = &designer.conteudo;
    assert!(text.contains("self.form.modal_result() != ModalResult::None"));
    assert!(text.contains("pub use crawrad_runtime::ModalResult;"));
    assert!(!text.contains("enum ModalResult"));
}
