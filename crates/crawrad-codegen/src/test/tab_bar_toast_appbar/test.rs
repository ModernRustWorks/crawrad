use crate::targets::makepad::GeradorMakepad;
use crate::{Gerador, ProjectForms, ProjectGeneration};
use crawrad_ir::{Document, Rect, Value};
use crawrad_registry::Registry;

fn make_form(name: &str) -> Document {
    let mut doc = Document::new(name, "Form");
    if let Some(root) = doc.node_mut(name) {
        root.set_name(name);
        root.set_rect(Rect::new(0.0, 0.0, 390.0, 844.0));
        root.set_text(name);
    }
    doc
}

#[test]
fn tab_bar_linked_to_page_control_generates_bidirectional_sync_and_hides_tab_strip() {
    let reg = Registry::builtin();
    let mut doc = make_form("form_main");

    let mut pgc = reg
        .instantiate("PageControl", "pgc1", Rect::new(0.0, 0.0, 390.0, 788.0))
        .unwrap();
    pgc.set_name("pgc1");
    doc.add_child("form_main", pgc).unwrap();

    for (id, cap) in [("tab1", "One"), ("tab2", "Two")] {
        let mut sheet = reg
            .instantiate("TabSheet", id, Rect::new(0.0, 24.0, 390.0, 764.0))
            .unwrap();
        sheet.set_name(id);
        sheet.set_text(cap);
        doc.add_child("pgc1", sheet).unwrap();
    }

    let mut tb = reg
        .instantiate("TabBar", "tab_bar1", Rect::new(0.0, 788.0, 390.0, 56.0))
        .unwrap();
    tb.set_name("tab_bar1");
    tb.props
        .insert("page_control".to_string(), Value::Ref("pgc1".to_string()));
    tb.events
        .insert("on_change".to_string(), "tab_bar1_change".to_string());
    doc.add_child("form_main", tb).unwrap();

    let files = GeradorMakepad
        .gerar(&doc, "app", &reg)
        .expect("makepad codegen");
    let designer = files
        .iter()
        .find(|f| f.caminho.to_str() == Some("src/form_main.designer.rs"))
        .unwrap()
        .conteudo
        .as_str();

    assert!(designer.contains("tab_bar1 = <CrawradTabBar>"));
    assert!(designer.contains("self.form.tab1.tab_visible = false;"));
    assert!(designer.contains("self.form.tab2.tab_visible = false;"));
    assert!(designer.contains("self.form.pgc1.active_page = idx;"));
    assert!(designer.contains("self.form.tab_bar1_change();"));
    assert!(designer.contains("let any_tab_visible ="));
}

#[test]
fn toast_generates_show_method_overlay_and_works_on_pushed_screen() {
    let reg = Registry::builtin();
    let main_doc = make_form("form_main");
    let mut sub_doc = make_form("form_sub");

    let mut toast = reg
        .instantiate("Toast", "toast1", Rect::new(8.0, 8.0, 28.0, 28.0))
        .unwrap();
    toast.set_name("toast1");
    toast
        .props
        .insert("action".to_string(), Value::Str("Undo".to_string()));
    toast
        .events
        .insert("on_action".to_string(), "toast1_action".to_string());
    sub_doc.add_child("form_sub", toast).unwrap();

    let project_forms = ProjectForms {
        forms: vec!["form_main".to_string(), "form_sub".to_string()],
        main: "form_main".to_string(),
    };

    let main_files = GeradorMakepad
        .generate_for_project(
            &main_doc,
            &ProjectGeneration {
                crate_name: "app",
                registry: &reg,
                bases: &[],
                is_base: false,
                project_forms: &project_forms,
                main_doc: None,
            },
        )
        .unwrap();
    let main_designer = main_files
        .iter()
        .find(|f| f.caminho.to_str() == Some("src/form_main.designer.rs"))
        .unwrap()
        .conteudo
        .as_str();
    assert!(main_designer.contains("crawrad_toast_overlay = <CrawradToastOverlay> {}"));
    assert!(main_designer.contains("crawrad_screens.dispatch_toast_actions(cx);"));

    let sub_files = GeradorMakepad
        .generate_for_project(
            &sub_doc,
            &ProjectGeneration {
                crate_name: "app",
                registry: &reg,
                bases: &[],
                is_base: false,
                project_forms: &project_forms,
                main_doc: Some(&main_doc),
            },
        )
        .unwrap();
    let sub_designer = sub_files
        .iter()
        .find(|f| f.caminho.to_str() == Some("src/form_sub.designer.rs"))
        .unwrap()
        .conteudo
        .as_str();
    assert!(sub_designer.contains("pub fn show(&mut self, text: impl Into<String>)"));
    assert!(
        sub_designer.contains("crawrad_runtime::toast::take_action(self.form.toast1.source_id)")
    );
    assert!(sub_designer.contains("self.form.toast1_action();"));
    assert!(sub_designer.contains("fn dispatch_toast_actions(&mut self, cx: &mut Cx)"));
}

