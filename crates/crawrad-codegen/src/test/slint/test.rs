use crate::Gerador;
use crate::targets::slint::GeradorSlint;
use crate::targets::slint::layout::{position, text};
use crate::targets::slint::main_app::main_rs;
use crawrad_ir::{Document, Node, Rect, Value};

#[test]
fn slint_generator_emits_three_files() {
    let mut doc = Document::new("Form1", "Form");
    {
        let form = doc.node_mut("Form1").unwrap();
        form.set_rect(Rect::new(0.0, 0.0, 640.0, 480.0));
        form.set_name("Form1");
        form.set_text("My Slint Form");
    }

    let mut btn = Node::new("btn_ok", "Button");
    btn.set_name("btn_ok");
    btn.set_text("Confirm");
    btn.events
        .insert("on_click".to_string(), "btn_ok_click".to_string());
    let _ = doc.add_child("Form1", btn);

    let generator = GeradorSlint;
    let files = generator
        .gerar(&doc, "my_app", &crawrad_registry::Registry::builtin())
        .expect("must generate successfully");

    assert_eq!(files.len(), 3);
    let paths: Vec<_> = files.iter().map(|a| a.caminho.to_str().unwrap()).collect();
    assert!(paths.contains(&"src/main.rs"));
    assert!(paths.contains(&"src/Form1.designer.rs"));
    assert!(!paths.contains(&"src/Form1.slint"));
    assert!(paths.contains(&"src/Form1.rs"));

    let main_rs_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/main.rs")
        .unwrap();
    assert!(
        main_rs_file
            .conteudo
            .contains("Form1_designer::app_main();")
    );

    let designer_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/Form1.designer.rs")
        .unwrap();
    assert!(
        designer_file
            .conteudo
            .contains("export component Form1Window inherits Window")
    );
    assert!(designer_file.conteudo.contains("title: \"My Slint Form\";"));
    assert!(designer_file.conteudo.contains("width: 640.0px;"));
    assert!(designer_file.conteudo.contains("height: 480.0px;"));
    assert!(designer_file.conteudo.contains("btn_ok := Button"));
    // THE CAPTION AND THE WIRING, which the audit found unasserted on 27/11/2026:
    // the generator emitted both, and changing `text:` to a typo or `clicked` to
    // `pressed` left every test passing. A button with no label and no reaction
    // would have shipped.
    assert!(
        designer_file.conteudo.contains("text: \"Confirm\";"),
        "the button lost its caption"
    );
    assert!(
        designer_file
            .conteudo
            .contains("clicked => { root.btn_ok_clicked(); }"),
        "the button's click no longer reaches the callback it declares"
    );
    assert!(
        designer_file
            .conteudo
            .contains("callback btn_ok_clicked();")
    );

    let designer_rs = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/Form1.designer.rs")
        .unwrap();
    assert!(designer_rs.conteudo.contains("pub struct Form1"));
    assert!(designer_rs.conteudo.contains("slint::slint!"));
    assert!(designer_rs.conteudo.contains("pub fn app_main()"));
    assert!(designer_rs.conteudo.contains("window.on_btn_ok_clicked"));
    assert!(designer_rs.conteudo.contains("f.form.btn_ok_click();"));

    let user_rs = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/Form1.rs")
        .unwrap();
    assert!(user_rs.conteudo.contains("impl Form1"));
    assert!(user_rs.conteudo.contains("pub fn btn_ok_click(&mut self)"));
}

#[test]
fn test_slint_main_rs_formatting() {
    let code = main_rs("FormMain", "FormMain");
    assert!(code.contains("mod FormMain;"));
    assert!(code.contains("FormMain_designer::app_main();"));
}

#[test]
fn test_slint_layout_position_and_text() {
    assert_eq!(position(10.0, 25.5), "x: 10.0px; y: 25.5px;");

    let mut node = Node::new("btn", "Button");
    node.set_text("&Save File");
    assert_eq!(text(&node), "Save File");
}

#[test]
fn test_slint_generator_emits_inputs_and_toggles() {
    let mut doc = Document::new("FormMain", "Form");
    {
        let form = doc.node_mut("FormMain").unwrap();
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
        form.set_name("FormMain");
        form.set_text("User Settings");
    }

    let mut edit = Node::new("txt_username", "Edit");
    edit.set_name("txt_username");
    edit.set_text("admin");
    edit.props.insert(
        "text_hint".to_string(),
        crawrad_ir::Value::Str("Enter username".to_string()),
    );
    edit.events
        .insert("on_change".to_string(), "txt_username_change".to_string());
    edit.events
        .insert("on_return".to_string(), "txt_username_enter".to_string());
    let _ = doc.add_child("FormMain", edit);

    let mut memo = Node::new("mem_bio", "Memo");
    memo.set_name("mem_bio");
    memo.set_text("Line 1\nLine 2");
    memo.events
        .insert("on_change".to_string(), "mem_bio_change".to_string());
    let _ = doc.add_child("FormMain", memo);

    let mut chk = Node::new("chk_notify", "CheckBox");
    chk.set_name("chk_notify");
    chk.set_text("Receive Notifications");
    chk.props
        .insert("checked".to_string(), crawrad_ir::Value::Bool(true));
    chk.events
        .insert("on_click".to_string(), "chk_notify_click".to_string());
    let _ = doc.add_child("FormMain", chk);

    let mut tgl = Node::new("tgl_dark", "Toggle");
    tgl.set_name("tgl_dark");
    tgl.set_text("Dark Mode");
    tgl.events
        .insert("on_change".to_string(), "tgl_dark_change".to_string());
    let _ = doc.add_child("FormMain", tgl);

    let generator = GeradorSlint;
    let files = generator
        .gerar(&doc, "my_app", &crawrad_registry::Registry::builtin())
        .expect("must generate inputs successfully");

    let slint_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormMain.designer.rs")
        .unwrap();
    assert!(slint_file.conteudo.contains("txt_username := LineEdit"));
    // The CONTENT, not only the hint: the audit on 27/11/2026 found the hint
    // asserted and the text itself not, so a field could come up empty where the
    // form says it is filled.
    assert!(
        slint_file.conteudo.contains("text: \"admin\";"),
        "the edit lost the text the form gave it"
    );
    assert!(
        slint_file
            .conteudo
            .contains("placeholder-text: \"Enter username\";")
    );
    assert!(
        slint_file
            .conteudo
            .contains("callback txt_username_edited(string);")
    );
    assert!(
        slint_file
            .conteudo
            .contains("callback txt_username_accepted();")
    );

    assert!(slint_file.conteudo.contains("mem_bio := TextEdit"));
    assert!(
        slint_file
            .conteudo
            .contains("callback mem_bio_edited(string);")
    );

    assert!(slint_file.conteudo.contains("chk_notify := CheckBox"));
    assert!(
        slint_file
            .conteudo
            .contains("text: \"Receive Notifications\";")
    );
    assert!(slint_file.conteudo.contains("checked: true;"));
    assert!(
        slint_file
            .conteudo
            .contains("callback chk_notify_toggled(bool);")
    );

    assert!(slint_file.conteudo.contains("tgl_dark := Switch"));
    assert!(slint_file.conteudo.contains("text: \"Dark Mode\";"));
    assert!(
        slint_file
            .conteudo
            .contains("callback tgl_dark_toggled(bool);")
    );

    let designer_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormMain.designer.rs")
        .unwrap();
    assert!(designer_file.conteudo.contains("pub txt_username: Edit,"));
    assert!(designer_file.conteudo.contains("pub mem_bio: Memo,"));
    assert!(designer_file.conteudo.contains("pub chk_notify: CheckBox,"));
    assert!(designer_file.conteudo.contains("pub tgl_dark: Toggle,"));
    assert!(designer_file.conteudo.contains("pub struct Edit"));
    assert!(designer_file.conteudo.contains("pub struct Memo"));
    assert!(designer_file.conteudo.contains("pub struct CheckBox"));
    assert!(designer_file.conteudo.contains("pub struct Toggle"));
    assert!(
        designer_file
            .conteudo
            .contains("window.on_txt_username_edited")
    );
    assert!(
        designer_file
            .conteudo
            .contains("window.on_txt_username_accepted")
    );
    assert!(
        !designer_file
            .conteudo
            .contains("window.on_mem_notes_edited")
            && designer_file.conteudo.contains("window.on_mem_bio_edited")
    );
    assert!(
        designer_file
            .conteudo
            .contains("window.on_chk_notify_toggled")
    );
    assert!(
        designer_file
            .conteudo
            .contains("window.on_tgl_dark_toggled")
    );
}

#[test]
fn test_slint_generator_emits_lists_and_numerical_controls() {
    let mut doc = Document::new("FormLists", "Form");
    {
        let form = doc.node_mut("FormLists").unwrap();
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
        form.set_name("FormLists");
        form.set_text("Lists and Numerical");
    }

    let mut cbo = Node::new("cbo_theme", "ComboBox");
    cbo.set_name("cbo_theme");
    cbo.props.insert(
        "items".to_string(),
        crawrad_ir::Value::List(vec![
            crawrad_ir::Value::Str("Light".to_string()),
            crawrad_ir::Value::Str("Dark".to_string()),
            crawrad_ir::Value::Str("Auto".to_string()),
        ]),
    );
    cbo.props
        .insert("item_index".to_string(), crawrad_ir::Value::Int(1));
    cbo.events
        .insert("on_select".to_string(), "cbo_theme_select".to_string());
    let _ = doc.add_child("FormLists", cbo);

    let mut lst = Node::new("lst_items", "ListBox");
    lst.set_name("lst_items");
    lst.props.insert(
        "items".to_string(),
        crawrad_ir::Value::List(vec![
            crawrad_ir::Value::Str("First".to_string()),
            crawrad_ir::Value::Str("Second".to_string()),
        ]),
    );
    lst.props
        .insert("item_index".to_string(), crawrad_ir::Value::Int(0));
    lst.events
        .insert("on_click".to_string(), "lst_items_click".to_string());
    let _ = doc.add_child("FormLists", lst);

    let mut pb = Node::new("pb_upload", "ProgressBar");
    pb.set_name("pb_upload");
    pb.props
        .insert("min".to_string(), crawrad_ir::Value::Int(0));
    pb.props
        .insert("max".to_string(), crawrad_ir::Value::Int(100));
    pb.props
        .insert("position".to_string(), crawrad_ir::Value::Int(45));
    let _ = doc.add_child("FormLists", pb);

    let mut tb = Node::new("tb_volume", "TrackBar");
    tb.set_name("tb_volume");
    tb.props
        .insert("min".to_string(), crawrad_ir::Value::Int(0));
    tb.props
        .insert("max".to_string(), crawrad_ir::Value::Int(10));
    tb.props
        .insert("position".to_string(), crawrad_ir::Value::Int(7));
    tb.events
        .insert("on_change".to_string(), "tb_volume_change".to_string());
    let _ = doc.add_child("FormLists", tb);

    let mut spn = Node::new("spn_count", "SpinEdit");
    spn.set_name("spn_count");
    spn.props
        .insert("min_value".to_string(), crawrad_ir::Value::Int(1));
    spn.props
        .insert("max_value".to_string(), crawrad_ir::Value::Int(50));
    spn.props
        .insert("value".to_string(), crawrad_ir::Value::Int(12));
    let _ = doc.add_child("FormLists", spn);

    let generator = GeradorSlint;
    let files = generator
        .gerar(&doc, "my_app", &crawrad_registry::Registry::builtin())
        .expect("must generate lists successfully");

    let slint_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormLists.designer.rs")
        .unwrap();
    assert!(slint_file.conteudo.contains("cbo_theme := ComboBox"));
    assert!(
        slint_file
            .conteudo
            .contains("model: [\"Light\", \"Dark\", \"Auto\"];")
    );
    assert!(
        slint_file
            .conteudo
            .contains("in-out property <int> cbo_theme_current_index: 1;")
    );
    assert!(
        slint_file
            .conteudo
            .contains("current-index <=> root.cbo_theme_current_index;")
    );
    assert!(
        slint_file
            .conteudo
            .contains("callback cbo_theme_selected(int, string);")
    );

    assert!(
        slint_file
            .conteudo
            .contains("lst_items := StandardListView")
    );
    assert!(
        slint_file
            .conteudo
            .contains("in-out property <int> lst_items_current_item: 0;")
    );
    assert!(
        slint_file
            .conteudo
            .contains("current-item <=> root.lst_items_current_item;")
    );
    assert!(
        slint_file
            .conteudo
            .contains("callback lst_items_current_item_changed(int);")
    );

    assert!(slint_file.conteudo.contains("pb_upload := Rectangle"));
    assert!(
        slint_file
            .conteudo
            .contains("background: Palette.accent-background;")
    );

    assert!(slint_file.conteudo.contains("tb_volume := Slider"));
    assert!(slint_file.conteudo.contains("minimum: 0.0;"));
    assert!(slint_file.conteudo.contains("maximum: 10.0;"));
    assert!(slint_file.conteudo.contains("value: 7.0;"));
    assert!(
        slint_file
            .conteudo
            .contains("callback tb_volume_changed(float);")
    );

    // SpinEdit is hand-built on a single Rectangle surface (never SpinBox,
    // which stacks its arrows vertically) with a bare left-aligned TextInput
    // and two horizontal TouchArea step buttons side by side on the right.
    assert!(slint_file.conteudo.contains("spn_count := Rectangle"));
    assert!(!slint_file.conteudo.contains("SpinBox"));
    assert!(slint_file.conteudo.contains("spn_count_input := TextInput"));
    assert!(slint_file.conteudo.contains("horizontal-stretch: 1;"));
    assert!(slint_file.conteudo.contains("horizontal-alignment: left;"));
    assert!(slint_file.conteudo.contains("spn_count_up := TouchArea"));
    assert!(slint_file.conteudo.contains("spn_count_down := TouchArea"));
    assert!(slint_file.conteudo.contains("text: \"▲\";"));
    assert!(slint_file.conteudo.contains("text: \"▼\";"));
    assert!(
        slint_file
            .conteudo
            .contains("in-out property <string> spn_count_text: \"12\";")
    );
    assert!(
        slint_file
            .conteudo
            .contains("callback spn_count_edited(string);")
    );
    assert!(slint_file.conteudo.contains("callback spn_count_up();"));
    assert!(slint_file.conteudo.contains("callback spn_count_down();"));
    assert!(slint_file.conteudo.contains("min_value: 1"));
    assert!(slint_file.conteudo.contains("max_value: 50"));
    assert!(slint_file.conteudo.contains("value: 12"));

    let designer_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormLists.designer.rs")
        .unwrap();
    assert!(designer_file.conteudo.contains("pub cbo_theme: ComboBox,"));
    assert!(designer_file.conteudo.contains("pub lst_items: ListBox,"));
    assert!(
        designer_file
            .conteudo
            .contains("pub pb_upload: ProgressBar,")
    );
    assert!(designer_file.conteudo.contains("pub tb_volume: TrackBar,"));
    assert!(designer_file.conteudo.contains("pub spn_count: SpinEdit,"));
    assert!(designer_file.conteudo.contains("pub struct ComboBox"));
    assert!(designer_file.conteudo.contains("pub struct ListBox"));
    assert!(designer_file.conteudo.contains("pub struct ProgressBar"));
    assert!(designer_file.conteudo.contains("pub struct TrackBar"));
    assert!(designer_file.conteudo.contains("pub struct SpinEdit"));
    assert!(
        designer_file
            .conteudo
            .contains("window.on_cbo_theme_selected")
    );
    assert!(
        designer_file
            .conteudo
            .contains("window.on_lst_items_current_item_changed")
    );
    assert!(
        designer_file
            .conteudo
            .contains("window.on_tb_volume_changed")
    );
}

