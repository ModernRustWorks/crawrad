use crate::targets::slint::GeradorSlint;
use crate::{Gerador, GeradorMakepad, GeradorRxp, escrever};
use crawrad_ir::{Document, Node, Rect};
use crawrad_registry::Registry;

fn sample_doc(form_name: &str) -> Document {
    let mut doc = Document::new(form_name, "Form");
    {
        let root = doc.node_mut(form_name).expect("root form");
        root.set_rect(Rect::new(0.0, 0.0, 480.0, 320.0));
        root.set_name(form_name);
        root.set_text("Sample");
    }
    let mut btn = Node::new("btn1", "Button");
    btn.set_name("btn_ok");
    btn.set_text("OK");
    btn.set_rect(Rect::new(24.0, 48.0, 96.0, 32.0));
    btn.events.insert("on_click".into(), "btn_ok_click".into());
    doc.add_child(form_name, btn).expect("add button");
    doc.validate().expect("valid");
    doc
}

fn file_content<'a>(files: &'a [crate::Arquivo], path: &str) -> &'a str {
    files
        .iter()
        .find(|f| f.caminho == std::path::Path::new(path))
        .unwrap_or_else(|| panic!("missing generated file `{path}`"))
        .conteudo
        .as_str()
}

#[test]
fn new_project_declares_data_struct_and_field_on_all_targets() {
    let reg = Registry::builtin();
    let doc = sample_doc("form_main");

    let targets: [(&str, Box<dyn Gerador>); 3] = [
        ("makepad", Box::new(GeradorMakepad)),
        ("egui", Box::new(GeradorRxp)),
        ("slint", Box::new(GeradorSlint)),
    ];

    for (name, generator) in targets {
        let files = generator.gerar(&doc, "app", &reg).expect("codegen");
        let designer = file_content(&files, "src/form_main.designer.rs");
        let user = file_content(&files, "src/form_main.rs");

        assert!(
            designer.contains("pub data: FormMainData,"),
            "{name}: designer missing `pub data: FormMainData,`:\n{designer}"
        );
        assert!(
            designer.contains("data: Default::default(),"),
            "{name}: designer missing `data: Default::default(),`:\n{designer}"
        );
        assert!(
            user.contains("#[derive(Default)]\npub struct FormMainData {}"),
            "{name}: user file missing `FormMainData`:\n{user}"
        );
        let use_pos = user
            .find("use crate::form_main_designer::*;")
            .expect("use designer");
        let data_pos = user
            .find("pub struct FormMainData {}")
            .expect("data struct");
        let impl_pos = user.find("impl FormMain {").expect("impl FormMain");
        assert!(
            use_pos < data_pos && data_pos < impl_pos,
            "{name}: `FormMainData` must sit between `use` and `impl`:\n{user}"
        );
    }
}

#[test]
fn inherited_form_gets_its_own_data_struct() {
    let reg = Registry::builtin();
    let base = sample_doc("form_base");
    let mut derived = Document::new_inherited("form_options", "Form", "form_base");
    {
        let root = derived.node_mut("form_options").expect("root");
        root.set_rect(Rect::new(0.0, 0.0, 480.0, 320.0));
        root.set_name("form_options");
    }
    derived.validate().expect("valid");

    let targets: [(&str, Box<dyn Gerador>); 3] = [
        ("makepad", Box::new(GeradorMakepad)),
        ("egui", Box::new(GeradorRxp)),
        ("slint", Box::new(GeradorSlint)),
    ];

    for (name, generator) in targets {
        let files = generator
            .generate_with_base(&derived, "app", &reg, Some(&base), false)
            .expect("codegen");
        let designer = file_content(&files, "src/form_options.designer.rs");
        let user = file_content(&files, "src/form_options.rs");

        assert!(
            designer.contains("pub data: FormOptionsData,"),
            "{name}: inherited designer missing `pub data: FormOptionsData,`:\n{designer}"
        );
        assert!(
            user.contains("pub struct FormOptionsData {}"),
            "{name}: inherited user file missing `FormOptionsData`:\n{user}"
        );
    }
}