#[test]
fn toolbar_appbar_and_classic_generate_expected_code() {
    let reg = Registry::builtin();
    let mut main_doc = make_form("form_main");
    let mut classic_bar = reg
        .instantiate("ToolBar", "tbr_classic", Rect::new(0.0, 0.0, 390.0, 32.0))
        .unwrap();
    classic_bar.set_name("tbr_classic");
    main_doc.add_child("form_main", classic_bar).unwrap();

    let mut sub_doc = make_form("form_sub");
    let mut app_bar = reg
        .instantiate("ToolBar", "tbr_app", Rect::new(0.0, 0.0, 390.0, 50.0))
        .unwrap();
    app_bar.set_name("tbr_app");
    app_bar.props.insert(
        "makepad.style".to_string(),
        Value::Enum("AppBar".to_string()),
    );
    app_bar.props.insert(
        "makepad.title".to_string(),
        Value::Str("Details".to_string()),
    );
    sub_doc.add_child("form_sub", app_bar).unwrap();

    let project_forms = ProjectForms {
        forms: vec!["form_main".to_string(), "form_sub".to_string()],
        main: "form_main".to_string(),
    };

    let main_files = GeradorMakepad
        .generate_for_project(
            &main_doc,
            &ProjectGeneration {
                crate_name: "app",
                registry: &reg,
                bases: &[],
                is_base: false,
                project_forms: &project_forms,
                main_doc: None,
            },
        )
        .unwrap();
    let main_designer = main_files
        .iter()
        .find(|f| f.caminho.to_str() == Some("src/form_main.designer.rs"))
        .unwrap()
        .conteudo
        .as_str();
    assert!(main_designer.contains("tbr_classic = <View> {\n                margin: {left: 0, top: 0}\n                width: 390, height: 32,\n                flow: Overlay,"));
    assert!(!main_designer.contains("CRAWRAD_IS_PUSHED_SCREEN"));

    let sub_files = GeradorMakepad
        .generate_for_project(
            &sub_doc,
            &ProjectGeneration {
                crate_name: "app",
                registry: &reg,
                bases: &[],
                is_base: false,
                project_forms: &project_forms,
                main_doc: Some(&main_doc),
            },
        )
        .unwrap();
    let sub_designer = sub_files
        .iter()
        .find(|f| f.caminho.to_str() == Some("src/form_sub.designer.rs"))
        .unwrap()
        .conteudo
        .as_str();
    assert!(sub_designer.contains("const CRAWRAD_IS_PUSHED_SCREEN: bool = true;"));
    assert!(sub_designer.contains("width: 390, height: 50.0,"));
    assert!(sub_designer.contains("back_btn = <ButtonFlatter>"));
    assert!(sub_designer.contains("crawrad_runtime::screens::should_show_back"));
    assert!(sub_designer.contains("crawrad_runtime::screens::close();"));
}