#[test]
fn test_slint_generator_emits_containers_and_options() {
    let mut doc = Document::new("FormContainers", "Form");
    {
        let form = doc.node_mut("FormContainers").unwrap();
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
        form.set_name("FormContainers");
        form.set_text("Containers Form");
    }

    let mut pnl = Node::new("pnl_header", "Panel");
    pnl.set_name("pnl_header");
    pnl.set_rect(Rect::new(10.0, 10.0, 780.0, 60.0));
    let _ = doc.add_child("FormContainers", pnl);

    let mut btn_child = Node::new("btn_inside", "Button");
    btn_child.set_name("btn_inside");
    btn_child.set_text("Inside Panel");
    btn_child.set_rect(Rect::new(10.0, 10.0, 120.0, 32.0));
    let _ = doc.add_child("pnl_header", btn_child);

    let mut grp = Node::new("grp_prefs", "GroupBox");
    grp.set_name("grp_prefs");
    grp.set_text("User Preferences");
    grp.set_rect(Rect::new(10.0, 80.0, 380.0, 200.0));
    let _ = doc.add_child("FormContainers", grp);

    let mut rb_child = Node::new("rb_dark", "RadioButton");
    rb_child.set_name("rb_dark");
    rb_child.set_text("Use Dark Theme");
    rb_child.set_rect(Rect::new(10.0, 20.0, 150.0, 24.0));
    let _ = doc.add_child("grp_prefs", rb_child);

    let mut rb_stand = Node::new("rb_mode", "RadioButton");
    rb_stand.set_name("rb_mode");
    rb_stand.set_text("Expert Mode");
    rb_stand
        .props
        .insert("checked".to_string(), crawrad_ir::Value::Bool(true));
    rb_stand
        .events
        .insert("on_click".to_string(), "rb_mode_click".to_string());
    let _ = doc.add_child("FormContainers", rb_stand);

    let mut rg = Node::new("rg_priority", "RadioGroup");
    rg.set_name("rg_priority");
    rg.set_text("Task Priority");
    rg.props.insert(
        "items".to_string(),
        crawrad_ir::Value::List(vec![
            crawrad_ir::Value::Str("Low".to_string()),
            crawrad_ir::Value::Str("High".to_string()),
        ]),
    );
    rg.props
        .insert("item_index".to_string(), crawrad_ir::Value::Int(1));
    let _ = doc.add_child("FormContainers", rg);

    let generator = GeradorSlint;
    let files = generator
        .gerar(&doc, "my_app", &crawrad_registry::Registry::builtin())
        .expect("must generate containers successfully");

    let slint_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormContainers.designer.rs")
        .unwrap();

    assert!(slint_file.conteudo.contains("pnl_header := Rectangle"));
    assert!(slint_file.conteudo.contains("btn_inside := Button"));
    assert!(slint_file.conteudo.contains("grp_prefs := GroupBox"));
    assert!(slint_file.conteudo.contains("title: \"User Preferences\";"));
    assert!(slint_file.conteudo.contains("rb_dark := HorizontalLayout"));
    assert!(slint_file.conteudo.contains("rb_mode := HorizontalLayout"));
    assert!(slint_file.conteudo.contains("callback rb_mode_clicked();"));
    assert!(slint_file.conteudo.contains("rg_priority := GroupBox"));
    assert!(slint_file.conteudo.contains("title: \"Task Priority\";"));

    let designer_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormContainers.designer.rs")
        .unwrap();
    assert!(designer_file.conteudo.contains("pub pnl_header: Panel,"));
    assert!(designer_file.conteudo.contains("pub btn_inside: Button,"));
    assert!(designer_file.conteudo.contains("pub grp_prefs: GroupBox,"));
    assert!(designer_file.conteudo.contains("pub rb_dark: RadioButton,"));
    assert!(designer_file.conteudo.contains("pub rb_mode: RadioButton,"));
    assert!(
        designer_file
            .conteudo
            .contains("pub rg_priority: RadioGroup,")
    );
    assert!(designer_file.conteudo.contains("pub struct Panel"));
    assert!(designer_file.conteudo.contains("pub struct GroupBox"));
    assert!(designer_file.conteudo.contains("pub struct RadioButton"));
    assert!(designer_file.conteudo.contains("pub struct RadioGroup"));
    assert!(designer_file.conteudo.contains("window.on_rb_mode_clicked"));
}

#[test]
fn test_slint_generator_emits_page_control_and_tabs() {
    let mut doc = Document::new("FormTabs", "Form");
    {
        let form = doc.node_mut("FormTabs").unwrap();
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
        form.set_name("FormTabs");
        form.set_text("Tabs Form");
    }

    let mut pgc = Node::new("pgc_main", "PageControl");
    pgc.set_name("pgc_main");
    pgc.set_rect(Rect::new(10.0, 10.0, 600.0, 400.0));
    pgc.props
        .insert("active_page".to_string(), crawrad_ir::Value::Int(0));
    pgc.events
        .insert("on_change".to_string(), "pgc_main_change".to_string());
    let _ = doc.add_child("FormTabs", pgc);

    let mut tab1 = Node::new("tab_general", "TabSheet");
    tab1.set_name("tab_general");
    tab1.set_text("General");
    let _ = doc.add_child("pgc_main", tab1);

    let mut btn_save = Node::new("btn_save", "Button");
    btn_save.set_name("btn_save");
    btn_save.set_text("Save Settings");
    let _ = doc.add_child("tab_general", btn_save);

    let mut tab2 = Node::new("tab_advanced", "TabSheet");
    tab2.set_name("tab_advanced");
    tab2.set_text("Advanced");
    let _ = doc.add_child("pgc_main", tab2);

    let generator = GeradorSlint;
    let files = generator
        .gerar(&doc, "my_app", &crawrad_registry::Registry::builtin())
        .expect("must generate page control successfully");

    let slint_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormTabs.designer.rs")
        .unwrap();

    assert!(slint_file.conteudo.contains("pgc_main := Rectangle"));
    assert!(
        slint_file
            .conteudo
            .contains("callback pgc_main_tab_changed(int);")
    );
    assert!(slint_file.conteudo.contains("tab_general := Rectangle"));
    assert!(slint_file.conteudo.contains("btn_save := Button"));
    assert!(slint_file.conteudo.contains("tab_advanced := Rectangle"));

    let designer_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormTabs.designer.rs")
        .unwrap();
    assert!(
        designer_file
            .conteudo
            .contains("pub pgc_main: PageControl,")
    );
    assert!(
        designer_file
            .conteudo
            .contains("pub tab_general: TabSheet,")
    );
    assert!(
        designer_file
            .conteudo
            .contains("pub tab_advanced: TabSheet,")
    );
    assert!(designer_file.conteudo.contains("pub btn_save: Button,"));
    assert!(designer_file.conteudo.contains("pub struct PageControl"));
    assert!(designer_file.conteudo.contains("pub struct TabSheet"));
    assert!(
        designer_file
            .conteudo
            .contains("window.on_pgc_main_tab_changed")
    );
}

#[test]
fn test_slint_generator_emits_button_variants_and_link_label() {
    let mut doc = Document::new("FormButtons", "Form");
    {
        let form = doc.node_mut("FormButtons").unwrap();
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
        form.set_name("FormButtons");
        form.set_text("Buttons Form");
    }

    let mut sbtn = Node::new("sbtn_play", "SpeedButton");
    sbtn.set_name("sbtn_play");
    sbtn.set_text("Play");
    sbtn.set_rect(Rect::new(10.0, 10.0, 80.0, 32.0));
    sbtn.events
        .insert("on_click".to_string(), "sbtn_play_click".to_string());
    let _ = doc.add_child("FormButtons", sbtn);

    let mut bbtn = Node::new("bbtn_ok", "BitBtn");
    bbtn.set_name("bbtn_ok");
    bbtn.set_text("OK");
    bbtn.set_rect(Rect::new(100.0, 10.0, 96.0, 32.0));
    bbtn.events
        .insert("on_click".to_string(), "bbtn_ok_click".to_string());
    let _ = doc.add_child("FormButtons", bbtn);

    let mut lnk = Node::new("lnk_docs", "LinkLabel");
    lnk.set_name("lnk_docs");
    lnk.set_text("Documentation");
    lnk.set_rect(Rect::new(10.0, 60.0, 140.0, 24.0));
    lnk.events
        .insert("on_click".to_string(), "lnk_docs_click".to_string());
    let _ = doc.add_child("FormButtons", lnk);

    let generator = GeradorSlint;
    let files = generator
        .gerar(&doc, "my_app", &crawrad_registry::Registry::builtin())
        .expect("must generate button variants successfully");

    let slint_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormButtons.designer.rs")
        .unwrap();

    assert!(slint_file.conteudo.contains("sbtn_play := Button"));
    assert!(slint_file.conteudo.contains("text: \"Play\";"));
    assert!(
        slint_file
            .conteudo
            .contains("callback sbtn_play_clicked();")
    );
    assert!(slint_file.conteudo.contains("bbtn_ok := Button"));
    assert!(slint_file.conteudo.contains("text: \"OK\";"));
    assert!(slint_file.conteudo.contains("callback bbtn_ok_clicked();"));
    assert!(slint_file.conteudo.contains("lnk_docs := TouchArea"));
    assert!(slint_file.conteudo.contains("text: \"Documentation\";"));
    assert!(
        slint_file
            .conteudo
            .contains("color: Palette.accent-background;")
    );
    assert!(slint_file.conteudo.contains("callback lnk_docs_clicked();"));

    let designer_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormButtons.designer.rs")
        .unwrap();
    assert!(
        designer_file
            .conteudo
            .contains("pub sbtn_play: SpeedButton,")
    );
    assert!(designer_file.conteudo.contains("pub bbtn_ok: BitBtn,"));
    assert!(designer_file.conteudo.contains("pub lnk_docs: LinkLabel,"));
    assert!(designer_file.conteudo.contains("pub struct SpeedButton"));
    assert!(designer_file.conteudo.contains("pub struct BitBtn"));
    assert!(designer_file.conteudo.contains("pub struct LinkLabel"));
    assert!(
        designer_file
            .conteudo
            .contains("window.on_sbtn_play_clicked")
    );
    assert!(designer_file.conteudo.contains("window.on_bbtn_ok_clicked"));
    assert!(
        designer_file
            .conteudo
            .contains("window.on_lnk_docs_clicked")
    );
}

#[test]
fn test_slint_generator_emits_graphic_components() {
    let mut doc = Document::new("FormGraphics", "Form");
    {
        let form = doc.node_mut("FormGraphics").unwrap();
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
        form.set_name("FormGraphics");
        form.set_text("Graphics Form");
    }

    let mut img = Node::new("img_logo", "Image");
    img.set_name("img_logo");
    img.set_rect(Rect::new(10.0, 10.0, 120.0, 80.0));
    let _ = doc.add_child("FormGraphics", img);

    let mut shp = Node::new("shp_box", "Shape");
    shp.set_name("shp_box");
    shp.set_rect(Rect::new(140.0, 10.0, 100.0, 100.0));
    let _ = doc.add_child("FormGraphics", shp);

    let mut pbx = Node::new("pbx_canvas", "PaintBox");
    pbx.set_name("pbx_canvas");
    pbx.set_rect(Rect::new(10.0, 120.0, 200.0, 150.0));
    let _ = doc.add_child("FormGraphics", pbx);

    let mut bvl = Node::new("bvl_separator", "Bevel");
    bvl.set_name("bvl_separator");
    bvl.set_rect(Rect::new(10.0, 280.0, 300.0, 4.0));
    let _ = doc.add_child("FormGraphics", bvl);

    let generator = GeradorSlint;
    let files = generator
        .gerar(&doc, "my_app", &crawrad_registry::Registry::builtin())
        .expect("must generate graphic components successfully");

    let slint_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormGraphics.designer.rs")
        .unwrap();

    assert!(slint_file.conteudo.contains("img_logo := Rectangle"));
    assert!(slint_file.conteudo.contains("image-fit: contain;"));
    assert!(slint_file.conteudo.contains("shp_box := Rectangle"));
    assert!(
        slint_file
            .conteudo
            .contains("border-color: Palette.foreground;")
    );
    assert!(slint_file.conteudo.contains("pbx_canvas := Rectangle"));
    assert!(slint_file.conteudo.contains("bvl_separator := Rectangle"));
    assert!(
        slint_file
            .conteudo
            .contains("border-color: Palette.border;")
    );

    let designer_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormGraphics.designer.rs")
        .unwrap();
    assert!(designer_file.conteudo.contains("pub img_logo: Image,"));
    assert!(designer_file.conteudo.contains("pub shp_box: Shape,"));
    assert!(designer_file.conteudo.contains("pub pbx_canvas: PaintBox,"));
    assert!(designer_file.conteudo.contains("pub bvl_separator: Bevel,"));
    assert!(designer_file.conteudo.contains("pub struct Image"));
    assert!(designer_file.conteudo.contains("pub struct Shape"));
    assert!(designer_file.conteudo.contains("pub struct PaintBox"));
    assert!(designer_file.conteudo.contains("pub struct Bevel"));
}

#[test]
fn test_slint_generator_emits_timer_and_dialogs() {
    let mut doc = Document::new("FormSystem", "Form");
    {
        let form = doc.node_mut("FormSystem").unwrap();
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
        form.set_name("FormSystem");
        form.set_text("System Components");
    }

    let mut tmr = Node::new("tmr_tick", "Timer");
    tmr.set_name("tmr_tick");
    tmr.props
        .insert("interval".to_string(), crawrad_ir::Value::Int(500));
    tmr.events
        .insert("on_timer".to_string(), "tmr_tick_timer".to_string());
    let _ = doc.add_child("FormSystem", tmr);

    let mut dlg_open = Node::new("dlg_open", "OpenDialog");
    dlg_open.set_name("dlg_open");
    let _ = doc.add_child("FormSystem", dlg_open);

    let mut dlg_save = Node::new("dlg_save", "SaveDialog");
    dlg_save.set_name("dlg_save");
    let _ = doc.add_child("FormSystem", dlg_save);

    let mut dlg_msg = Node::new("dlg_msg", "MessageDialog");
    dlg_msg.set_name("dlg_msg");
    let _ = doc.add_child("FormSystem", dlg_msg);

    let generator = GeradorSlint;
    let files = generator
        .gerar(&doc, "my_app", &crawrad_registry::Registry::builtin())
        .expect("must generate timer and dialogs successfully");

    let designer_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormSystem.designer.rs")
        .unwrap();
    assert!(designer_file.conteudo.contains("pub tmr_tick: Timer,"));
    assert!(designer_file.conteudo.contains("pub dlg_open: OpenDialog,"));
    assert!(designer_file.conteudo.contains("pub dlg_save: SaveDialog,"));
    assert!(
        designer_file
            .conteudo
            .contains("pub dlg_msg: MessageDialog,")
    );
    assert!(designer_file.conteudo.contains("pub struct Timer"));
    assert!(designer_file.conteudo.contains("pub struct OpenDialog"));
    assert!(designer_file.conteudo.contains("pub struct SaveDialog"));
    assert!(designer_file.conteudo.contains("pub struct MessageDialog"));
    assert!(designer_file.conteudo.contains("f.form.tmr_tick_timer();"));
    assert!(
        designer_file
            .conteudo
            .contains("use crawrad_runtime_slint::*;")
    );
    assert!(
        designer_file
            .conteudo
            .contains("crawrad_runtime_slint::show_open_dialog(&self.file_name, &self.filter)")
    );
    assert!(
        designer_file
            .conteudo
            .contains("crawrad_runtime_slint::show_save_dialog(&self.file_name, &self.filter)")
    );
    assert!(
        designer_file
            .conteudo
            .contains("crawrad_runtime_slint::show_message_dialog(&self.message, \"\")")
    );
    assert!(
        designer_file
            .conteudo
            .contains("pub state: crawrad_runtime_slint::TimerState,")
    );
    assert!(
        designer_file
            .conteudo
            .contains("let initial_window_state = FormWindowState::Normal;")
    );
    assert!(
        designer_file
            .conteudo
            .contains("FormWindowState::Maximized => window.window().set_maximized(true),")
    );
}

#[test]
fn test_slint_window_state_application() {
    use crawrad_ir::Value;

    let reg = crawrad_registry::Registry::builtin();
    let generator = crate::targets::slint::GeradorSlint;

    for (prop_val, expected_ident) in [
        ("wsMaximized", "Maximized"),
        ("wsMinimized", "Minimized"),
        ("wsFullScreen", "FullScreen"),
        ("wsNormal", "Normal"),
    ] {
        let mut doc = valid_form_doc();
        {
            let root = doc.node_mut("Form1").unwrap();
            root.props.insert(
                "window_state".to_string(),
                Value::Enum(prop_val.to_string()),
            );
        }
        let files = generator
            .generate_with_bases(&doc, "demo", &reg, &[], false)
            .expect("generate_with_bases");
        let designer = files
            .iter()
            .find(|f| f.caminho.display().to_string().ends_with("designer.rs"))
            .expect("designer.rs");
        let expected_line =
            format!("let initial_window_state = FormWindowState::{expected_ident};");
        assert!(
            designer.conteudo.contains(&expected_line),
            "Expected '{expected_line}' for window_state = {prop_val}, got:\n{}",
            designer.conteudo
        );
        assert!(
            designer
                .conteudo
                .contains("FormWindowState::Maximized => window.window().set_maximized(true),")
        );
    }
}

#[test]
fn a_form_with_no_border_has_no_frame() {
    let reg = crawrad_registry::Registry::builtin();
    let designer = |doc: &crawrad_ir::Document| {
        crate::targets::slint::GeradorSlint
            .generate_with_bases(doc, "demo", &reg, &[], false)
            .expect("generates")
            .into_iter()
            .find(|f| f.caminho.display().to_string().ends_with("designer.rs"))
            .expect("designer.rs")
            .conteudo
    };
    let mut doc = valid_form_doc();
    assert!(!designer(&doc).contains("no-frame"));
    doc.node_mut("Form1").unwrap().props.insert(
        "border_style".to_string(),
        crawrad_ir::Value::Enum("bsNone".to_string()),
    );
    assert!(designer(&doc).contains("    no-frame: true;\n"));
}

#[test]
fn test_slint_target_manifest_and_dependencies() {
    use crate::AlvoGerador;
    use crate::dependencies::{dependencias_do_projeto, gerar_cargo_toml};

    // 1. Unified dependencies check: Slint gets slint and not makepad-widgets
    let deps = dependencias_do_projeto(AlvoGerador::Slint, true, false);
    assert!(
        deps.iter().any(|d| d.nome() == "slint"),
        "Slint project must have 'slint' dependency"
    );
    assert!(
        !deps.iter().any(|d| d.nome() == "makepad-widgets"),
        "Slint project must NOT have 'makepad-widgets' dependency"
    );

    // 2. Cargo.toml generation check: includes slint, excludes makepad-widgets and eframe
    let toml = gerar_cargo_toml("slint_sample_app", AlvoGerador::Slint, true, false, &[]);
    assert!(
        toml.contains("slint = \"=1.9.2\""),
        "Generated Cargo.toml must contain slint = \"=1.9.2\" dependency:\n{toml}"
    );
    assert!(
        !toml.contains("makepad-widgets"),
        "Generated Cargo.toml must NOT contain makepad-widgets:\n{toml}"
    );
    assert!(
        !toml.contains("eframe"),
        "Generated Cargo.toml must NOT contain eframe:\n{toml}"
    );
}

