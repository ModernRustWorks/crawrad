use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crawrad_ir::{Document, Rect};
use crawrad_registry::Registry;

use crate::{AlvoGerador, MobileScope, ProjectForms, ProjectGeneration, escrever};

fn temp_dir(label: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "crawrad_project_forms_{}_{}_{}",
        std::process::id(),
        n,
        label
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("create src dir");
    dir
}

fn make_form(name: &str, title: &str) -> Document {
    let mut doc = Document::new(name, "Form");
    let root = doc.node_mut(name).expect("root exists");
    root.set_rect(Rect::new(0.0, 0.0, 480.0, 320.0));
    root.set_name(name);
    root.set_text(title);
    doc
}

fn save_form(dir: &Path, doc: &Document) {
    let name = doc.root.as_str();
    doc.save(dir.join("src").join(format!("{name}.crawform")))
        .expect("save crawform");
}

fn read_main(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("src/main.rs")).expect("read main.rs")
}

fn find_file<'a>(files: &'a [crate::Arquivo], rel: &str) -> &'a crate::Arquivo {
    files
        .iter()
        .find(|f| f.caminho == Path::new(rel))
        .unwrap_or_else(|| panic!("missing generated file {rel}"))
}

#[test]
fn single_form_is_byte_identical_with_project_forms() {
    let reg = Registry::builtin();
    let doc = make_form("form_main", "Main");
    let single = ProjectForms::single("form_main");

    for &target in AlvoGerador::TODOS {
        let generator = target.create_generator();
        let baseline = generator.gerar(&doc, "app", &reg).expect("gerar");
        let via_project = generator
            .generate_for_project(
                &doc,
                &ProjectGeneration {
                    crate_name: "app",
                    registry: &reg,
                    bases: &[],
                    is_base: false,
                    project_forms: &single,
                    main_doc: None,
                },
            )
            .expect("generate_for_project");
        assert_eq!(
            baseline,
            via_project,
            "{}: single form output must be byte-identical",
            target.alvo_curto()
        );
    }
}

#[test]
fn two_forms_generated_in_either_order_give_same_main_rs_opening_form_main() {
    let reg = Registry::builtin();
    let main_doc = make_form("form_main", "Main Window");
    let order_doc = make_form("form_order", "Order Window");

    for &target in AlvoGerador::TODOS {
        let generator = target.create_generator();

        let dir_a = temp_dir(&format!("order_a_{}", target.alvo_curto()));
        save_form(&dir_a, &main_doc);
        save_form(&dir_a, &order_doc);

        let pf_a1 = ProjectForms::resolve_in(&dir_a, "form_main");
        let f_a1 = generator
            .generate_for_project(
                &main_doc,
                &ProjectGeneration {
                    crate_name: "app",
                    registry: &reg,
                    bases: &[],
                    is_base: false,
                    project_forms: &pf_a1,
                    main_doc: None,
                },
            )
            .expect("gen main");
        escrever(&dir_a, &f_a1).expect("write main");
        let pf_a2 = ProjectForms::resolve_in(&dir_a, "form_order");
        let f_a2 = generator
            .generate_for_project(
                &order_doc,
                &ProjectGeneration {
                    crate_name: "app",
                    registry: &reg,
                    bases: &[],
                    is_base: false,
                    project_forms: &pf_a2,
                    main_doc: Some(&main_doc),
                },
            )
            .expect("gen order");
        escrever(&dir_a, &f_a2).expect("write order");

        let dir_b = temp_dir(&format!("order_b_{}", target.alvo_curto()));
        save_form(&dir_b, &main_doc);
        save_form(&dir_b, &order_doc);

        let pf_b1 = ProjectForms::resolve_in(&dir_b, "form_order");
        let f_b1 = generator
            .generate_for_project(
                &order_doc,
                &ProjectGeneration {
                    crate_name: "app",
                    registry: &reg,
                    bases: &[],
                    is_base: false,
                    project_forms: &pf_b1,
                    main_doc: Some(&main_doc),
                },
            )
            .expect("gen order first");
        escrever(&dir_b, &f_b1).expect("write order first");
        let pf_b2 = ProjectForms::resolve_in(&dir_b, "form_main");
        let f_b2 = generator
            .generate_for_project(
                &main_doc,
                &ProjectGeneration {
                    crate_name: "app",
                    registry: &reg,
                    bases: &[],
                    is_base: false,
                    project_forms: &pf_b2,
                    main_doc: None,
                },
            )
            .expect("gen main second");
        escrever(&dir_b, &f_b2).expect("write main second");

        let main_a = read_main(&dir_a);
        let main_b = read_main(&dir_b);
        assert_eq!(
            main_a,
            main_b,
            "{}: main.rs must match regardless of generation order",
            target.alvo_curto()
        );
        assert!(main_a.contains("mod form_main;"));
        assert!(main_a.contains("mod form_order;"));
        assert!(main_a.contains("pub mod form_main_designer;"));
        assert!(main_a.contains("pub mod form_order_designer;"));

        if target == AlvoGerador::Egui {
            assert!(main_a.contains("use form_main_designer::FormMain;"));
            assert!(!main_a.contains("use form_order_designer::"));
        } else {
            assert!(main_a.contains("form_main_designer::app_main();"));
            assert!(!main_a.contains("form_order_designer::app_main();"));
        }

        if target == AlvoGerador::Makepad {
            let main_designer = std::fs::read_to_string(dir_a.join("src/form_main.designer.rs"))
                .expect("read form_main designer");
            let order_designer = std::fs::read_to_string(dir_a.join("src/form_order.designer.rs"))
                .expect("read form_order designer");
            assert!(main_designer.contains("app_main!(App);"));
            assert!(!order_designer.contains("app_main!(App);"));
        }

        let _ = std::fs::remove_dir_all(&dir_a);
        let _ = std::fs::remove_dir_all(&dir_b);
    }
}

