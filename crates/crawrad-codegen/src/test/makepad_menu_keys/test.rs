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