#[test]
fn slint_version_is_mechanically_consistent_across_all_sources() {
    use crate::AlvoGerador;
    use crate::dependencies::{Dependencia, dependencias_do_projeto};

    // 1. Version pinned for the compiler proof in crawrad-codegen/Cargo.toml
    let codegen_manifest = include_str!("../../../Cargo.toml");
    let proof_version_line = codegen_manifest
        .lines()
        .find(|l| l.contains("slint-interpreter") && l.contains("version"))
        .expect("slint-interpreter dependency line in Cargo.toml");
    let proof_version = proof_version_line
        .split("version = \"")
        .nth(1)
        .and_then(|s| s.split('"').next())
        .expect("extracted slint-interpreter version");

    // 2. Version emitted into generated projects by dependencies.rs
    let deps = dependencias_do_projeto(AlvoGerador::Slint, true, false);
    let slint_dep = deps
        .iter()
        .find(|d| d.nome() == "slint")
        .expect("slint dependency in dependencias_do_projeto");
    let product_version = match slint_dep {
        Dependencia::Registro { versao, .. } => versao.as_str(),
        _ => panic!("slint dependency must be Dependencia::Registro"),
    };

    // 3. Version registered in crawrad-project/src/workspace.rs
    let workspace_rs = include_str!("../../../../crawrad-project/src/workspace.rs");
    let workspace_arm = workspace_rs
        .lines()
        .find(|l| l.contains("AlvoGerador::Slint") && l.contains("slint@"))
        .expect("Slint arm in workspace.rs");
    let workspace_version = workspace_arm
        .split("slint@")
        .nth(1)
        .and_then(|s| s.split('"').next())
        .expect("extracted slint version in workspace.rs");

    assert_eq!(
        proof_version, "=1.9.2",
        "Proof version in crawrad-codegen/Cargo.toml must be =1.9.2"
    );
    assert_eq!(
        product_version, "=1.9.2",
        "Product dependency version in dependencies.rs must be =1.9.2"
    );
    assert_eq!(
        workspace_version, "=1.9.2",
        "Workspace registration version in workspace.rs must be =1.9.2"
    );
    assert_eq!(
        proof_version, product_version,
        "Proof version and product version in dependencies.rs must be identical"
    );
    assert_eq!(
        product_version, workspace_version,
        "Product version in dependencies.rs and workspace.rs must be identical"
    );
}

#[test]
fn test_slint_slice1_components() {
    use crawrad_ir::Value;

    let mut doc = Document::new("FormSlice1", "Form");
    {
        let form = doc.node_mut("FormSlice1").unwrap();
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
        form.set_name("FormSlice1");
        form.set_text("Slice 1 Form");
    }

    // 1. Badge
    let mut badge = Node::new("bdg_count", "Badge");
    badge.set_name("bdg_count");
    badge.set_rect(Rect::new(10.0, 20.0, 56.0, 20.0));
    badge.set_text("New");
    badge.props.insert("count".to_string(), Value::Int(5));
    badge.props.insert("max_count".to_string(), Value::Int(99));
    badge
        .props
        .insert("kind".to_string(), Value::Str("bkPrimary".to_string()));
    badge
        .props
        .insert("outline".to_string(), Value::Bool(false));
    badge
        .events
        .insert("on_click".to_string(), "bdg_click".to_string());
    let _ = doc.add_child("FormSlice1", badge);

    // 2. Chips
    let mut chips = Node::new("chp_tags", "Chips");
    chips.set_name("chp_tags");
    chips.set_rect(Rect::new(10.0, 50.0, 220.0, 56.0));
    chips.props.insert(
        "items".to_string(),
        Value::List(vec![
            Value::Str("Rust".to_string()),
            Value::Str("egui".to_string()),
            Value::Str("Makepad".to_string()),
        ]),
    );
    chips.props.insert("item_index".to_string(), Value::Int(1));
    chips
        .props
        .insert("removable".to_string(), Value::Bool(true));
    chips
        .events
        .insert("on_click".to_string(), "chp_click".to_string());
    chips
        .events
        .insert("on_change".to_string(), "chp_change".to_string());
    let _ = doc.add_child("FormSlice1", chips);

    // 3. Breadcrumb
    let mut breadcrumb = Node::new("brc_path", "Breadcrumb");
    breadcrumb.set_name("brc_path");
    breadcrumb.set_rect(Rect::new(10.0, 120.0, 260.0, 24.0));
    breadcrumb.props.insert(
        "items".to_string(),
        Value::List(vec![
            Value::Str("Home".to_string()),
            Value::Str("Projects".to_string()),
            Value::Str("CrawRAD".to_string()),
        ]),
    );
    breadcrumb
        .props
        .insert("separator".to_string(), Value::Str("›".to_string()));
    breadcrumb
        .props
        .insert("item_index".to_string(), Value::Int(2));
    breadcrumb.props.insert(
        "segment_color".to_string(),
        Value::Color(crawrad_ir::Color::rgb(0x45, 0x46, 0x4B)),
    );
    breadcrumb.props.insert(
        "current_color".to_string(),
        Value::Color(crawrad_ir::Color::rgb(0xE0, 0x61, 0x2B)),
    );
    breadcrumb
        .events
        .insert("on_click".to_string(), "brc_click".to_string());
    let _ = doc.add_child("FormSlice1", breadcrumb);

    // 4. Pagination
    let mut pagination = Node::new("pag_nav", "Pagination");
    pagination.set_name("pag_nav");
    pagination.set_rect(Rect::new(10.0, 160.0, 280.0, 28.0));
    pagination
        .props
        .insert("page_count".to_string(), Value::Int(5));
    pagination
        .props
        .insert("page_index".to_string(), Value::Int(2));
    pagination
        .props
        .insert("max_buttons".to_string(), Value::Int(5));
    pagination
        .props
        .insert("show_arrows".to_string(), Value::Bool(true));
    pagination
        .events
        .insert("on_change".to_string(), "pag_change".to_string());
    let _ = doc.add_child("FormSlice1", pagination);

    let generator = GeradorSlint;
    let files = generator
        .gerar(&doc, "slice1_app", &crawrad_registry::Registry::builtin())
        .expect("must generate slice 1 successfully");

    let slint_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormSlice1.designer.rs")
        .unwrap();
    let sc = &slint_file.conteudo;

    // === Assertions for Badge ===
    assert!(
        sc.contains("bdg_count := Rectangle {"),
        "Badge element missing"
    );
    assert!(sc.contains("x: 10.0px;"), "Badge x missing");
    assert!(sc.contains("y: 20.0px;"), "Badge y missing");
    assert!(sc.contains("width: 56.0px;"), "Badge width missing");
    assert!(sc.contains("height: 20.0px;"), "Badge height missing");
    assert!(
        sc.contains("border-radius: 10.0px;"),
        "Badge border-radius missing"
    );
    assert!(
        sc.contains("background: #cc3838;"),
        "Badge background missing"
    );
    assert!(
        sc.contains("border-color: #cc3838;"),
        "Badge border-color missing"
    );
    assert!(
        sc.contains("border-width: 1px;"),
        "Badge border-width missing"
    );
    assert!(sc.contains("visible: true;"), "Badge visible missing");
    assert!(
        sc.contains("text: \"5\";"),
        "Badge effective count text missing"
    );
    assert!(sc.contains("color: #f2f2fa;"), "Badge text color missing");
    assert!(
        sc.contains("clicked => { root.bdg_count_clicked(); }"),
        "Badge click wiring missing"
    );
    assert!(
        sc.contains("callback bdg_count_clicked();"),
        "Badge callback declaration missing"
    );

    // === Assertions for Chips ===
    assert!(
        sc.contains("chp_tags := HorizontalLayout {"),
        "Chips element missing"
    );
    assert!(sc.contains("x: 10.0px;"), "Chips x missing");
    assert!(sc.contains("y: 50.0px;"), "Chips y missing");
    assert!(sc.contains("width: 220.0px;"), "Chips width missing");
    assert!(sc.contains("height: 56.0px;"), "Chips height missing");
    assert!(sc.contains("spacing: 6px;"), "Chips spacing missing");
    assert!(sc.contains("visible: true;"), "Chips visible missing");
    assert!(sc.contains("enabled: true;"), "Chips enabled missing");
    assert!(
        sc.contains(
            "in-out property <[string]> chp_tags_items: [\"Rust\", \"egui\", \"Makepad\"];"
        ),
        "Chips items root property missing"
    );
    assert!(
        sc.contains("for item[index] in root.chp_tags_items: Rectangle {"),
        "Chips repeater missing"
    );
    assert!(
        sc.contains("border-radius: 12px;"),
        "Chips border-radius missing"
    );
    assert!(
        sc.contains("in-out property <int> chp_tags_item_index: 1;"),
        "Chips item_index root property missing"
    );
    assert!(
        sc.contains(
            "background: index == root.chp_tags_item_index ? Palette.accent-background : Palette.border;"
        ),
        "Chips background binding missing"
    );
    assert!(
        sc.contains("border-width: 1px;"),
        "Chips border-width missing"
    );
    assert!(
        sc.contains("border-color: Palette.border;"),
        "Chips border-color missing"
    );
    assert!(
        sc.contains(
            "color: index == root.chp_tags_item_index ? Palette.alternate-background : Palette.foreground;"
        ),
        "Chips text color binding missing"
    );
    assert!(sc.contains("text: \"×\";"), "Chips removable cross missing");
    assert!(
        sc.contains("clicked => { root.chp_tags_selected(index); }"),
        "Chips click wiring missing"
    );
    assert!(
        sc.contains("callback chp_tags_selected(int);"),
        "Chips selected callback declaration missing"
    );
    assert!(
        sc.contains("callback chp_tags_removed(int);"),
        "Chips removed callback declaration missing"
    );

    // === Assertions for Breadcrumb ===
    assert!(
        sc.contains("brc_path := HorizontalLayout {"),
        "Breadcrumb element missing"
    );
    assert!(sc.contains("x: 10.0px;"), "Breadcrumb x missing");
    assert!(sc.contains("y: 120.0px;"), "Breadcrumb y missing");
    assert!(sc.contains("width: 260.0px;"), "Breadcrumb width missing");
    assert!(sc.contains("height: 24.0px;"), "Breadcrumb height missing");
    assert!(
        sc.contains("for item[index] in [\"Home\", \"Projects\", \"CrawRAD\"]: HorizontalLayout {"),
        "Breadcrumb repeater missing"
    );
    assert!(
        sc.contains("in-out property <int> brc_path_item_index: 2;"),
        "Breadcrumb item_index root property missing"
    );
    assert!(
        // Both colours here come from the FORM, not from the generator: the
        // scenario sets segment_color, and current_color keeps its semantic
        // default. A colour the user picked must reach the markup verbatim --
        // only the generator's own structural colours became Palette tokens.
        sc.contains("color: index == root.brc_path_item_index ? #E0612B : #45464B;"),
        "Breadcrumb current color binding missing"
    );
    assert!(
        sc.contains("clicked => { root.brc_path_clicked(index); }"),
        "Breadcrumb click wiring missing"
    );
    assert!(
        sc.contains("if index < 2: Text {"),
        "Breadcrumb separator condition missing"
    );
    assert!(
        sc.contains("text: \"›\";"),
        "Breadcrumb separator char missing"
    );
    assert!(
        sc.contains("callback brc_path_clicked(int);"),
        "Breadcrumb callback declaration missing"
    );

    // === Assertions for Pagination ===
    assert!(
        sc.contains("pag_nav := HorizontalLayout {"),
        "Pagination element missing"
    );
    assert!(sc.contains("x: 10.0px;"), "Pagination x missing");
    assert!(sc.contains("y: 160.0px;"), "Pagination y missing");
    assert!(sc.contains("width: 280.0px;"), "Pagination width missing");
    assert!(sc.contains("height: 28.0px;"), "Pagination height missing");
    assert!(
        sc.contains("in-out property <int> pag_nav_page_index: 2;"),
        "Pagination page_index root property missing"
    );
    assert!(
        sc.contains("Text { text: \"‹\";"),
        "Pagination prev arrow missing"
    );
    assert!(
        sc.contains(
            "clicked => { root.pag_nav_page_changed(max(root.pag_nav_page_index - 1, 0)); }"
        ),
        "Pagination prev wiring missing"
    );
    assert!(
        sc.contains("Text { text: \"3\"; color: root.pag_nav_page_index == 2 ? Palette.alternate-background : Palette.foreground;"),
        "Pagination active page button missing"
    );
    assert!(
        sc.contains("Text { text: \"1\"; color: root.pag_nav_page_index == 0 ? Palette.alternate-background : Palette.foreground;"),
        "Pagination inactive page button missing"
    );
    assert!(
        sc.contains("Text { text: \"›\";"),
        "Pagination next arrow missing"
    );
    assert!(
        sc.contains(
            "clicked => { root.pag_nav_page_changed(min(root.pag_nav_page_index + 1, 4)); }"
        ),
        "Pagination next wiring missing"
    );
    assert!(
        sc.contains("callback pag_nav_page_changed(int);"),
        "Pagination callback declaration missing"
    );

    let designer_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormSlice1.designer.rs")
        .unwrap();
    let dc = &designer_file.conteudo;

    // Designer struct and field checks
    assert!(
        dc.contains("pub bdg_count: Badge,"),
        "Badge field missing in designer struct"
    );
    assert!(
        dc.contains("pub chp_tags: Chips,"),
        "Chips field missing in designer struct"
    );
    assert!(
        dc.contains("pub brc_path: Breadcrumb,"),
        "Breadcrumb field missing in designer struct"
    );
    assert!(
        dc.contains("pub pag_nav: Pagination,"),
        "Pagination field missing in designer struct"
    );
    assert!(
        dc.contains("pub struct Badge"),
        "Badge struct definition missing"
    );
    assert!(
        dc.contains("pub struct Chips"),
        "Chips struct definition missing"
    );
    assert!(
        dc.contains("pub struct Breadcrumb"),
        "Breadcrumb struct definition missing"
    );
    assert!(
        dc.contains("pub struct Pagination"),
        "Pagination struct definition missing"
    );

    // Action wiring in designer
    assert!(
        dc.contains("window.on_bdg_count_clicked"),
        "Badge on_click wiring missing"
    );
    assert!(
        dc.contains("f.form.bdg_click();"),
        "Badge action invocation missing"
    );
    assert!(
        dc.contains("window.on_chp_tags_selected"),
        "Chips on_selected wiring missing"
    );
    assert!(
        dc.contains("f.form.chp_click();"),
        "Chips on_click invocation missing"
    );
    assert!(
        dc.contains("f.form.chp_change();"),
        "Chips on_change invocation missing"
    );
    assert!(
        dc.contains("window.on_chp_tags_removed"),
        "Chips on_removed wiring missing"
    );
    assert!(
        dc.contains("window.on_brc_path_clicked"),
        "Breadcrumb on_click wiring missing"
    );
    assert!(
        dc.contains("f.form.brc_click();"),
        "Breadcrumb action invocation missing"
    );
    assert!(
        dc.contains("window.on_pag_nav_page_changed"),
        "Pagination on_change wiring missing"
    );
    assert!(
        dc.contains("f.form.pag_change();"),
        "Pagination action invocation missing"
    );
}

