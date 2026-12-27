//! Makepad menu list items place shortcuts in a right-aligned column.

use crate::Gerador;
use crate::targets::makepad::GeradorMakepad;
use crawrad_ir::{Document, Key, Node, Rect, Shortcut, Value};
use crawrad_registry::Registry;

#[test]
fn menu_list_item_puts_shortcut_in_its_own_column() {
    let mut doc = Document::new("Form1", "Form");
    if let Some(form) = doc.node_mut("Form1") {
        form.set_rect(Rect::new(0.0, 0.0, 640.0, 480.0));
        form.set_name("Form1");
        form.set_text("Form1");
    }

    let mut main_menu = Node::new("main_menu1", "MainMenu");
    main_menu.set_name("main_menu1");
    doc.add_child("Form1", main_menu).unwrap();

    let mut file_item = Node::new("mni_file", "MenuItem");
    file_item.set_name("mni_file");
    file_item.set_text("&File");
    doc.add_child("main_menu1", file_item).unwrap();

    let mut open_item = Node::new("mni_open", "MenuItem");
    open_item.set_name("mni_open");
    open_item.set_text("Open");
    open_item
        .props
        .insert("shortcut".into(), Value::Shortcut(Shortcut::ctrl(Key::O)));
    doc.add_child("mni_file", open_item).unwrap();

    let files = GeradorMakepad
        .gerar(&doc, "meu_app", &Registry::builtin())
        .expect("must generate successfully");
    let designer = files
        .iter()
        .find(|f| f.caminho.to_str() == Some("src/Form1.designer.rs"))
        .expect("designer file must exist")
        .conteudo
        .as_str();

    assert!(designer.contains("mni_open_row = <View>"), "{designer}");
    assert!(designer.contains("mni_open_key = <Label>"), "{designer}");
    assert!(designer.contains("text: \"Ctrl+O\""), "{designer}");

    let btn_start = designer
        .find("mni_open = <ButtonFlatter>")
        .expect("mni_open button DSL must exist");
    let key_start = designer
        .find("mni_open_key = <Label>")
        .expect("mni_open_key label DSL must exist");
    let btn_dsl = &designer[btn_start..key_start];
    assert!(
        !btn_dsl.contains("Ctrl+O"),
        "button DSL must not contain shortcut:\n{btn_dsl}"
    );

    assert!(designer.contains("menu::label("), "{designer}");
    assert!(designer.contains("id!(mni_open_key)"), "{designer}");
    assert!(designer.contains("id!(mni_open_row)"), "{designer}");
}

/// A menu behind a button opens at a click, asked by the form: `popup(x, y)`.
#[test]
fn a_form_opens_its_own_popup_menu() {
    let mut doc = Document::new("Form1", "Form");
    let mut menu = Node::new("popup_menu1", "PopupMenu");
    menu.set_name("pop_options");
    menu.events
        .insert("on_popup".into(), "before_options".into());
    doc.add_child("Form1", menu).unwrap();
    for (id, text) in [("item1", "Rename"), ("item2", "-"), ("item3", "Remove")] {
        let mut item = Node::new(id, "MenuItem");
        item.set_name(id);
        item.set_text(text);
        doc.add_child("popup_menu1", item).unwrap();
    }
    let files = GeradorMakepad.gerar(&doc, "my_app", &Registry::builtin());
    let files = files.expect("must generate successfully");
    let designer = files
        .iter()
        .find(|f| f.caminho.ends_with("Form1.designer.rs"));
    let designer = &designer.expect("designer file must exist").conteudo;
    assert!(designer.contains("pub fn popup(&mut self, x: f32, y: f32)"));
    let asked = designer.find("if let Some((x, y)) = self.form.pop_options.asked.take()");
    let asked = &designer[asked.expect("the window looks at what was asked")..];
    let handler = asked.find("self.form.before_options();");
    let open = asked.find("menu::open(cx, &self.ui.widget(id!(pop_options_list))");
    assert!(handler.is_some() && handler < open, "OnPopup comes first");
    // Two items of 24, a line of 7 and the 3 of each edge
    assert!(asked.contains(", at, (140.0, 61.0));"), "{asked}");
}

/// The form file names a menu by its id, and the menu has a name of its own: a right
/// click opens it by either.
#[test]
fn a_menu_with_a_name_of_its_own_opens_at_a_right_click() {
    let mut doc = Document::new("Form1", "Form");
    let mut menu = Node::new("popup_menu1", "PopupMenu");
    menu.set_name("pop_options");
    doc.add_child("Form1", menu).unwrap();
    let mut item = Node::new("menu_item1", "MenuItem");
    item.set_text("Rename");
    doc.add_child("popup_menu1", item).unwrap();
    let mut label = Node::new("label1", "Label");
    doc.add_child("Form1", Node::new("track1", "TrackBar"))
        .unwrap();
    label
        .props
        .insert("popup_menu".into(), Value::Ref("popup_menu1".into()));
    doc.add_child("Form1", label).unwrap();
    let files = GeradorMakepad.gerar(&doc, "my_app", &Registry::builtin());
    let files = files.expect("must generate successfully");
    let mut files = files.iter();
    let designer = files.find(|f| f.caminho.ends_with("Form1.designer.rs"));
    let designer = &designer.expect("designer file must exist").conteudo;
    let either = "popup_menu.as_str(), \"popup_menu1\" | \"pop_options\")";
    assert!(designer.contains(either), "{designer}");
    let free = "![id!(pop_options_list)].into_iter().any(|w| self.ui.widget(w).visible())";
    let at = |text: &str| designer.find(text).unwrap_or_else(|| panic!("{text}"));
    let track = at("crawrad_runtime_makepad::slider::press_track(");
    assert!(designer[..track].trim_end().ends_with("if no_menu_open {"));
    // Asked while the menu that this press closes is still open
    assert!(at(&format!("let no_menu_open = {free};")) < at("a press outside them closes them"));
    assert!(designer.contains(&format!("let no_menu = {free};")));
    assert!(designer.contains("self.crawrad_pointer.cover(!no_menu);"));
    assert!(designer.contains("menu::body_of(&self.ui)") && !designer.contains("id!(body)"));
}