#[test]
fn regenerating_over_existing_user_file_without_data_adds_it_once() {
    let root = std::env::temp_dir().join("crawrad_codegen_form_data_add");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).expect("create src");

    let legacy_user = "\
//! **This file is yours.**\n\
\n\
use crate::form_main_designer::*;\n\
\n\
impl FormMain {\n\
    /// `btn_ok.on_click`\n\
    pub fn btn_ok_click(&mut self) {\n\
        let x = 42;\n\
    }\n\
\n\
    // New event handlers go here.\n\
}\n";
    std::fs::write(root.join("src/form_main.rs"), legacy_user).expect("write legacy user file");

    let reg = Registry::builtin();
    let doc = sample_doc("form_main");
    let files = GeradorRxp.gerar(&doc, "app", &reg).expect("codegen");
    let report = escrever(&root, &files).expect("write");
    assert!(
        report
            .cresceram
            .contains(&std::path::PathBuf::from("src/form_main.rs"))
    );

    let after = std::fs::read_to_string(root.join("src/form_main.rs")).expect("read user file");
    assert_eq!(after.matches("pub struct FormMainData").count(), 1);
    assert!(
        after.contains("let x = 42;"),
        "user code must be kept:\n{after}"
    );
    let use_pos = after
        .find("use crate::form_main_designer::*;")
        .expect("use");
    let data_pos = after.find("pub struct FormMainData {}").expect("data");
    let impl_pos = after.find("impl FormMain {").expect("impl");
    assert!(use_pos < data_pos && data_pos < impl_pos);

    let report2 = escrever(&root, &files).expect("second write");
    assert!(
        report2
            .preservados
            .contains(&std::path::PathBuf::from("src/form_main.rs"))
    );
    let after2 = std::fs::read_to_string(root.join("src/form_main.rs")).expect("read user file");
    assert_eq!(after, after2);

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn existing_user_file_with_custom_data_fields_is_preserved_byte_for_byte() {
    let root = std::env::temp_dir().join("crawrad_codegen_form_data_preserve");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).expect("create src");

    let custom_user = "\
use crate::form_main_designer::*;\n\
\n\
#[derive(Default)]\n\
pub struct FormMainData {\n\
    pub count: u32,\n\
}\n\
\n\
impl FormMain {\n\
    /// `btn_ok.on_click`\n\
    pub fn btn_ok_click(&mut self) {\n\
        self.data.count += 1;\n\
    }\n\
\n\
    // New event handlers go here.\n\
}\n";
    std::fs::write(root.join("src/form_main.rs"), custom_user).expect("write custom user file");

    let reg = Registry::builtin();
    let doc = sample_doc("form_main");
    let files = GeradorRxp.gerar(&doc, "app", &reg).expect("codegen");
    let report = escrever(&root, &files).expect("write");

    assert!(
        report
            .preservados
            .contains(&std::path::PathBuf::from("src/form_main.rs"))
    );
    let after = std::fs::read_to_string(root.join("src/form_main.rs")).expect("read user file");
    assert_eq!(after, custom_user);

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn comment_mention_of_data_struct_does_not_count_as_defined() {
    let root = std::env::temp_dir().join("crawrad_codegen_form_data_comment");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).expect("create src");

    let commented_user = "\
use crate::form_main_designer::*;\n\
\n\
// struct FormMainData\n\
impl FormMain {\n\
    /// `btn_ok.on_click`\n\
    pub fn btn_ok_click(&mut self) {\n\
        let _ = \"struct FormMainData\";\n\
    }\n\
\n\
    // New event handlers go here.\n\
}\n";
    std::fs::write(root.join("src/form_main.rs"), commented_user).expect("write user file");

    let reg = Registry::builtin();
    let doc = sample_doc("form_main");
    let files = GeradorRxp.gerar(&doc, "app", &reg).expect("codegen");
    let report = escrever(&root, &files).expect("write");

    assert!(
        report
            .cresceram
            .contains(&std::path::PathBuf::from("src/form_main.rs"))
    );
    let after = std::fs::read_to_string(root.join("src/form_main.rs")).expect("read user file");
    assert!(
        after.contains("pub struct FormMainData {}"),
        "commented mention must not prevent generation:\n{after}"
    );

    let _ = std::fs::remove_dir_all(&root);
}