#[test]
fn test_slint_slice2_components() {
    use crawrad_ir::Value;

    let mut doc = Document::new("FormSlice2", "Form");
    {
        let form = doc.node_mut("FormSlice2").unwrap();
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
        form.set_name("FormSlice2");
        form.set_text("Slice 2 Form");
    }

    // 1. ScrollBar
    let mut sb = Node::new("sb_pos", "ScrollBar");
    sb.set_name("sb_pos");
    sb.set_rect(Rect::new(10.0, 20.0, 120.0, 16.0));
    sb.props.insert("min".to_string(), Value::Float(0.0));
    sb.props.insert("max".to_string(), Value::Float(100.0));
    sb.props.insert("position".to_string(), Value::Float(25.0));
    sb.events
        .insert("on_change".to_string(), "sb_change".to_string());
    sb.events
        .insert("on_scroll".to_string(), "sb_scroll".to_string());
    let _ = doc.add_child("FormSlice2", sb);

    // 2. ScrollBox
    let mut sbx = Node::new("sbx_view", "ScrollBox");
    sbx.set_name("sbx_view");
    sbx.set_rect(Rect::new(10.0, 50.0, 200.0, 150.0));
    sbx.props.insert("border_width".to_string(), Value::Int(2));
    let _ = doc.add_child("FormSlice2", sbx);

    // 3. Splitter
    let mut spl = Node::new("spl_pane", "Splitter");
    spl.set_name("spl_pane");
    spl.set_rect(Rect::new(10.0, 210.0, 5.0, 100.0));
    spl.events
        .insert("on_moved".to_string(), "spl_moved".to_string());
    let _ = doc.add_child("FormSlice2", spl);

    // 4. Drawer
    let mut drw = Node::new("drw_menu", "Drawer");
    drw.set_name("drw_menu");
    drw.set_rect(Rect::new(0.0, 0.0, 240.0, 320.0));
    drw.set_text("Navigation");
    drw.props.insert("opened".to_string(), Value::Bool(true));
    drw.props
        .insert("show_header".to_string(), Value::Bool(true));
    drw.events
        .insert("on_close".to_string(), "drw_close".to_string());
    let _ = doc.add_child("FormSlice2", drw);

    let generator = GeradorSlint;
    let files = generator
        .gerar(&doc, "slice2_app", &crawrad_registry::Registry::builtin())
        .expect("must generate slice 2 successfully");

    let slint_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormSlice2.designer.rs")
        .unwrap();
    let sc = &slint_file.conteudo;

    // === Assertions for ScrollBar ===
    assert!(
        sc.contains("sb_pos := Slider {"),
        "ScrollBar element missing"
    );
    assert!(sc.contains("x: 10.0px;"), "ScrollBar x missing");
    assert!(sc.contains("y: 20.0px;"), "ScrollBar y missing");
    assert!(sc.contains("width: 120.0px;"), "ScrollBar width missing");
    assert!(sc.contains("height: 16.0px;"), "ScrollBar height missing");
    assert!(sc.contains("minimum: 0.0;"), "ScrollBar minimum missing");
    assert!(sc.contains("maximum: 100.0;"), "ScrollBar maximum missing");
    assert!(sc.contains("value: 25.0;"), "ScrollBar value missing");
    assert!(
        sc.contains("changed(val) => { root.sb_pos_changed(val); }"),
        "ScrollBar change wiring missing"
    );
    assert!(
        sc.contains("callback sb_pos_changed(float);"),
        "ScrollBar callback declaration missing"
    );

    // === Assertions for ScrollBox ===
    assert!(
        sc.contains("sbx_view := Rectangle {"),
        "ScrollBox element missing"
    );
    assert!(sc.contains("x: 10.0px;"), "ScrollBox x missing");
    assert!(sc.contains("y: 50.0px;"), "ScrollBox y missing");
    assert!(sc.contains("width: 200.0px;"), "ScrollBox width missing");
    assert!(sc.contains("height: 150.0px;"), "ScrollBox height missing");
    assert!(
        sc.contains("background: Palette.alternate-background;"),
        "ScrollBox background missing"
    );
    assert!(
        sc.contains("border-width: 2px;"),
        "ScrollBox border-width missing"
    );
    assert!(
        sc.contains("border-color: Palette.border;"),
        "ScrollBox border-color missing"
    );
    assert!(sc.contains("clip: true;"), "ScrollBox clip missing");

    // === Assertions for Splitter ===
    assert!(
        sc.contains("spl_pane := Rectangle {"),
        "Splitter element missing"
    );
    assert!(sc.contains("x: 10.0px;"), "Splitter x missing");
    assert!(sc.contains("y: 210.0px;"), "Splitter y missing");
    assert!(sc.contains("width: 5.0px;"), "Splitter width missing");
    assert!(sc.contains("height: 100.0px;"), "Splitter height missing");
    assert!(
        sc.contains("background: Palette.alternate-background;"),
        "Splitter background missing"
    );
    assert!(
        sc.contains("enabled: root.spl_pane_enabled;"),
        "Splitter TouchArea enabled binding missing"
    );
    assert!(
        sc.contains("mouse-cursor: root.spl_pane_enabled ? col-resize : default;"),
        "Splitter mouse-cursor missing"
    );
    assert!(
        sc.contains("moved => { root.spl_pane_moved(); }"),
        "Splitter moved wiring missing"
    );
    assert!(
        sc.contains("callback spl_pane_moved();"),
        "Splitter callback declaration missing"
    );

    // === Assertions for Drawer ===
    assert!(
        sc.contains("drw_menu := Rectangle {"),
        "Drawer element missing"
    );
    assert!(sc.contains("x: 0.0px;"), "Drawer x missing");
    assert!(sc.contains("y: 0.0px;"), "Drawer y missing");
    assert!(sc.contains("width: 240.0px;"), "Drawer width missing");
    assert!(sc.contains("height: 320.0px;"), "Drawer height missing");
    assert!(
        sc.contains("background: Palette.alternate-background;"),
        "Drawer background missing"
    );
    assert!(
        sc.contains("border-color: Palette.border;"),
        "Drawer border-color missing"
    );
    // The Drawer's visibility is COMPOSED centrally from its two catalogue
    // `runtime_state` booleans: `visible` AND `opened`. Neither may be baked as
    // a design-time literal (#128).
    assert!(
        sc.contains("in-out property <bool> drw_menu_opened: true;"),
        "Drawer opened root property missing"
    );
    assert!(
        sc.contains("visible: root.drw_menu_visible && root.drw_menu_opened;"),
        "Drawer must AND the shared visible state with live root opened state"
    );
    assert!(sc.contains("height: 32px;"), "Drawer header height missing");
    assert!(sc.contains("text: \"Navigation\";"), "Drawer title missing");
    assert!(
        sc.contains("text: \"×\";"),
        "Drawer close button glyph missing"
    );
    assert!(
        sc.contains("clicked => { root.drw_menu_close_clicked(); }"),
        "Drawer close click wiring missing"
    );
    assert!(
        sc.contains("callback drw_menu_close_clicked();"),
        "Drawer callback declaration missing"
    );

    let designer_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormSlice2.designer.rs")
        .unwrap();
    let dc = &designer_file.conteudo;

    // Designer struct and field checks
    assert!(
        dc.contains("pub sb_pos: ScrollBar,"),
        "ScrollBar field missing in designer struct"
    );
    assert!(
        dc.contains("pub sbx_view: ScrollBox,"),
        "ScrollBox field missing in designer struct"
    );
    assert!(
        dc.contains("pub spl_pane: Splitter,"),
        "Splitter field missing in designer struct"
    );
    assert!(
        dc.contains("pub drw_menu: Drawer,"),
        "Drawer field missing in designer struct"
    );
    assert!(
        dc.contains("pub struct ScrollBar"),
        "ScrollBar struct definition missing"
    );
    assert!(
        dc.contains("pub struct ScrollBox"),
        "ScrollBox struct definition missing"
    );
    assert!(
        dc.contains("pub struct Splitter"),
        "Splitter struct definition missing"
    );
    assert!(
        dc.contains("pub struct Drawer"),
        "Drawer struct definition missing"
    );

    // Action wiring in designer
    assert!(
        dc.contains("window.on_sb_pos_changed"),
        "ScrollBar on_changed wiring missing"
    );
    assert!(
        dc.contains("f.form.sb_change();"),
        "ScrollBar on_change action missing"
    );
    assert!(
        dc.contains("f.form.sb_scroll();"),
        "ScrollBar on_scroll action missing"
    );
    assert!(
        dc.contains("window.on_spl_pane_moved"),
        "Splitter on_moved wiring missing"
    );
    assert!(
        dc.contains("f.form.spl_moved();"),
        "Splitter on_moved action missing"
    );
    assert!(
        dc.contains("window.on_drw_menu_close_clicked"),
        "Drawer on_close wiring missing"
    );
    assert!(
        dc.contains("f.form.drw_close();"),
        "Drawer on_close action missing"
    );
    assert!(
        dc.contains("f.form.drw_menu.opened = false;"),
        "Drawer state close missing"
    );
}

#[test]
fn test_slint_slice3_components() {
    use crawrad_ir::Value;

    let mut doc = Document::new("FormSlice3", "Form");
    {
        let form = doc.node_mut("FormSlice3").unwrap();
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
        form.set_name("FormSlice3");
        form.set_text("Slice 3 Form");
    }

    // 1. ToolBar
    let mut tbr = Node::new("tbr_actions", "ToolBar");
    tbr.set_name("tbr_actions");
    tbr.set_rect(Rect::new(0.0, 0.0, 800.0, 32.0));
    tbr.props.insert("flat".to_string(), Value::Bool(true));
    let _ = doc.add_child("FormSlice3", tbr);

    // 2. Card
    let mut crd = Node::new("crd_box", "Card");
    crd.set_name("crd_box");
    crd.set_rect(Rect::new(10.0, 40.0, 220.0, 140.0));
    crd.set_text("Card Title");
    crd.props.insert(
        "subtitle".to_string(),
        Value::Str("Card Subtitle".to_string()),
    );
    crd.props.insert("corner_radius".to_string(), Value::Int(8));
    crd.props
        .insert("show_header".to_string(), Value::Bool(true));
    crd.events
        .insert("on_click".to_string(), "crd_click".to_string());
    let _ = doc.add_child("FormSlice3", crd);

    // 3. CategoryPanel
    let mut cat = Node::new("cat_group", "CategoryPanel");
    cat.set_name("cat_group");
    cat.set_rect(Rect::new(10.0, 190.0, 200.0, 160.0));
    cat.set_text("General");
    cat.props
        .insert("collapsed".to_string(), Value::Bool(false));
    cat.events
        .insert("on_collapsed".to_string(), "cat_collapse".to_string());
    cat.events
        .insert("on_expanded".to_string(), "cat_expand".to_string());
    let _ = doc.add_child("FormSlice3", cat);

    // 4. StatusBar
    let mut stb = Node::new("stb_foot", "StatusBar");
    stb.set_name("stb_foot");
    stb.set_rect(Rect::new(0.0, 580.0, 780.0, 20.0));
    stb.props
        .insert("simple_text".to_string(), Value::Str("Ready".to_string()));
    stb.events
        .insert("on_click".to_string(), "stb_click".to_string());
    let _ = doc.add_child("FormSlice3", stb);

    // 5. MainMenu and MenuItem child
    let mut mnu = Node::new("mnu_main", "MainMenu");
    mnu.set_name("mnu_main");
    mnu.props
        .insert("images".to_string(), Value::Str("iml_icons".to_string()));
    let mut mni = Node::new("mni_file", "MenuItem");
    mni.set_name("mni_file");
    mni.set_text("File");
    mni.events
        .insert("on_click".to_string(), "file_click".to_string());
    let _ = doc.add_child("FormSlice3", mnu);
    let _ = doc.add_child("mnu_main", mni);

    // 6. PopupMenu
    let mut pop = Node::new("pop_ctx", "PopupMenu");
    pop.set_name("pop_ctx");
    pop.props
        .insert("images".to_string(), Value::Str("iml_icons".to_string()));
    let _ = doc.add_child("FormSlice3", pop);

    let generator = GeradorSlint;
    let files = generator
        .gerar(&doc, "slice3_app", &crawrad_registry::Registry::builtin())
        .expect("must generate slice 3 successfully");

    let slint_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormSlice3.designer.rs")
        .unwrap();
    let sc = &slint_file.conteudo;

    // === Assertions for ToolBar ===
    assert!(
        sc.contains("tbr_actions := Rectangle {\n            visible: root.tbr_actions_visible;\n            opacity: root.tbr_actions_enabled ? 1.0 : 0.45;\n            x: 0.0px; y: 0.0px;\n            width: 800.0px;\n            height: 32.0px;"),
        "ToolBar geometry with width 800.0px missing or incorrect"
    );
    assert!(
        sc.contains("tbr_actions := Rectangle {"),
        "ToolBar element missing"
    );
    assert!(sc.contains("x: 0.0px;"), "ToolBar x missing");
    assert!(sc.contains("y: 0.0px;"), "ToolBar y missing");
    assert!(sc.contains("width: 800.0px;"), "ToolBar width missing");
    assert!(sc.contains("height: 32.0px;"), "ToolBar height missing");
    assert!(
        sc.contains("background: Palette.alternate-background;"),
        "ToolBar background missing"
    );
    assert!(
        sc.contains("border-width: 1px;"),
        "ToolBar border-width missing"
    );
    assert!(
        sc.contains("border-color: Palette.border;"),
        "ToolBar border-color missing"
    );

    // === Assertions for Card ===
    assert!(
        sc.contains("crd_box := Rectangle {"),
        "Card element missing"
    );
    assert!(sc.contains("x: 10.0px;"), "Card x missing");
    assert!(sc.contains("y: 40.0px;"), "Card y missing");
    assert!(sc.contains("width: 220.0px;"), "Card width missing");
    assert!(sc.contains("height: 140.0px;"), "Card height missing");
    assert!(
        sc.contains("in-out property <length> crd_box_corner_radius: 8px;")
            && sc.contains("border-radius: root.crd_box_corner_radius;"),
        "Card border-radius missing"
    );
    assert!(
        sc.contains("background: Palette.alternate-background;"),
        "Card background missing"
    );
    assert!(
        sc.contains(
            "border-color: root.crd_box_own_border ? root.crd_box_border_color : Palette.border;"
        ),
        "Card border-color missing"
    );
    assert!(sc.contains("text: \"Card Title\";"), "Card title missing");
    assert!(
        sc.contains("text: \"Card Subtitle\";"),
        "Card subtitle missing"
    );
    assert!(
        sc.contains("clicked => { root.crd_box_clicked(); }"),
        "Card click wiring missing"
    );
    assert!(
        sc.contains("callback crd_box_clicked();"),
        "Card callback declaration missing"
    );

    // === Assertions for CategoryPanel ===
    assert!(
        sc.contains("cat_group := Rectangle {"),
        "CategoryPanel element missing"
    );
    assert!(sc.contains("x: 10.0px;"), "CategoryPanel x missing");
    assert!(sc.contains("y: 190.0px;"), "CategoryPanel y missing");
    assert!(
        sc.contains("width: 200.0px;"),
        "CategoryPanel width missing"
    );
    assert!(
        sc.contains("in-out property <bool> cat_group_collapsed: false;"),
        "CategoryPanel collapsed root property missing"
    );
    assert!(
        sc.contains("height: root.cat_group_collapsed ? 24.0px : 160.0px;"),
        "CategoryPanel height binding missing"
    );
    assert!(
        sc.contains("text: root.cat_group_collapsed ? \"+ General\" : \"- General\";"),
        "CategoryPanel header text binding missing"
    );
    assert!(
        sc.contains("clicked => { root.cat_group_header_clicked(); }"),
        "CategoryPanel click wiring missing"
    );
    assert!(
        sc.contains("callback cat_group_header_clicked();"),
        "CategoryPanel callback declaration missing"
    );

    // === Assertions for StatusBar ===
    assert!(
        sc.contains("stb_foot := Rectangle {\n            visible: root.stb_foot_visible;\n            opacity: root.stb_foot_enabled ? 1.0 : 0.45;\n            x: 0.0px; y: 580.0px;\n            width: 780.0px;\n            height: 20.0px;"),
        "StatusBar geometry with width 780.0px missing or incorrect"
    );
    assert!(
        sc.contains("stb_foot := Rectangle {"),
        "StatusBar element missing"
    );
    assert!(sc.contains("x: 0.0px;"), "StatusBar x missing");
    assert!(sc.contains("y: 580.0px;"), "StatusBar y missing");
    assert!(sc.contains("width: 780.0px;"), "StatusBar width missing");
    assert!(sc.contains("height: 20.0px;"), "StatusBar height missing");
    assert!(
        sc.contains("background: Palette.alternate-background;"),
        "StatusBar background missing"
    );
    assert!(
        sc.contains("text: \"Ready\";"),
        "StatusBar simple text missing"
    );
    assert!(
        sc.contains("clicked => { root.stb_foot_clicked(); }"),
        "StatusBar click wiring missing"
    );
    assert!(
        sc.contains("callback stb_foot_clicked();"),
        "StatusBar callback declaration missing"
    );

    let designer_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormSlice3.designer.rs")
        .unwrap();
    let dc = &designer_file.conteudo;

    // Designer struct and field checks
    assert!(
        dc.contains("pub tbr_actions: ToolBar,"),
        "ToolBar field missing in designer struct"
    );
    assert!(
        dc.contains("pub crd_box: Card,"),
        "Card field missing in designer struct"
    );
    assert!(
        dc.contains("pub cat_group: CategoryPanel,"),
        "CategoryPanel field missing in designer struct"
    );
    assert!(
        dc.contains("pub stb_foot: StatusBar,"),
        "StatusBar field missing in designer struct"
    );
    assert!(
        dc.contains("pub mnu_main: MainMenu,"),
        "MainMenu field missing in designer struct"
    );
    assert!(
        dc.contains("pub mni_file: MenuItem,"),
        "MenuItem field missing in designer struct"
    );
    assert!(
        dc.contains("pub pop_ctx: PopupMenu,"),
        "PopupMenu field missing in designer struct"
    );
    assert!(
        dc.contains("pub struct ToolBar"),
        "ToolBar struct definition missing"
    );
    assert!(
        dc.contains("pub struct Card"),
        "Card struct definition missing"
    );
    assert!(
        dc.contains("pub struct CategoryPanel"),
        "CategoryPanel struct definition missing"
    );
    assert!(
        dc.contains("pub struct StatusBar"),
        "StatusBar struct definition missing"
    );
    assert!(
        dc.contains("pub struct MainMenu"),
        "MainMenu struct definition missing"
    );
    assert!(
        dc.contains("pub struct MenuItem"),
        "MenuItem struct definition missing"
    );
    assert!(
        dc.contains("pub struct PopupMenu"),
        "PopupMenu struct definition missing"
    );
    assert!(
        dc.contains("mnu_main: MainMenu { images: \"iml_icons\".to_string() }"),
        "MainMenu default initialization missing"
    );
    assert!(
        dc.contains("pop_ctx: PopupMenu { images: \"iml_icons\".to_string() }"),
        "PopupMenu default initialization missing"
    );

    // Action wiring in designer
    assert!(
        dc.contains("window.on_crd_box_clicked"),
        "Card on_click wiring missing"
    );
    assert!(
        dc.contains("f.form.crd_click();"),
        "Card on_click action invocation missing"
    );
    assert!(
        dc.contains("window.on_cat_group_header_clicked"),
        "CategoryPanel on_click wiring missing"
    );
    assert!(
        dc.contains("f.form.cat_collapse();"),
        "CategoryPanel on_collapsed action missing"
    );
    assert!(
        dc.contains("f.form.cat_expand();"),
        "CategoryPanel on_expanded action missing"
    );
    assert!(
        dc.contains("window.on_stb_foot_clicked"),
        "StatusBar on_click wiring missing"
    );
    assert!(
        dc.contains("f.form.stb_click();"),
        "StatusBar on_click action invocation missing"
    );
    assert!(
        dc.contains("window.on_mni_file_clicked"),
        "MenuItem on_click wiring missing"
    );
    assert!(
        dc.contains("f.form.file_click();"),
        "MenuItem on_click action invocation missing"
    );
}