#[test]
fn manifest_main_form_wins_and_missing_main_form_falls_back() {
    let dir = temp_dir("resolve_order");
    save_form(&dir, &make_form("form_alpha", "Alpha"));
    save_form(&dir, &make_form("form_main", "Main"));
    save_form(&dir, &make_form("form_order", "Order"));

    // 1. main_form in Cargo.toml wins over form_main and existing main.rs.
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[package.metadata.crawrad]\nmain_form = \"form_order\"\n",
    )
    .expect("write Cargo.toml");
    std::fs::write(
        dir.join("src/main.rs"),
        "fn main() {\n    form_alpha_designer::app_main();\n}\n",
    )
    .expect("write main.rs");

    let resolved = ProjectForms::resolve_in(&dir, "form_alpha");
    assert_eq!(resolved.main, "form_order");
    assert_eq!(
        resolved.forms,
        vec!["form_order", "form_alpha", "form_main"]
    );

    // 2. Missing main_form falls back to form_main before existing main.rs.
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[package.metadata.crawrad]\nmain_form = \"form_deleted\"\n",
    )
    .expect("write Cargo.toml");
    let resolved = ProjectForms::resolve_in(&dir, "form_alpha");
    assert_eq!(resolved.main, "form_main");

    // 3. When form_main is absent, existing main.rs is used if that form exists.
    std::fs::remove_file(dir.join("src/form_main.crawform")).expect("delete form_main");
    let resolved = ProjectForms::resolve_in(&dir, "form_order");
    assert_eq!(resolved.main, "form_alpha");

    // 4. When existing main.rs also names a deleted form, falls back to first sorted form.
    std::fs::write(
        dir.join("src/main.rs"),
        "fn main() {\n    form_deleted_designer::app_main();\n}\n",
    )
    .expect("write main.rs");
    let resolved = ProjectForms::resolve_in(&dir, "form_order");
    assert_eq!(resolved.main, "form_alpha");
    assert_eq!(resolved.forms, vec!["form_alpha", "form_order"]);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn damaged_project_heals_main_rs_back_to_form_main() {
    let reg = Registry::builtin();
    let dir = temp_dir("damaged_project");
    let main_doc = make_form("form_main", "Main");
    let order_doc = make_form("form_order", "Order");
    save_form(&dir, &main_doc);
    save_form(&dir, &order_doc);

    // Simulate a project already damaged by #318: main.rs only opens form_order.
    std::fs::write(
        dir.join("src/main.rs"),
        "mod form_order;\n#[path = \"form_order.designer.rs\"]\npub mod form_order_designer;\nfn main() {\n    form_order_designer::app_main();\n}\n",
    )
    .expect("write damaged main.rs");

    let pf = ProjectForms::resolve_in(&dir, "form_order");
    assert_eq!(pf.main, "form_main");
    assert_eq!(pf.forms, vec!["form_main", "form_order"]);

    let files = AlvoGerador::Slint
        .create_generator()
        .generate_for_project(
            &order_doc,
            &ProjectGeneration {
                crate_name: "app",
                registry: &reg,
                bases: &[],
                is_base: false,
                project_forms: &pf,
                main_doc: Some(&main_doc),
            },
        )
        .expect("generate order");
    escrever(&dir, &files).expect("write");

    let main_rs = read_main(&dir);
    assert!(main_rs.contains("mod form_main;"));
    assert!(main_rs.contains("mod form_order;"));
    assert!(main_rs.contains("form_main_designer::app_main();"));
    assert!(!main_rs.contains("form_order_designer::app_main();"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rename_updates_main_form_in_manifest_and_user_file() {
    let reg = Registry::builtin();
    let dir = temp_dir("rename_main_form");
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[package.metadata.crawrad]\nmain_form = \"form_order\"\n",
    )
    .expect("write Cargo.toml");

    let main_doc = make_form("form_main", "Main");
    let order_doc = make_form("form_order", "Order");
    save_form(&dir, &main_doc);
    save_form(&dir, &order_doc);

    let generator = AlvoGerador::Slint.create_generator();
    for doc in [&main_doc, &order_doc] {
        let pf = ProjectForms::resolve_in(&dir, &doc.root);
        let files = generator
            .generate_for_project(
                doc,
                &ProjectGeneration {
                    crate_name: "app",
                    registry: &reg,
                    bases: &[],
                    is_base: false,
                    project_forms: &pf,
                    main_doc: None,
                },
            )
            .expect("generate initial");
        escrever(&dir, &files).expect("write initial");
    }

    // Rename form_order -> form_checkout on disk (simulating form_file::save).
    let checkout_doc = make_form("form_checkout", "Checkout");
    std::fs::remove_file(dir.join("src/form_order.crawform")).expect("remove old crawform");
    save_form(&dir, &checkout_doc);

    crate::update_manifest_main_form(&dir, "form_order", "form_checkout").expect("update manifest");
    let pf = ProjectForms::resolve_in(&dir, "form_checkout");
    assert_eq!(pf.main, "form_checkout");
    let files = generator
        .generate_for_project(
            &checkout_doc,
            &ProjectGeneration {
                crate_name: "app",
                registry: &reg,
                bases: &[],
                is_base: false,
                project_forms: &pf,
                main_doc: None,
            },
        )
        .expect("generate renamed");
    let report = escrever(&dir, &files).expect("write renamed");

    assert_eq!(
        report.renomeados,
        vec![(
            PathBuf::from("src/form_order.rs"),
            PathBuf::from("src/form_checkout.rs")
        )]
    );
    assert!(dir.join("src/form_checkout.rs").is_file());
    assert!(!dir.join("src/form_order.designer.rs").exists());
    let manifest = std::fs::read_to_string(dir.join("Cargo.toml")).expect("read manifest");
    assert!(manifest.contains("main_form = \"form_checkout\""));
    let main_rs = read_main(&dir);
    assert!(main_rs.contains("form_checkout_designer::app_main();"));
    assert!(!main_rs.contains("form_order"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn deleting_main_form_falls_back_and_never_declares_missing_module() {
    let reg = Registry::builtin();
    let dir = temp_dir("delete_main");
    let main_doc = make_form("form_main", "Main");
    let order_doc = make_form("form_order", "Order");
    save_form(&dir, &main_doc);
    save_form(&dir, &order_doc);

    let generator = AlvoGerador::Egui.create_generator();
    let pf = ProjectForms::resolve_in(&dir, "form_main");
    let files = generator
        .generate_for_project(
            &main_doc,
            &ProjectGeneration {
                crate_name: "app",
                registry: &reg,
                bases: &[],
                is_base: false,
                project_forms: &pf,
                main_doc: None,
            },
        )
        .expect("generate main");
    escrever(&dir, &files).expect("write main");

    // Delete form_main.crawform, leaving only form_order.
    std::fs::remove_file(dir.join("src/form_main.crawform")).expect("delete form_main");
    let pf_after = ProjectForms::resolve_in(&dir, "form_order");
    assert_eq!(pf_after.main, "form_order");
    assert_eq!(pf_after.forms, vec!["form_order"]);

    let files_after = generator
        .generate_for_project(
            &order_doc,
            &ProjectGeneration {
                crate_name: "app",
                registry: &reg,
                bases: &[],
                is_base: false,
                project_forms: &pf_after,
                main_doc: None,
            },
        )
        .expect("generate order after delete");
    escrever(&dir, &files_after).expect("write order after delete");

    let main_rs = read_main(&dir);
    assert!(!main_rs.contains("form_main"));
    assert!(main_rs.contains("use form_order_designer::FormOrder;"));
    assert!(!dir.join("src/form_main.designer.rs").exists());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mobile_lib_rs_lists_all_forms() {
    let reg = Registry::builtin();
    let doc = make_form("form_main", "Main");
    let pf = ProjectForms {
        forms: vec!["form_main".to_string(), "form_order".to_string()],
        main: "form_main".to_string(),
    };
    let _mobile = MobileScope::new(Some("my_phone".to_string()));
    let files = AlvoGerador::Makepad
        .create_generator()
        .generate_for_project(
            &doc,
            &ProjectGeneration {
                crate_name: "my-phone",
                registry: &reg,
                bases: &[],
                is_base: false,
                project_forms: &pf,
                main_doc: None,
            },
        )
        .expect("mobile generation");

    let lib_rs = find_file(&files, "src/lib.rs");
    assert!(lib_rs.conteudo.contains("mod form_main;"));
    assert!(lib_rs.conteudo.contains("pub mod form_main_designer;"));
    assert!(lib_rs.conteudo.contains("mod form_order;"));
    assert!(lib_rs.conteudo.contains("pub mod form_order_designer;"));

    let main_rs = find_file(&files, "src/main.rs");
    assert!(
        main_rs
            .conteudo
            .contains("my_phone::form_main_designer::app_main();")
    );
}