#[test]
fn test_slint_slice4_components() {
    let mut doc = Document::new("FormInputs", "Form");
    if let Some(form) = doc.node_mut("FormInputs") {
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
        form.set_name("FormInputs");
        form.set_text("Inputs Form");
    }

    // 1. ColorBox
    let mut clb = Node::new("clb_pick", "ColorBox");
    clb.set_name("clb_pick");
    clb.set_rect(Rect::new(10.0, 10.0, 145.0, 24.0));
    clb.props.insert(
        "selected".to_string(),
        crawrad_ir::Value::Color(crawrad_ir::Color::rgb(255, 0, 0)),
    );
    clb.events
        .insert("on_change".to_string(), "clb_change".to_string());
    let _ = doc.add_child("FormInputs", clb);

    // 2. DateTimePicker
    let mut dtp = Node::new("dtp_sched", "DateTimePicker");
    dtp.set_name("dtp_sched");
    dtp.set_rect(Rect::new(10.0, 45.0, 140.0, 24.0));
    dtp.props.insert(
        "kind".to_string(),
        crawrad_ir::Value::Str("dtkDate".to_string()),
    );
    dtp.props.insert(
        "date_time".to_string(),
        crawrad_ir::Value::Str("2026-11-27".to_string()),
    );
    dtp.events
        .insert("on_change".to_string(), "dtp_change".to_string());
    let _ = doc.add_child("FormInputs", dtp);

    // 3. MaskEdit
    let mut msk = Node::new("msk_phone", "MaskEdit");
    msk.set_name("msk_phone");
    msk.set_rect(Rect::new(10.0, 80.0, 120.0, 24.0));
    msk.props.insert(
        "text".to_string(),
        crawrad_ir::Value::Str("1199998888".to_string()),
    );
    msk.props.insert(
        "edit_mask".to_string(),
        crawrad_ir::Value::Str("(99) 9999-9999".to_string()),
    );
    msk.events
        .insert("on_change".to_string(), "msk_change".to_string());
    msk.events
        .insert("on_return".to_string(), "msk_return".to_string());
    let _ = doc.add_child("FormInputs", msk);

    // 4. MultiSelect
    let mut mse = Node::new("mse_tags", "MultiSelect");
    mse.set_name("mse_tags");
    mse.set_rect(Rect::new(10.0, 115.0, 180.0, 24.0));
    mse.props.insert(
        "items".to_string(),
        crawrad_ir::Value::List(vec![
            crawrad_ir::Value::Str("Rust".to_string()),
            crawrad_ir::Value::Str("Slint".to_string()),
            crawrad_ir::Value::Str("CrawRAD".to_string()),
        ]),
    );
    mse.props.insert(
        "selected_items".to_string(),
        crawrad_ir::Value::List(vec![
            crawrad_ir::Value::Str("Rust".to_string()),
            crawrad_ir::Value::Str("Slint".to_string()),
        ]),
    );
    mse.props.insert(
        "text_hint".to_string(),
        crawrad_ir::Value::Str("Choose tags...".to_string()),
    );
    mse.events
        .insert("on_change".to_string(), "mse_change".to_string());
    let _ = doc.add_child("FormInputs", mse);

    let generator = GeradorSlint;
    let files = generator
        .gerar(&doc, "my_app", &crawrad_registry::Registry::builtin())
        .expect("must generate Slice 4 components successfully");

    let slint_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormInputs.designer.rs")
        .unwrap();
    let sc = &slint_file.conteudo;

    // ColorBox assertions
    assert!(
        sc.contains("clb_pick := Rectangle"),
        "ColorBox element missing"
    );
    assert!(sc.contains("width: 145.0px;"), "ColorBox width missing");
    assert!(sc.contains("height: 24.0px;"), "ColorBox height missing");
    assert!(
        sc.contains("clb_pick_swatch := Rectangle"),
        "ColorBox swatch missing"
    );
    // The form's colour moved from the markup into the root property: the
    // swatch reads state now, so picking a colour at runtime repaints it.
    // Baked into the markup it could only ever show the design-time value.
    assert!(
        sc.contains("in-out property <color> clb_pick_color: #FF0000;"),
        "ColorBox swatch colour must become a root property carrying the design value"
    );
    assert!(
        sc.contains("background: root.clb_pick_color;"),
        "ColorBox swatch must read the property, not a baked literal"
    );
    assert!(
        sc.contains("border-radius: 2px;"),
        "ColorBox swatch border-radius missing"
    );
    // Not a `ComboBox` any more. Slint's Fluent `ComboBox` fills itself with
    // the private `FluentPalette.control-background` (`#363636` measured)
    // while the outer container paints `Palette.control-background`
    // (`#1C1C1C`), splitting the control into two colours. Hand-building the
    // field + `PopupWindow` keeps swatch, label and chevron on one surface.
    assert!(
        !sc.contains("clb_pick_combo := ComboBox"),
        "a ComboBox brings a second background surface back and splits ColorBox in two"
    );
    assert!(
        sc.contains("clb_pick_label := Text"),
        "ColorBox label missing"
    );
    assert!(
        sc.contains("in-out property <string> clb_pick_label: \"Red\";"),
        "ColorBox initial label property missing"
    );
    assert!(
        sc.contains("clb_pick_trigger := TouchArea"),
        "ColorBox trigger TouchArea missing"
    );
    assert!(
        sc.contains("clb_pick_popup := PopupWindow"),
        "ColorBox PopupWindow missing"
    );
    assert!(
        sc.contains("root.clb_pick_changed(entry.name);"),
        "ColorBox popup selection callback missing"
    );
    assert!(
        sc.contains("callback clb_pick_changed(string);"),
        "ColorBox callback declaration missing"
    );

    // DateTimePicker assertions
    assert!(
        sc.contains("dtp_sched := Rectangle"),
        "DateTimePicker element missing"
    );
    assert!(
        sc.contains("width: 140.0px;"),
        "DateTimePicker width missing"
    );
    assert!(
        sc.contains("height: 24.0px;"),
        "DateTimePicker height missing"
    );
    // Not a `LineEdit` any more. A LineEdit paints its own background inside
    // the container, so the control read as two colours with a strip of
    // container showing down the left -- the maintainer saw it on screen and
    // asked what that empty left area was for. A bare `TextInput` carries no
    // chrome, so the container is the only surface and the field, the icon
    // and the frame read as one control.
    assert!(
        sc.contains("dtp_sched_input := TextInput"),
        "DateTimePicker field missing"
    );
    assert!(
        !sc.contains("dtp_sched_input := LineEdit"),
        "a LineEdit brings its own surface back and splits the control in two"
    );
    // `TextInput::edited` takes no argument -- the text is read off `self`.
    // The callback the form sees is unchanged; only the shape of the hookup
    // moved with the widget.
    assert!(
        sc.contains("edited => { root.dtp_sched_edited(self.text); }"),
        "DateTimePicker edited wiring missing"
    );
    assert!(
        sc.contains("text: \"📅\";"),
        "DateTimePicker date icon missing"
    );
    assert!(
        sc.contains("callback dtp_sched_edited(string);"),
        "DateTimePicker callback declaration missing"
    );

    // MaskEdit assertions
    assert!(
        sc.contains("msk_phone := LineEdit"),
        "MaskEdit element missing"
    );
    assert!(sc.contains("width: 120.0px;"), "MaskEdit width missing");
    assert!(sc.contains("height: 24.0px;"), "MaskEdit height missing");
    assert!(
        sc.contains("text: \"1199998888\";"),
        "MaskEdit text missing"
    );
    assert!(
        sc.contains("placeholder-text: \"(99) 9999-9999\";"),
        "MaskEdit placeholder-text missing"
    );
    assert!(
        sc.contains("edited(val) => { root.msk_phone_edited(val); }"),
        "MaskEdit edited wiring missing"
    );
    assert!(
        sc.contains("accepted => { root.msk_phone_accepted(); }"),
        "MaskEdit accepted wiring missing"
    );
    assert!(
        sc.contains("callback msk_phone_edited(string);"),
        "MaskEdit edited callback declaration missing"
    );
    assert!(
        sc.contains("callback msk_phone_accepted();"),
        "MaskEdit accepted callback declaration missing"
    );

    // MultiSelect assertions
    assert!(
        sc.contains("mse_tags := Rectangle"),
        "MultiSelect element missing"
    );
    assert!(sc.contains("width: 180.0px;"), "MultiSelect width missing");
    assert!(sc.contains("height: 24.0px;"), "MultiSelect height missing");
    assert!(
        sc.contains("mse_tags_summary := Text"),
        "MultiSelect summary text element missing"
    );
    assert!(
        sc.contains("text: \"Rust, Slint\";"),
        "MultiSelect selected items display missing"
    );
    assert!(
        sc.contains("color: Palette.foreground;"),
        "MultiSelect text color missing"
    );
    assert!(
        sc.contains("text: \"▼\";"),
        "MultiSelect dropdown arrow missing"
    );
    assert!(
        sc.contains("clicked => { root.mse_tags_clicked(); }"),
        "MultiSelect clicked wiring missing"
    );
    assert!(
        sc.contains("callback mse_tags_clicked();"),
        "MultiSelect callback declaration missing"
    );

    // Designer file assertions
    let designer_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormInputs.designer.rs")
        .unwrap();
    let dc = &designer_file.conteudo;

    assert!(
        dc.contains("pub clb_pick: ColorBox,"),
        "ColorBox field missing in designer struct"
    );
    assert!(
        dc.contains("pub dtp_sched: DateTimePicker,"),
        "DateTimePicker field missing in designer struct"
    );
    assert!(
        dc.contains("pub msk_phone: MaskEdit,"),
        "MaskEdit field missing in designer struct"
    );
    assert!(
        dc.contains("pub mse_tags: MultiSelect,"),
        "MultiSelect field missing in designer struct"
    );

    assert!(
        dc.contains("pub struct ColorBox"),
        "ColorBox struct definition missing"
    );
    // `Color`, not `crawrad_ir::Color`. This assertion used to demand the long
    // path, which named a crate the generated project does not depend on: the
    // test held the defect in place as if it were the contract (#75). Every
    // other component here already used the short name from
    // `crawrad_runtime::prelude`.
    assert!(
        dc.contains("pub selected: Color,"),
        "ColorBox selected field missing"
    );
    assert!(
        !dc.contains("crawrad_ir::"),
        "the generated project must not name `crawrad_ir`: it is not a          dependency of it"
    );
    assert!(
        dc.contains("CRAWRAD_STANDARD_COLORS"),
        "CRAWRAD_STANDARD_COLORS constant missing"
    );
    assert!(
        dc.contains("pub struct DateTimePicker"),
        "DateTimePicker struct definition missing"
    );
    assert!(
        dc.contains("pub kind: String,"),
        "DateTimePicker kind field missing"
    );
    assert!(
        dc.contains("pub date_time: String,"),
        "DateTimePicker date_time field missing"
    );
    assert!(
        dc.contains("pub struct MaskEdit"),
        "MaskEdit struct definition missing"
    );
    assert!(
        dc.contains("pub edit_mask: String,"),
        "MaskEdit edit_mask field missing"
    );
    assert!(
        dc.contains("pub struct MultiSelect"),
        "MultiSelect struct definition missing"
    );
    assert!(
        dc.contains("pub selected_items: Strings,"),
        "MultiSelect selected_items field missing"
    );

    // Action wirings
    assert!(
        dc.contains("window.on_clb_pick_changed"),
        "ColorBox on_changed wiring missing"
    );
    assert!(
        dc.contains("f.form.clb_pick.selected = *c;"),
        "ColorBox selection update missing"
    );
    assert!(
        dc.contains("f.form.clb_change();"),
        "ColorBox on_change action invocation missing"
    );
    assert!(
        dc.contains("window.on_dtp_sched_edited"),
        "DateTimePicker on_edited wiring missing"
    );
    assert!(
        dc.contains("f.form.dtp_change();"),
        "DateTimePicker on_change action invocation missing"
    );
    assert!(
        dc.contains("window.on_msk_phone_edited"),
        "MaskEdit on_edited wiring missing"
    );
    assert!(
        dc.contains("f.form.msk_change();"),
        "MaskEdit on_change action invocation missing"
    );
    assert!(
        dc.contains("window.on_msk_phone_accepted"),
        "MaskEdit on_accepted wiring missing"
    );
    assert!(
        dc.contains("f.form.msk_return();"),
        "MaskEdit on_return action invocation missing"
    );
    assert!(
        dc.contains("window.on_mse_tags_clicked"),
        "MultiSelect on_clicked wiring missing"
    );
    assert!(
        dc.contains("f.form.mse_change();"),
        "MultiSelect on_change action invocation missing"
    );
}

#[test]
fn test_slint_slice5_components() {
    let mut doc = Document::new("FormDataBound", "Form");
    if let Some(form) = doc.node_mut("FormDataBound") {
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
        form.set_name("FormDataBound");
        form.set_text("Data Bound Form");
    }

    // 1. ActionList & Action
    let mut acl = Node::new("acl_main", "ActionList");
    acl.set_name("acl_main");
    acl.props.insert(
        "images".to_string(),
        crawrad_ir::Value::Ref("iml_icons".to_string()),
    );
    let _ = doc.add_child("FormDataBound", acl);

    let mut act = Node::new("act_open", "Action");
    act.set_name("act_open");
    act.props.insert(
        "text".to_string(),
        crawrad_ir::Value::Str("Open".to_string()),
    );
    act.props.insert(
        "category".to_string(),
        crawrad_ir::Value::Str("File".to_string()),
    );
    let _ = doc.add_child("acl_main", act);

    // 2. ImageList
    let mut iml = Node::new("iml_icons", "ImageList");
    iml.set_name("iml_icons");
    iml.props
        .insert("image_width".to_string(), crawrad_ir::Value::Int(24));
    iml.props
        .insert("image_height".to_string(), crawrad_ir::Value::Int(24));
    let mut icon_map = std::collections::BTreeMap::new();
    icon_map.insert(
        "name".to_string(),
        crawrad_ir::Value::Str("save".to_string()),
    );
    icon_map.insert(
        "symbol".to_string(),
        crawrad_ir::Value::Str("floppy".to_string()),
    );
    iml.props.insert(
        "images_data".to_string(),
        crawrad_ir::Value::List(vec![crawrad_ir::Value::Map(icon_map)]),
    );
    let _ = doc.add_child("FormDataBound", iml);

    // 3. CheckListBox
    let mut clb = Node::new("clb_tasks", "CheckListBox");
    clb.set_name("clb_tasks");
    clb.set_rect(Rect::new(10.0, 10.0, 150.0, 120.0));
    clb.props.insert(
        "items".to_string(),
        crawrad_ir::Value::List(vec![
            crawrad_ir::Value::Str("Setup".to_string()),
            crawrad_ir::Value::Str("Build".to_string()),
            crawrad_ir::Value::Str("Deploy".to_string()),
        ]),
    );
    clb.props.insert(
        "checked_items".to_string(),
        crawrad_ir::Value::List(vec![
            crawrad_ir::Value::Str("Setup".to_string()),
            crawrad_ir::Value::Str("Build".to_string()),
        ]),
    );
    clb.events
        .insert("on_change".to_string(), "clb_task_change".to_string());
    let _ = doc.add_child("FormDataBound", clb);

    // 4. ListView with ListColumn
    let mut lvw = Node::new("lvw_files", "ListView");
    lvw.set_name("lvw_files");
    lvw.set_rect(Rect::new(170.0, 10.0, 220.0, 150.0));
    lvw.props.insert(
        "items".to_string(),
        crawrad_ir::Value::List(vec![crawrad_ir::Value::Map(
            std::collections::BTreeMap::from([
                (
                    "text".to_string(),
                    crawrad_ir::Value::Str("main.rs".to_string()),
                ),
                (
                    "children".to_string(),
                    crawrad_ir::Value::List(vec![crawrad_ir::Value::Map(
                        std::collections::BTreeMap::from([(
                            "text".to_string(),
                            crawrad_ir::Value::Str("4 KB".to_string()),
                        )]),
                    )]),
                ),
            ]),
        )]),
    );
    lvw.events
        .insert("on_change".to_string(), "lvw_change".to_string());
    lvw.events
        .insert("on_click".to_string(), "lvw_click".to_string());
    lvw.events
        .insert("on_dbl_click".to_string(), "lvw_dbl_click".to_string());
    let _ = doc.add_child("FormDataBound", lvw);

    let mut col1 = Node::new("col_name", "ListColumn");
    col1.set_name("col_name");
    col1.props.insert(
        "text".to_string(),
        crawrad_ir::Value::Str("Name".to_string()),
    );
    col1.props
        .insert("width".to_string(), crawrad_ir::Value::Int(120));
    let _ = doc.add_child("lvw_files", col1);

    let mut col2 = Node::new("col_size", "ListColumn");
    col2.set_name("col_size");
    col2.props.insert(
        "text".to_string(),
        crawrad_ir::Value::Str("Size".to_string()),
    );
    col2.props
        .insert("width".to_string(), crawrad_ir::Value::Int(80));
    let _ = doc.add_child("lvw_files", col2);

    // 5. TreeView
    let mut trv = Node::new("trv_tree", "TreeView");
    trv.set_name("trv_tree");
    trv.set_rect(Rect::new(400.0, 10.0, 160.0, 140.0));
    trv.props.insert(
        "items".to_string(),
        crawrad_ir::Value::List(vec![crawrad_ir::Value::Map(
            std::collections::BTreeMap::from([
                (
                    "text".to_string(),
                    crawrad_ir::Value::Str("Root".to_string()),
                ),
                (
                    "children".to_string(),
                    crawrad_ir::Value::List(vec![crawrad_ir::Value::Map(
                        std::collections::BTreeMap::from([(
                            "text".to_string(),
                            crawrad_ir::Value::Str("Child".to_string()),
                        )]),
                    )]),
                ),
            ]),
        )]),
    );
    trv.events
        .insert("on_change".to_string(), "trv_change".to_string());
    trv.events
        .insert("on_click".to_string(), "trv_click".to_string());
    let _ = doc.add_child("FormDataBound", trv);

    // 6. Grid
    let mut grd = Node::new("grd_data", "Grid");
    grd.set_name("grd_data");
    grd.set_rect(Rect::new(10.0, 180.0, 320.0, 110.0));
    grd.props
        .insert("col_count".to_string(), crawrad_ir::Value::Int(4));
    grd.props
        .insert("row_count".to_string(), crawrad_ir::Value::Int(4));
    grd.props
        .insert("default_col_width".to_string(), crawrad_ir::Value::Int(80));
    grd.props
        .insert("default_row_height".to_string(), crawrad_ir::Value::Int(26));
    grd.events
        .insert("on_click".to_string(), "grd_click".to_string());
    let _ = doc.add_child("FormDataBound", grd);

    let generator = GeradorSlint;
    let files = generator
        .gerar(&doc, "my_app", &crawrad_registry::Registry::builtin())
        .expect("must generate Slice 5 components successfully");

    let slint_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormDataBound.designer.rs")
        .unwrap();
    let sc = &slint_file.conteudo;

    // CheckListBox assertions
    assert!(
        sc.contains("clb_tasks := Rectangle"),
        "CheckListBox element missing"
    );
    assert!(sc.contains("width: 150.0px;"), "CheckListBox width missing");
    assert!(
        sc.contains("height: 120.0px;"),
        "CheckListBox height missing"
    );
    assert!(
        sc.contains("clb_tasks_chk_0 := CheckBox"),
        "CheckListBox checkbox element missing"
    );
    assert!(
        sc.contains("in-out property <[bool]> clb_tasks_checked: [true, true, false];"),
        "CheckListBox checked root property missing"
    );
    assert!(
        sc.contains("checked: root.clb_tasks_checked[0];"),
        "CheckListBox checkbox checked binding missing"
    );
    assert!(
        sc.contains("text: \"Setup\";"),
        "CheckListBox item text missing"
    );
    assert!(
        sc.contains(
            "toggled => { if (root.clb_tasks_readonly) { self.checked = !self.checked; } else { root.clb_tasks_toggled(0, self.checked); } }"
        ),
        "CheckListBox toggled wiring missing"
    );
    assert!(
        sc.contains("callback clb_tasks_toggled(int, bool);"),
        "CheckListBox callback declaration missing"
    );

    // ListView assertions
    assert!(
        sc.contains("lvw_files := Rectangle"),
        "ListView element missing"
    );
    assert!(sc.contains("width: 220.0px;"), "ListView width missing");
    assert!(sc.contains("height: 150.0px;"), "ListView height missing");
    assert!(
        sc.contains("lvw_files_header := Rectangle"),
        "ListView header missing"
    );
    assert!(
        sc.contains("text: \"Name\";"),
        "ListView column header Name missing"
    );
    assert!(
        sc.contains("text: \"Size\";"),
        "ListView column header Size missing"
    );
    assert!(
        sc.contains("width: 120px;"),
        "ListView column width 120 missing"
    );
    assert!(
        sc.contains("width: 80px;"),
        "ListView column width 80 missing"
    );
    assert!(
        sc.contains("text: \"main.rs\";"),
        "ListView item text main.rs missing"
    );
    assert!(
        sc.contains("text: \"4 KB\";"),
        "ListView sub-item text 4 KB missing"
    );
    assert!(
        sc.contains("clicked => { root.lvw_files_selected(0); }"),
        "ListView clicked selection missing"
    );
    assert!(
        sc.contains("double-clicked => { root.lvw_files_double_clicked(0); }"),
        "ListView double-clicked missing"
    );
    assert!(
        sc.contains("callback lvw_files_selected(int);"),
        "ListView selected callback declaration missing"
    );
    assert!(
        sc.contains("callback lvw_files_double_clicked(int);"),
        "ListView double_clicked callback declaration missing"
    );

    // TreeView assertions
    assert!(
        sc.contains("trv_tree := Rectangle"),
        "TreeView element missing"
    );
    assert!(sc.contains("width: 160.0px;"), "TreeView width missing");
    assert!(sc.contains("height: 140.0px;"), "TreeView height missing");
    assert!(
        sc.contains("trv_tree_node_0 := Rectangle"),
        "TreeView node row missing"
    );
    assert!(sc.contains("text: \"Root\";"), "TreeView Root text missing");
    assert!(
        sc.contains("clicked => { root.trv_tree_node_clicked(0); }"),
        "TreeView clicked wiring missing"
    );
    assert!(
        sc.contains("callback trv_tree_node_clicked(int);"),
        "TreeView callback declaration missing"
    );

    // Grid assertions
    assert!(sc.contains("grd_data := Rectangle"), "Grid element missing");
    assert!(sc.contains("width: 320.0px;"), "Grid width missing");
    assert!(sc.contains("height: 110.0px;"), "Grid height missing");
    assert!(
        sc.contains("in property <[[string]]> grd_data_cells;"),
        "Grid cells property missing"
    );
    assert!(
        sc.contains("for row[r] in root.grd_data_cells: Rectangle {"),
        "Grid row repeater missing"
    );
    assert!(sc.contains("height: 26px;"), "Grid row height missing");
    assert!(
        sc.contains("for cell[c] in row: Rectangle {"),
        "Grid cell repeater missing"
    );
    assert!(sc.contains("width: 80px;"), "Grid cell width missing");
    assert!(sc.contains("text: cell;"), "Grid cell text element missing");
    assert!(
        sc.contains("clicked => { root.grd_data_cell_selected(c, r); }"),
        "Grid cell selected wiring missing"
    );
    assert!(
        sc.contains("callback grd_data_cell_selected(int, int);"),
        "Grid callback declaration missing"
    );

    // Designer file assertions
    let designer_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormDataBound.designer.rs")
        .unwrap();
    let dc = &designer_file.conteudo;

    assert!(
        dc.contains("pub acl_main: ActionList,"),
        "ActionList field missing in designer struct"
    );
    assert!(
        dc.contains("pub struct ActionList"),
        "ActionList struct definition missing"
    );
    assert!(
        dc.contains("pub act_open: Action,"),
        "Action field missing in designer struct"
    );
    assert!(
        dc.contains("pub struct Action"),
        "Action struct definition missing"
    );
    assert!(
        dc.contains("pub iml_icons: ImageList,"),
        "ImageList field missing in designer struct"
    );
    assert!(
        dc.contains("pub struct ImageList"),
        "ImageList struct definition missing"
    );
    assert!(
        dc.contains("pub struct ImageItem"),
        "ImageItem struct definition missing"
    );
    assert!(
        dc.contains("iml_icons: ImageList { image_width: 24, image_height: 24, images: vec![ImageItem { name: \"save\".to_string(), symbol: \"floppy\".to_string() }] }"),
        "ImageList default initialization missing"
    );
    assert!(
        dc.contains("pub clb_tasks: CheckListBox,"),
        "CheckListBox field missing in designer struct"
    );
    assert!(
        dc.contains("pub struct CheckListBox"),
        "CheckListBox struct definition missing"
    );
    assert!(
        dc.contains("pub lvw_files: ListView,"),
        "ListView field missing in designer struct"
    );
    assert!(
        dc.contains("pub struct ListView"),
        "ListView struct definition missing"
    );
    assert!(
        dc.contains("pub struct ListViewItem"),
        "ListViewItem struct definition missing"
    );
    assert!(
        dc.contains("pub col_name: ListColumn,"),
        "ListColumn field missing in designer struct"
    );
    assert!(
        dc.contains("pub struct ListColumn"),
        "ListColumn struct definition missing"
    );
    assert!(
        dc.contains("pub trv_tree: TreeView,"),
        "TreeView field missing in designer struct"
    );
    assert!(
        dc.contains("pub struct TreeView"),
        "TreeView struct definition missing"
    );
    assert!(
        dc.contains("pub grd_data: Grid,"),
        "Grid field missing in designer struct"
    );
    assert!(
        dc.contains("pub struct Grid"),
        "Grid struct definition missing"
    );

    // Action wirings in designer
    assert!(
        dc.contains("window.on_clb_tasks_toggled"),
        "CheckListBox on_toggled wiring missing"
    );
    assert!(
        dc.contains("f.form.clb_task_change();"),
        "CheckListBox on_change action invocation missing"
    );
    assert!(
        dc.contains("window.on_lvw_files_selected"),
        "ListView on_selected wiring missing"
    );
    assert!(
        dc.contains("f.form.lvw_change();"),
        "ListView on_change action invocation missing"
    );
    assert!(
        dc.contains("f.form.lvw_click();"),
        "ListView on_click action invocation missing"
    );
    assert!(
        dc.contains("window.on_lvw_files_double_clicked"),
        "ListView on_double_clicked wiring missing"
    );
    assert!(
        dc.contains("f.form.lvw_dbl_click();"),
        "ListView on_dbl_click action invocation missing"
    );
    assert!(
        dc.contains("window.on_trv_tree_node_clicked"),
        "TreeView on_node_clicked wiring missing"
    );
    assert!(
        dc.contains("f.form.trv_change();"),
        "TreeView on_change action invocation missing"
    );
    assert!(
        dc.contains("f.form.trv_click();"),
        "TreeView on_click action invocation missing"
    );
    assert!(
        dc.contains("window.on_grd_data_cell_selected"),
        "Grid on_cell_selected wiring missing"
    );
    assert!(
        dc.contains("window.set_grd_data_cells"),
        "Grid data setter invocation missing"
    );
    assert!(
        dc.contains("f.form.grd_click();"),
        "Grid on_click action invocation missing"
    );
}

#[test]
fn test_slint_border_radius_property() {
    let mut doc = Document::new("FormRadius", "Form");
    {
        let form = doc.node_mut("FormRadius").unwrap();
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
        form.set_name("FormRadius");
    }

    let mut grd = Node::new("grd_custom", "Grid");
    grd.set_name("grd_custom");
    grd.set_rect(Rect::new(10.0, 10.0, 300.0, 200.0));
    grd.props
        .insert("slint.border-radius".to_string(), Value::Int(10));
    let _ = doc.add_child("FormRadius", grd);

    let mut grd_default = Node::new("grd_default", "Grid");
    grd_default.set_name("grd_default");
    grd_default.set_rect(Rect::new(10.0, 220.0, 300.0, 200.0));
    let _ = doc.add_child("FormRadius", grd_default);

    let generator = GeradorSlint;
    let files = generator
        .gerar(&doc, "radius_app", &crawrad_registry::Registry::builtin())
        .expect("must generate form with border-radius property");

    let slint_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormRadius.designer.rs")
        .unwrap();
    let sc = &slint_file.conteudo;

    assert!(
        sc.contains("border-radius: 10.0px;"),
        "Custom slint.border-radius = 10 must emit border-radius: 10.0px;"
    );
    assert!(
        sc.contains("border-radius: 4px;"),
        "Default node without slint.border-radius must fallback to border-radius: 4px;"
    );
}

use crate::targets::slint::CLASSES;
use slint_interpreter::Compiler;
use std::future::Future;
use std::path::PathBuf;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

struct NoopWake;

impl Wake for NoopWake {
    fn wake(self: Arc<Self>) {}
}

fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(NoopWake));
    let mut cx = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}

fn diagnostics(source: &str) -> Vec<String> {
    let compiler = Compiler::default();
    let result =
        block_on(compiler.build_from_source(source.to_string(), PathBuf::from("form.slint")));
    result.diagnostics().map(|d| format!("{d}")).collect()
}

fn valid_form_doc() -> Document {
    let mut doc = Document::new("Form1", "Form");
    let form = doc.node_mut("Form1").unwrap();
    form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
    form.set_name("Form1");
    form.set_text("Form");
    doc
}

fn add_valid_node(doc: &mut Document, class: &str, index: usize) {
    let id = format!("c{index}");
    let mut node = Node::new(&id, class);
    node.set_name(&id);
    let reg = crawrad_registry::Registry::builtin();
    if let Some(desc) = reg.get(class)
        && desc.props.iter().any(|p| p.key == "text")
    {
        node.set_text(class);
    }
    node.set_rect(Rect::new(10.0, 10.0 + 30.0 * index as f32, 120.0, 24.0));
    let _ = doc.add_child("Form1", node);
}

fn valid_markup(doc: &Document) -> String {
    let reg = crawrad_registry::Registry::builtin();
    let root = doc.node(&doc.root).unwrap();
    let emitted: Vec<&Node> = doc
        .in_paint_order()
        .iter()
        .filter_map(|id| doc.node(id))
        .collect();
    crate::targets::slint::form::form_slint(doc, &reg, root, "Form1", &emitted).expect("form_slint")
}

#[test]
fn every_class_generates_markup_the_slint_compiler_accepts() {
    let mut failures = Vec::new();
    for (i, class) in CLASSES.iter().enumerate() {
        let mut doc = valid_form_doc();
        add_valid_node(&mut doc, class, i);
        let source = valid_markup(&doc);
        let diags = diagnostics(&source);
        if !diags.is_empty() {
            failures.push(format!(
                "== {class} ==\n{}\n-- markup --\n{source}",
                diags.join("\n")
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn a_form_carrying_every_class_compiles_together() {
    let mut doc = valid_form_doc();
    for (i, class) in CLASSES.iter().enumerate() {
        add_valid_node(&mut doc, class, i);
    }
    let source = valid_markup(&doc);
    let diags = diagnostics(&source);
    assert!(
        diags.is_empty(),
        "{}\n-- markup --\n{source}",
        diags.join("\n")
    );
}

#[test]
fn special_characters_in_captions_compile_cleanly() {
    for (name, caption) in [
        ("newline", "Line1\nLine2"),
        ("tab", "Col1\tCol2"),
        ("cr", "Carriage\rReturn"),
        ("crlf", "Windows\r\nNewline"),
        ("brace", "Contains {brace}"),
        ("quote", "Contains \"quoted\" text"),
        ("backslash", "Contains \\ backslash"),
    ] {
        let mut doc = valid_form_doc();
        let mut btn = Node::new(name, "Button");
        btn.set_name(name);
        btn.set_text(caption);
        btn.set_rect(Rect::new(10.0, 10.0, 120.0, 24.0));
        let _ = doc.add_child("Form1", btn);
        let source = valid_markup(&doc);
        let diags = diagnostics(&source);
        assert!(
            diags.is_empty(),
            "Failed for {name}: {}\n-- markup --\n{source}",
            diags.join("\n")
        );
    }
}

fn assert_generated_rust_parses(files: &[crate::Arquivo], context: &str) {
    for file in files {
        let path_str = file.caminho.display().to_string();
        if path_str.ends_with(".rs")
            && let Err(err) = syn::parse_file(&file.conteudo)
        {
            panic!(
                "Generated Rust syntax error in '{path_str}' ({context}): {err}\n-- Source --\n{}",
                file.conteudo
            );
        }
    }
}

#[test]
fn every_class_generates_rust_the_parser_accepts() {
    let reg = crawrad_registry::Registry::builtin();
    let generator = crate::targets::slint::GeradorSlint;
    for (i, class) in CLASSES.iter().enumerate() {
        let mut doc = valid_form_doc();
        add_valid_node(&mut doc, class, i);
        let files = generator
            .generate_with_bases(&doc, "demo", &reg, &[], false)
            .expect("generate_with_bases");
        assert_generated_rust_parses(&files, class);
    }
}

#[test]
fn a_form_carrying_every_class_generates_rust_the_parser_accepts() {
    let reg = crawrad_registry::Registry::builtin();
    let generator = crate::targets::slint::GeradorSlint;
    let mut doc = valid_form_doc();
    for (i, class) in CLASSES.iter().enumerate() {
        add_valid_node(&mut doc, class, i);
    }
    let files = generator
        .generate_with_bases(&doc, "demo", &reg, &[], false)
        .expect("generate_with_bases");
    assert_generated_rust_parses(&files, "all classes");
}

#[test]
fn test_auditor_scenario_real_compilation() {
    let reg = crawrad_registry::Registry::builtin();
    let generator = crate::targets::slint::GeradorSlint;
    let mut doc = Document::new("FormMain", "Form");
    {
        let root = doc.node_mut("FormMain").unwrap();
        root.set_name("FormMain");
        root.set_text("Demo Slint");
        root.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
    }
    for (i, class) in ["Label", "Edit", "Button", "CheckBox", "Grid"]
        .iter()
        .enumerate()
    {
        let mut node = Node::new(format!("c{i}"), *class);
        node.set_name(format!("c{i}"));
        if let Some(desc) = reg.get(class)
            && desc.props.iter().any(|p| p.key == "text")
        {
            node.set_text(*class);
        }
        if *class == "Grid" {
            let table = "Nome\tCidade\tStatus\nAna Lima\tRecife\tAtivo\nBruno Sa\tOlinda\tAtivo\nCarlos Melo\tPaulista\tInativo";
            node.props.insert(
                "cell_text".to_string(),
                crawrad_ir::Value::Str(table.to_string()),
            );
            node.props
                .insert("fixed_rows".to_string(), crawrad_ir::Value::Int(1));
            node.props
                .insert("col_count".to_string(), crawrad_ir::Value::Int(3));
            node.props
                .insert("row_count".to_string(), crawrad_ir::Value::Int(4));
        }
        node.set_rect(Rect::new(10.0, 10.0 + 40.0 * i as f32, 120.0, 30.0));
        let _ = doc.add_child("FormMain", node);
    }
    let files = generator
        .generate_with_bases(&doc, "scratch_slint", &reg, &[], false)
        .expect("generate_with_bases");
    assert_generated_rust_parses(&files, "auditor scenario");

    let designer_file = files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormMain.designer.rs")
        .expect("FormMain.designer.rs must exist");
    let content = &designer_file.conteudo;

    // Assert that the generated markup actually binds the data:
    // 1. Slint property declaration for cell model
    assert!(
        content.contains("in property <[[string]]> c4_cells;"),
        "Grid cells property declaration missing"
    );
    // 2. Repeater for rows and columns
    assert!(
        content.contains("for row[r] in root.c4_cells: Rectangle {"),
        "Grid row repeater missing"
    );
    assert!(
        content.contains("for cell[c] in row: Rectangle {"),
        "Grid cell repeater missing"
    );
    // 3. Cell text binding inside repeater
    assert!(
        content.contains("text: cell;"),
        "Grid cell text binding missing"
    );
    // 4. Header row is distinguishable (background & font-weight)
    assert!(
        content.contains(
            "background: r < 1 ? Palette.control-background : Palette.alternate-background;"
        ),
        "Grid header row distinction missing"
    );
    assert!(
        content.contains("font-weight: r < 1 ? 700 : 400;"),
        "Grid header font-weight distinction missing"
    );
    // 5. Per-cell click callback keeps column and row indices
    assert!(
        content.contains("clicked => { root.c4_cell_selected(c, r); }"),
        "Grid cell click wiring with column and row indices missing"
    );
    assert!(
        content.contains("callback c4_cell_selected(int, int);"),
        "Grid callback declaration missing"
    );
    assert!(
        content.contains("window.on_c4_cell_selected(move |col, row| {"),
        "Grid window callback handler missing"
    );
    // 6. Data reaches the markup via setter push before run()
    assert!(
        content.contains("window.set_c4_cells("),
        "Grid data push setter invocation missing"
    );
    assert!(
        content.contains("crawrad_runtime::string_grid::Cells::from_text("),
        "Grid initial cells data from text missing"
    );
    assert!(
        content.contains("Ana Lima"),
        "Table data content missing in generated code"
    );

    let scratch_dir = std::env::temp_dir().join("crawrad_scratch_slint");
    let src_dir = scratch_dir.join("src");
    let _ = std::fs::remove_dir_all(&scratch_dir);
    std::fs::create_dir_all(&src_dir).unwrap();

    let mut toml_content = crate::dependencies::gerar_cargo_toml(
        "scratch_slint",
        crate::AlvoGerador::Slint,
        true,
        false,
        &[],
    );
    toml_content.push_str("\n[workspace]\n");
    std::fs::write(scratch_dir.join("Cargo.toml"), toml_content).unwrap();

    for file in &files {
        let dest = scratch_dir.join(&file.caminho);
        std::fs::write(dest, &file.conteudo).unwrap();
    }

    let output = std::process::Command::new("cargo")
        .arg("check")
        .arg("--manifest-path")
        .arg(scratch_dir.join("Cargo.toml"))
        .output()
        .expect("execute cargo check");

    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        panic!(
            "Real compilation check failed (exit code {:?}):\nSTDOUT:\n{stdout}\nSTDERR:\n{stderr}",
            output.status.code()
        );
    }
}

/// The slint target must not hardcode its own colours.
///
/// It did, in both directions at once: some components pinned a light theme
/// (`#ffffff`, `#d0d0d0`) and others pinned a dark one (`#1e1e2e`, `#252538`).
/// Whichever theme the user ran, half the window was wrong -- which is why the
/// defect looked random, component by component, instead of systematic (#77).
/// A TreeView drew every node and still read as an empty box: light text on a
/// hardcoded white ground.
///
/// Two kinds of literal are legitimate and this test must not forbid them:
/// a colour the FORM chose (it reaches the markup verbatim, by design), and a
/// colour that carries MEANING, since the palette has no token for "danger".
/// Everything else -- surfaces, borders, plain text -- is a `Palette` token.
#[test]
fn the_slint_generator_never_hardcodes_a_colour() {
    use std::path::Path;

    // Colours that mean something. A badge's danger red and a breadcrumb's
    // accent are not theme decisions, so they stay literal on purpose.
    const MEANINGFUL: &[&str] = &["badge.rs", "breadcrumb.rs"];

    let components_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/targets/slint/components");
    let mut offenders: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(&components_dir).expect("slint components dir") {
        let entry_path = entry.expect("dir entry").path();
        let file_name = entry_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        if !file_name.ends_with(".rs") || MEANINGFUL.contains(&file_name.as_str()) {
            continue;
        }
        let source = std::fs::read_to_string(&entry_path).expect("read component");
        for (n, line) in source.lines().enumerate() {
            // A literal the generator writes, not one it copies from the form:
            // `c.to_hex()` is the form's own colour and is fine.
            if line.contains("to_hex()") || line.trim_start().starts_with("//") {
                continue;
            }
            if let Some(i) = line.find('#') {
                let rest: String = line[i + 1..].chars().take(6).collect();
                if rest.len() == 6 && rest.chars().all(|c| c.is_ascii_hexdigit()) {
                    offenders.push(format!("{file_name}:{}: {}", n + 1, line.trim()));
                }
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "the slint generator hardcoded {} colour(s) instead of using Palette \
         tokens; a hardcoded colour pins one theme and breaks the other:\n{}",
        offenders.len(),
        offenders.join("\n")
    );
}

/// PARENTING: `ParentColor` decides whether a control paints its own colour.
///
/// The rule is not "copy the parent's colour" -- with the switch on, the
/// control paints NOTHING and whatever is behind it shows through, which is
/// what makes it work at any nesting depth and is how the classic RAD IDE
/// behaves. The slint target implemented none of it: every container painted
/// the theme surface no matter what the designer said.
///
/// Three cases, because the third is the one that gets forgotten: a colour
/// with zero alpha is "no colour chosen" and must inherit too, or the control
/// paints an invisible rectangle over whatever is behind it.
#[test]
fn slint_honours_parent_color_on_a_container() {
    use crawrad_ir::Color;

    let mut doc = Document::new("FormPaint", "Form");
    if let Some(form) = doc.node_mut("FormPaint") {
        form.set_rect(Rect::new(0.0, 0.0, 600.0, 400.0));
        form.set_name("FormPaint");
    }

    // 1. own colour: ParentColor off, a real colour -> paints it
    let mut own = Node::new("pnl_own", "Panel");
    own.set_name("pnl_own");
    own.set_rect(Rect::new(10.0, 10.0, 200.0, 100.0));
    own.props
        .insert("parent_color".to_string(), crawrad_ir::Value::Bool(false));
    own.props.insert(
        "color".to_string(),
        crawrad_ir::Value::Color(Color::rgb(255, 0, 0)),
    );
    let _ = doc.add_child("FormPaint", own);

    // 2. inherits: ParentColor on, same colour -> must NOT paint it
    let mut inherited = Node::new("pnl_inherit", "Panel");
    inherited.set_name("pnl_inherit");
    inherited.set_rect(Rect::new(10.0, 120.0, 200.0, 100.0));
    inherited
        .props
        .insert("parent_color".to_string(), crawrad_ir::Value::Bool(true));
    inherited.props.insert(
        "color".to_string(),
        crawrad_ir::Value::Color(Color::rgb(255, 0, 0)),
    );
    let _ = doc.add_child("FormPaint", inherited);

    // 3. transparent: ParentColor off, but alpha 0 -> still inherits
    let mut clear = Node::new("pnl_clear", "Panel");
    clear.set_name("pnl_clear");
    clear.set_rect(Rect::new(10.0, 230.0, 200.0, 100.0));
    clear
        .props
        .insert("parent_color".to_string(), crawrad_ir::Value::Bool(false));
    clear.props.insert(
        "color".to_string(),
        crawrad_ir::Value::Color(Color {
            r: 0,
            g: 255,
            b: 0,
            a: 0,
        }),
    );
    let _ = doc.add_child("FormPaint", clear);

    let generator = GeradorSlint;
    let files = generator
        .gerar(&doc, "paint_app", &crawrad_registry::Registry::builtin())
        .expect("must generate successfully");
    let sc = &files
        .iter()
        .find(|a| a.caminho.to_str().unwrap() == "src/FormPaint.designer.rs")
        .expect("designer file")
        .conteudo;

    let background_of = |name: &str| -> String {
        let mut dentro = false;
        for l in sc.lines() {
            if l.contains(&format!("{name} := ")) {
                dentro = true;
            } else if dentro && l.contains("background:") {
                return l.trim().to_string();
            }
        }
        format!("no background found for {name}")
    };

    assert_eq!(
        background_of("pnl_own"),
        "background: #FF0000;",
        "ParentColor off with a real colour must paint that colour"
    );
    // The rule is "do not paint your own colour", not "paint this exact
    // token": which theme surface a control falls back to is its own
    // business, and pinning it here would make the test about the palette.
    let inherited = background_of("pnl_inherit");
    assert!(
        inherited.starts_with("background: Palette."),
        "ParentColor on must let what is behind show through, not paint the control own colour -- got {inherited}"
    );
    // The rule is "do not paint your own colour", not "paint this exact
    // token": which theme surface a control falls back to is its own
    // business, and pinning it here would make the test about the palette.
    let inherited = background_of("pnl_clear");
    assert!(
        inherited.starts_with("background: Palette."),
        "a colour with zero alpha is no colour chosen and must inherit, or the control paints an invisible rectangle over what is behind it -- got {inherited}"
    );
}

#[test]
fn slint_main_rs_runs_app_with_expanded_ui_stack() {
    let code = main_rs("form_main", "FormMain");
    assert!(
        code.contains("crawrad_runtime_slint::run_with_ui_stack("),
        "generated Slint main.rs must route startup through run_with_ui_stack to avoid Windows debug stack overflow (issue #80):\n{code}"
    );
    assert!(code.contains("form_main_designer::app_main();"));
}

fn generate_single_component_designer(class: &str, name: &str, events: &[(&str, &str)]) -> String {
    let mut doc = valid_form_doc();
    let mut node = Node::new(name, class);
    node.set_name(name);
    node.set_rect(Rect::new(10.0, 10.0, 160.0, 40.0));
    for &(event, handler) in events {
        node.events.insert(event.to_string(), handler.to_string());
    }
    let _ = doc.add_child("Form1", node);

    let files = GeradorSlint
        .gerar(
            &doc,
            "lint_gate_app",
            &crawrad_registry::Registry::builtin(),
        )
        .expect("must generate successfully");
    assert_generated_rust_parses(&files, class);

    files
        .into_iter()
        .find(|f| f.caminho.to_str() == Some("src/Form1.designer.rs"))
        .expect("designer file must be emitted")
        .conteudo
}

fn form_with_all_readonly_controls(readonly: bool) -> Document {
    let reg = crawrad_registry::Registry::builtin();
    let mut doc = Document::new("FormReadonly", "Form");
    {
        let form = doc.node_mut("FormReadonly").unwrap();
        form.set_rect(Rect::new(0.0, 0.0, 900.0, 900.0));
        form.set_name("FormReadonly");
        form.set_text("ReadOnly Form");
    }

    let classes: &[(&str, &str)] = &[
        ("CheckBox", "chk_ro"),
        ("CheckListBox", "clb_ro"),
        ("Chips", "chp_ro"),
        ("ColorBox", "col_ro"),
        ("ComboBox", "cbo_ro"),
        ("DateTimePicker", "dtp_ro"),
        ("Edit", "edt_ro"),
        ("Grid", "grd_ro"),
        ("MaskEdit", "msk_ro"),
        ("Memo", "mmo_ro"),
        ("MultiSelect", "msl_ro"),
        ("RadioButton", "rdo_ro"),
        ("RadioGroup", "rgr_ro"),
        ("SpinEdit", "spn_ro"),
        ("Toggle", "tgl_ro"),
        ("TrackBar", "trk_ro"),
    ];

    for (idx, (class, name)) in classes.iter().enumerate() {
        let mut node = reg
            .instantiate(
                class,
                *name,
                Rect::new(10.0, 10.0 + idx as f32 * 45.0, 180.0, 32.0),
            )
            .expect("catalogue instantiates readonly control");
        node.props
            .insert("readonly".to_string(), Value::Bool(readonly));
        if *class == "Chips" {
            node.props
                .insert("removable".to_string(), Value::Bool(true));
        }
        if *class == "SpinEdit" {
            node.props.insert("min_value".to_string(), Value::Int(0));
            node.props.insert("max_value".to_string(), Value::Int(50));
            node.props.insert("value".to_string(), Value::Int(12));
        }
        let _ = doc.add_child("FormReadonly", node);
    }
    doc
}

/// The callback stopped being optional when `readonly` arrived: with no
/// `on_change` it still has to run, because the callback is where a read-only
/// control refuses the change. What an unwired control must not do is call a
/// handler it does not have. CheckListBox and MultiSelect answer this the same
/// way, so they are checked by the same routine.
fn assert_callback_survives_unwired_and_calls_handler_when_wired(
    class: &str,
    name: &str,
    callback: &str,
) {
    let unwired = generate_single_component_designer(class, name, &[]);
    let registration = format!("window.on_{name}_{callback}");
    assert!(
        unwired.contains(&registration),
        "an unwired {class} still registers `{registration}` -- that is where readonly refuses the change:
{unwired}"
    );
    assert!(
        unwired.contains("form.lock()"),
        "the unwired {class} callback locks the form to read `readonly`:
{unwired}"
    );

    let handler = format!("{name}_change");
    let wired = generate_single_component_designer(class, name, &[("on_change", &handler)]);
    assert!(
        wired.contains(&registration),
        "wired {class} must register `{registration}`"
    );
    assert!(
        wired.contains("if let Ok(mut f) = form.lock()"),
        "wired {class} must lock the form"
    );
    assert!(
        wired.contains(&format!("f.form.{handler}();")),
        "wired {class} must invoke its on_change handler"
    );
}

#[test]
fn check_list_box_registers_its_callback_even_unwired_and_emits_handler_when_wired() {
    assert_callback_survives_unwired_and_calls_handler_when_wired(
        "CheckListBox",
        "clb_opts",
        "toggled",
    );
}

#[test]
fn multi_select_registers_its_callback_even_unwired_and_emits_handler_when_wired() {
    assert_callback_survives_unwired_and_calls_handler_when_wired(
        "MultiSelect",
        "mse_tags",
        "clicked",
    );
}

#[test]
fn slint_readonly_refuses_changes_for_check_box_toggle_radio_button_and_radio_group() {
    let doc = form_with_all_readonly_controls(true);
    let reg = crawrad_registry::Registry::builtin();
    let files = GeradorSlint
        .gerar(&doc, "ro_app", &reg)
        .expect("must generate");
    let designer = &files
        .iter()
        .find(|f| f.caminho.to_str().unwrap() == "src/FormReadonly.designer.rs")
        .unwrap()
        .conteudo;

    // CheckBox: two-way `checked` binding + `sync_ui` restore + readonly callback guard.
    assert!(
        designer.contains("in-out property <bool> chk_ro_checked: false;"),
        "CheckBox must declare a root checked property"
    );
    assert!(
        designer.contains("checked <=> root.chk_ro_checked;"),
        "CheckBox must bind checked two-way so sync_ui can snap refused toggles back"
    );
    assert!(
        designer.contains("window.set_chk_ro_checked(app_guard.form.chk_ro.checked);"),
        "CheckBox must push checked in sync_ui"
    );
    assert!(
        designer.contains("&& !f.form.chk_ro.readonly"),
        "CheckBox callback must refuse toggles when readonly is true"
    );

    // Toggle: two-way `checked` binding + `sync_ui` restore + readonly callback guard.
    assert!(
        designer.contains("in-out property <bool> tgl_ro_checked: false;"),
        "Toggle must declare a root checked property"
    );
    assert!(
        designer.contains("checked <=> root.tgl_ro_checked;"),
        "Toggle must bind checked two-way so sync_ui can snap refused toggles back"
    );
    assert!(
        designer.contains("window.set_tgl_ro_checked(app_guard.form.tgl_ro.checked);"),
        "Toggle must push checked in sync_ui"
    );
    assert!(
        designer.contains("&& !f.form.tgl_ro.readonly"),
        "Toggle callback must refuse toggles when readonly is true"
    );

    // RadioButton: dot driven by root property + `sync_ui` + readonly callback guard.
    assert!(
        designer.contains("in-out property <bool> rdo_ro_checked: false;"),
        "RadioButton must declare a root checked property"
    );
    assert!(
        designer.contains("if root.rdo_ro_checked : Rectangle {"),
        "RadioButton dot must bind to root checked property"
    );
    assert!(
        designer.contains("visible: root.rdo_ro_visible;"),
        "RadioButton outer visibility must stay independent of checked state"
    );
    assert!(
        designer.contains("window.set_rdo_ro_checked(app_guard.form.rdo_ro.checked);"),
        "RadioButton must push checked in sync_ui"
    );
    assert!(
        designer.contains("&& !f.form.rdo_ro.readonly"),
        "RadioButton callback must refuse clicks when readonly is true"
    );

    // RadioGroup: dot driven by root property + `sync_ui` + readonly callback guard.
    assert!(
        designer.contains("in-out property <int> rgr_ro_selected_index: -1;"),
        "RadioGroup must declare a root selected_index property"
    );
    assert!(
        designer.contains("if root.rgr_ro_selected_index == 0 : Rectangle {"),
        "RadioGroup option dot must bind to root selected_index property"
    );
    assert!(
        designer.contains("visible: root.rgr_ro_visible;"),
        "RadioGroup outer visibility must stay independent of selected option"
    );
    assert!(
        designer.contains("window.set_rgr_ro_selected_index(idx);"),
        "RadioGroup must push selected_index in sync_ui"
    );
    assert!(
        designer.contains("&& !f.form.rgr_ro.readonly"),
        "RadioGroup callback must refuse selection changes when readonly is true"
    );
}

#[test]
fn splitter_omits_empty_lock_when_unwired_and_emits_handler_when_wired() {
    let unwired = generate_single_component_designer("Splitter", "spl_main", &[]);
    assert!(
        !unwired.contains("window.on_spl_main_moved"),
        "unwired Splitter must not register an empty moved callback:\n{unwired}"
    );
    assert!(
        !unwired.contains("form.lock()"),
        "unwired Splitter must not emit an empty form.lock() guard:\n{unwired}"
    );

    let wired = generate_single_component_designer(
        "Splitter",
        "spl_main",
        &[("on_moved", "spl_main_moved")],
    );
    assert!(
        wired.contains("window.on_spl_main_moved"),
        "wired Splitter must register its moved callback"
    );
    assert!(
        wired.contains("if let Ok(mut f) = form.lock()"),
        "wired Splitter must lock the form"
    );
    assert!(
        wired.contains("f.form.spl_main_moved();"),
        "wired Splitter must invoke its on_moved handler"
    );
}

#[test]
fn category_panel_omits_empty_branches_when_unwired_and_emits_handlers_when_wired() {
    let unwired = generate_single_component_designer("CategoryPanel", "cat_panel", &[]);
    assert!(
        unwired.contains("f.form.cat_panel.collapsed = !f.form.cat_panel.collapsed;"),
        "unwired CategoryPanel must still toggle collapsed state"
    );
    assert!(
        !unwired.contains("if f.form.cat_panel.collapsed"),
        "unwired CategoryPanel must not emit an empty collapsed branch:\n{unwired}"
    );
    assert!(
        !unwired.contains("} else {"),
        "unwired CategoryPanel must not emit an empty else branch:\n{unwired}"
    );

    let only_collapsed = generate_single_component_designer(
        "CategoryPanel",
        "cat_panel",
        &[("on_collapsed", "cat_collapsed")],
    );
    assert!(
        only_collapsed.contains("if f.form.cat_panel.collapsed {"),
        "CategoryPanel with on_collapsed must branch on collapsed"
    );
    assert!(
        only_collapsed.contains("f.form.cat_collapsed();"),
        "CategoryPanel with on_collapsed must invoke the handler"
    );
    assert!(
        !only_collapsed.contains("} else {"),
        "CategoryPanel with only on_collapsed must not emit an empty else branch:\n{only_collapsed}"
    );

    let only_expanded = generate_single_component_designer(
        "CategoryPanel",
        "cat_panel",
        &[("on_expanded", "cat_expanded")],
    );
    assert!(
        only_expanded.contains("if !f.form.cat_panel.collapsed {"),
        "CategoryPanel with only on_expanded must branch on !collapsed"
    );
    assert!(
        only_expanded.contains("f.form.cat_expanded();"),
        "CategoryPanel with on_expanded must invoke the handler"
    );
    assert!(
        !only_expanded.contains("} else {"),
        "CategoryPanel with only on_expanded must not emit an empty else branch:\n{only_expanded}"
    );

    let both = generate_single_component_designer(
        "CategoryPanel",
        "cat_panel",
        &[
            ("on_collapsed", "cat_collapsed"),
            ("on_expanded", "cat_expanded"),
        ],
    );
    assert!(
        both.contains("if f.form.cat_panel.collapsed {"),
        "CategoryPanel with both handlers must emit the if branch"
    );
    assert!(
        both.contains("f.form.cat_collapsed();"),
        "CategoryPanel with both handlers must invoke on_collapsed"
    );
    assert!(
        both.contains("} else {"),
        "CategoryPanel with both handlers must emit the else branch"
    );
    assert!(
        both.contains("f.form.cat_expanded();"),
        "CategoryPanel with both handlers must invoke on_expanded"
    );
}

#[test]
fn color_box_guards_enabled_and_readonly_in_one_let_chain_and_emits_handler_when_wired() {
    // Generated crates use `edition = "2024"`, `rust-version = "1.88"`
    // (`dependencies.rs:292`), so `let` chains are available.
    // Unwired folds the colour lookup into the same chain (nothing follows it,
    // so nesting triggers `clippy::collapsible_if`). Wired keeps the lookup
    // nested BEFORE `on_change` so the handler still fires on a lookup miss.
    let unwired = generate_single_component_designer("ColorBox", "cbx_color", &[]);
    assert!(
        unwired.contains(
            "if let Ok(mut f) = form.lock()\n                    && f.form.cbx_color.enabled\n                    && !f.form.cbx_color.readonly\n                    && let Some((_, c)) = CRAWRAD_STANDARD_COLORS.iter().find(|(n, _)| *n == val.as_str())"
        ),
        "unwired ColorBox must fold lock, guard and lookup into ONE let chain:\n{unwired}"
    );
    assert!(
        !unwired.contains("if let Some((_, c)) = CRAWRAD_STANDARD_COLORS"),
        "unwired ColorBox must not emit a nested if let for the colour lookup:\n{unwired}"
    );
    assert!(
        unwired.contains("f.form.cbx_color.selected = *c;"),
        "unwired ColorBox must still update selected colour"
    );

    let wired = generate_single_component_designer(
        "ColorBox",
        "cbx_color",
        &[("on_change", "cbx_color_change")],
    );
    assert!(
        wired.contains(
            "if let Ok(mut f) = form.lock()\n                    && f.form.cbx_color.enabled\n                    && !f.form.cbx_color.readonly\n                {\n                    if let Some((_, c)) = CRAWRAD_STANDARD_COLORS.iter().find(|(n, _)| *n == val.as_str()) {\n                        f.form.cbx_color.selected = *c;\n                    }\n                    f.form.cbx_color_change();"
        ),
        "wired ColorBox must keep on_change AFTER the colour lookup block so it still fires on a miss:\n{wired}"
    );
}

#[test]
fn check_list_box_folds_lookup_when_unwired_and_keeps_on_change_after_lookup_when_wired() {
    let unwired = generate_single_component_designer("CheckListBox", "clb_opts", &[]);
    assert!(
        unwired.contains(
            "if let Ok(mut f) = form.lock()\n                    && f.form.clb_opts.enabled\n                    && !f.form.clb_opts.readonly\n                    && let Ok(uidx) = usize::try_from(idx)\n                    && let Some(item) = f.form.clb_opts.items.get(uidx).cloned()"
        ),
        "unwired CheckListBox must fold index/item lookup into ONE let chain:\n{unwired}"
    );
    assert!(
        !unwired.contains("if let Ok(uidx) = usize::try_from(idx)"),
        "unwired CheckListBox must not emit a nested if let for idx:\n{unwired}"
    );

    let wired = generate_single_component_designer(
        "CheckListBox",
        "clb_opts",
        &[("on_change", "clb_opts_change")],
    );
    assert!(
        wired.contains(
            "if let Ok(mut f) = form.lock()\n                    && f.form.clb_opts.enabled\n                    && !f.form.clb_opts.readonly\n                {\n                    if let Ok(uidx) = usize::try_from(idx)\n                        && let Some(item) = f.form.clb_opts.items.get(uidx).cloned()"
        ),
        "wired CheckListBox must keep index/item lookup nested inside the enabled/readonly guard:\n{wired}"
    );
    let lookup_pos = wired
        .find("if let Ok(uidx) = usize::try_from(idx)")
        .expect("lookup block");
    let call_pos = wired
        .find("                    }\n                    f.form.clb_opts_change();")
        .expect("on_change immediately after lookup block");
    assert!(
        call_pos > lookup_pos,
        "wired CheckListBox must invoke on_change after closing the lookup block so it fires on a miss"
    );
}

#[test]
fn spin_edit_folds_parse_sync_and_step_guards_into_let_chains() {
    for events in [&[][..], &[("on_change", "spn_qty_change")][..]] {
        let designer = generate_single_component_designer("SpinEdit", "spn_qty", events);
        assert!(
            designer.contains(
                "if let Ok(mut f) = form.lock()\n                    && f.form.spn_qty.enabled\n                    && f.form.spn_qty.editor_enabled\n                    && !f.form.spn_qty.readonly\n                    && let Ok(v) = val.trim().parse::<i64>()"
            ),
            "SpinEdit edited callback must fold parse into the outer let chain:\n{designer}"
        );
        assert!(
            !designer.contains("if let Ok(v) = val.trim().parse::<i64>()"),
            "SpinEdit edited callback must not emit a nested parse if let:\n{designer}"
        );
        assert!(
            designer
                .contains("if parsed\n                    && let Some(window) = weak.upgrade()"),
            "SpinEdit edited callback must fold `if parsed` and `weak.upgrade()` into one let chain:\n{designer}"
        );
        assert_eq!(
            designer
                .matches(
                    "if let Ok(mut f) = form.lock()\n                    && f.form.spn_qty.enabled\n                    && !f.form.spn_qty.readonly"
                )
                .count(),
            2,
            "SpinEdit up and down callbacks must each fold lock, enabled and readonly into one let chain:\n{designer}"
        );
        assert!(
            !designer.contains("if let Ok(mut f) = form.lock() {"),
            "SpinEdit step callbacks must not emit a nested lock block:\n{designer}"
        );
        if !events.is_empty() {
            assert_eq!(
                designer
                    .matches("if f.form.spn_qty.value != before {\n                    f.form.spn_qty_change();\n                    }")
                    .count(),
                3,
                "wired SpinEdit must keep on_change inside `value != before` in edited, up and down:\n{designer}"
            );
        }
    }
}

#[test]
fn slint_readonly_refuses_changes_for_combo_color_box_chips_check_list_box_multi_select_and_grid() {
    let doc = form_with_all_readonly_controls(true);
    let reg = crawrad_registry::Registry::builtin();
    let files = GeradorSlint
        .gerar(&doc, "ro_app", &reg)
        .expect("must generate");
    let designer = &files
        .iter()
        .find(|f| f.caminho.to_str().unwrap() == "src/FormReadonly.designer.rs")
        .unwrap()
        .conteudo;

    // ComboBox: two-way current-index + `sync_ui` restore + readonly guard.
    assert!(
        designer.contains("current-index <=> root.cbo_ro_current_index;"),
        "ComboBox must bind current-index two-way so sync_ui restores refused selections"
    );
    assert!(
        designer.contains("window.set_cbo_ro_current_index(idx);"),
        "ComboBox must push current-index in sync_ui"
    );
    assert!(
        designer.contains("&& !f.form.cbo_ro.readonly"),
        "ComboBox callback must refuse selection changes when readonly is true"
    );

    // ColorBox has no ComboBox any more -- it is a hand-built field plus a
    // PopupWindow, so swatch, label and chevron sit on ONE surface. There is
    // no `current-index` to bind; the guard in the callback is what refuses.
    assert!(
        designer.contains("&& !f.form.col_ro.readonly"),
        "ColorBox callback must refuse color changes when readonly is true"
    );

    // Chips: reactive item_index + readonly guard on BOTH selected and removed callbacks.
    assert!(
        designer.contains("background: index == root.chp_ro_item_index ?"),
        "Chips highlight must bind to root item_index"
    );
    assert!(
        designer.contains("window.set_chp_ro_item_index(app_guard.form.chp_ro.item_index as i32);"),
        "Chips must push item_index in sync_ui"
    );
    assert_eq!(
        designer.matches("&& !f.form.chp_ro.readonly").count(),
        2,
        "Chips must guard BOTH selected and removed callbacks against readonly"
    );

    // CheckListBox: in-place markup toggle revert + Rust readonly guard.
    assert!(
        designer.contains(
            "toggled => { if (root.clb_ro_readonly) { self.checked = !self.checked; } else { root.clb_ro_toggled(0, self.checked); } }"
        ),
        "CheckListBox inner CheckBoxes must revert visual toggle when readonly is true"
    );
    assert!(
        designer.contains("&& !f.form.clb_ro.readonly"),
        "CheckListBox Rust callback must refuse mutations when readonly is true"
    );

    // MultiSelect: readonly guard in click callback.
    assert!(
        designer.contains("&& !f.form.msl_ro.readonly"),
        "MultiSelect callback must refuse clicks when readonly is true"
    );

    // Grid: readonly guard in cell_selected callback.
    assert!(
        designer.contains("&& !f.form.grd_ro.readonly"),
        "Grid cell_selected callback must refuse selection/mutations when readonly is true"
    );
}

#[test]
fn slint_readonly_handles_date_time_picker_spin_edit_and_track_bar() {
    let doc = form_with_all_readonly_controls(true);
    let reg = crawrad_registry::Registry::builtin();
    let files = GeradorSlint
        .gerar(&doc, "ro_app", &reg)
        .expect("must generate");
    let designer = &files
        .iter()
        .find(|f| f.caminho.to_str().unwrap() == "src/FormReadonly.designer.rs")
        .unwrap()
        .conteudo;

    // DateTimePicker: native `read-only` bound on inner `TextInput` + Rust guard.
    assert!(
        designer.contains("read-only: root.dtp_ro_readonly;"),
        "DateTimePicker inner TextInput must bind read-only to root readonly property"
    );
    assert!(
        designer.contains("&& !f.form.dtp_ro.readonly"),
        "DateTimePicker edited callback must also refuse mutations when readonly is true"
    );

    // SpinEdit does NOT use Slint's `SpinBox`: its outer element is a
    // hand-built `Rectangle` with an inner `TextInput`, which DOES take
    // `read-only`. So here readonly is declarative, not a refusal in the
    // callback -- and `editor_enabled` folds into the same property.
    assert!(
        designer.contains("in-out property <bool> spn_ro_read_only: true;"),
        "SpinEdit must declare a read-only property carrying the designer value"
    );
    assert!(
        designer.contains(
            "window.set_spn_ro_read_only(app_guard.form.spn_ro.readonly || !app_guard.form.spn_ro.editor_enabled);"
        ),
        "SpinEdit must push read-only in sync_ui, folding in editor_enabled"
    );
    assert!(
        designer.contains("&& !f.form.spn_ro.readonly"),
        "SpinEdit edited callback must also refuse edits when readonly is true"
    );

    // TrackBar: Slider has no read-only property; bind value two-way, guard & restore.
    assert!(
        designer.contains("in-out property <float> trk_ro_value: 0.0;"),
        "TrackBar must declare a root value property"
    );
    assert!(
        designer.contains("value <=> root.trk_ro_value;"),
        "TrackBar Slider must bind value two-way so sync_ui can snap refused drags back"
    );
    assert!(
        designer.contains("window.set_trk_ro_value(app_guard.form.trk_ro.position as f32);"),
        "TrackBar must push position in sync_ui"
    );
    assert!(
        designer.contains("&& !f.form.trk_ro.readonly"),
        "TrackBar changed callback must refuse changes when readonly is true"
    );
}
