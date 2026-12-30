use crate::creation::{has_features, missing_dependencies};
use crawrad_codegen::Dependencia;

#[test]
fn missing_dependencies_skips_present_and_keeps_absent() {
    let manifest = r#"
[package]
name = "demo"
version = "0.1.0"
edition = "2024"

[dependencies]
makepad-widgets = "1.0.0"
crawrad-runtime.workspace = true

[dev-dependencies]
crawrad-runtime-makepad = "0.1"
"#;
    let deps = vec![
        Dependencia::registro("makepad-widgets", "1.0.0"),
        Dependencia::registro("crawrad-runtime", "0.1.0"),
        Dependencia::registro("crawrad-runtime-makepad", "0.1.0"),
    ];

    let missing = missing_dependencies(manifest, deps);
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].nome(), "crawrad-runtime-makepad");
}

#[test]
fn dependency_named_inside_another_line_is_not_present() {
    let manifest = r#"
[dependencies]
other-crate = { version = "1.0", features = ["makepad-widgets"] }
"#;
    let deps = vec![Dependencia::registro("makepad-widgets", "1.0.0")];

    let missing = missing_dependencies(manifest, deps);
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].nome(), "makepad-widgets");
}

#[test]
fn table_header_dependency_is_detected_as_present() {
    let manifest = r#"
[dependencies.makepad-widgets]
version = "1.0"
"#;
    let deps = vec![Dependencia::registro("makepad-widgets", "1.0.0")];

    let missing = missing_dependencies(manifest, deps);
    assert!(missing.is_empty());
}

#[test]
fn the_first_form_is_form_main_then_the_first_free_number() {
    let dir = std::env::temp_dir().join("crawrad-test-new-form-name");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let name = || crate::creation::new_form_name(&dir);
    assert_eq!(name(), ("form_main".to_string(), "FormMain".to_string()));
    std::fs::write(dir.join("form_main.crawform"), "{}").unwrap();
    assert_eq!(name(), ("form_1".to_string(), "Form1".to_string()));
    std::fs::write(dir.join("form_1.crawform"), "{}").unwrap();
    assert_eq!(name(), ("form_2".to_string(), "Form2".to_string()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn create_form_file_creates_valid_form() {
    let dir = std::env::temp_dir().join("crawrad-test-create-form");
    let _ = std::fs::remove_dir_all(&dir);
    let reg = crawrad_registry::Registry::builtin();
    let created = crate::creation::create_form_file(&dir, &reg).unwrap();
    assert!(created.path.ends_with("form_main.crawform"));
    assert!(created.path.exists());
    // Not inside a crate's `src/`, so there is nowhere to generate into — and the
    // phrase says so instead of leaving the missing code unexplained.
    assert!(
        created
            .warning
            .as_deref()
            .is_some_and(|w| w.contains("not inside a crate")),
        "a form with nowhere to generate said nothing about it: {:?}",
        created.warning
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A new form is born with its `.rs`, exactly as a new project's form is.
///
/// Until 27/11/2026 this wrote the `.crawform` alone: `cargo` never saw the form,
/// the Explorer had no unit to list, and the only way to make the form real was to
/// find `Generate` — which nothing on screen said was needed. Found by creating a
/// form in the Store build and watching it not appear in the tree.
#[test]
fn a_new_form_is_born_with_its_generated_code() {
    let root = std::env::temp_dir().join(format!("crawrad-form-codegen-{}", std::process::id()));
    let src = root.join("src");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&src).expect("the src folder");
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]
name = \"my_app\"
version = \"0.1.0\"
edition = \"2021\"
",
    )
    .expect("the manifest");

    let reg = crawrad_registry::Registry::builtin();
    let created = crate::creation::create_form_file(&src, &reg).expect("the form");
    assert_eq!(created.warning, None, "generation reported a problem");

    let stem = created
        .path
        .file_stem()
        .and_then(|s| s.to_str())
        .expect("the form's name")
        .to_string();
    let unit = src.join(format!("{stem}.rs"));
    let designer = src.join(format!("{stem}{}", crawrad_codegen::SUFIXO_GERADO));
    assert!(
        unit.exists(),
        "the form has no `{stem}.rs`: cargo cannot see it and the Explorer has nothing to list"
    );
    assert!(
        designer.exists(),
        "the form has no `{stem}{}`",
        crawrad_codegen::SUFIXO_GERADO
    );
    // The generated file is about THIS form, not an empty shell.
    let drawn = std::fs::read_to_string(&designer).expect("the generated file");
    assert!(
        drawn.contains(&stem) || drawn.contains("Form"),
        "the generated file does not mention the form it was generated from"
    );

    let _ = std::fs::remove_dir_all(&root);
}

/// Opening or running a project must not rewrite a path dependency the user
/// already wrote: a present `crawrad-binding` is not asked for again.
#[test]
fn present_path_dependency_is_not_added_again() {
    let manifest = r#"
[dependencies]
crawrad-binding = { path = "../../../crates/crawrad-binding", features = ["rusqlite"] }
datagrid = { version = "0.1.0", path = "../../../components/datagrid" }
"#;
    let deps = vec![
        Dependencia::caminho("crawrad-binding", "/x/crawrad-binding").with_features(&["rusqlite"]),
        Dependencia::caminho("datagrid", "/x/datagrid"),
        Dependencia::caminho("datagrid-sql", "/x/datagrid-sql"),
    ];

    let missing = missing_dependencies(manifest, deps);
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].nome(), "datagrid-sql");
}

/// A form that changes from one server to another needs the driver of the second.
#[test]
fn a_driver_is_asked_for_until_the_project_has_it() {
    let dep = Dependencia::caminho("portadb", "/x/portadb").with_features(&["sqlx-mysql"]);
    assert!(!has_features("[dependencies]\n", &dep));
    assert!(!has_features("[dependencies]\nportadb = \"0.1\"\n", &dep));
    let other = "[dependencies]\nportadb = { path = \"p\", features = [\"sqlx-postgres\"] }\n";
    assert!(!has_features(other, &dep));
    let both =
        "[dependencies.portadb]\npath = \"p\"\nfeatures = [\"sqlx-postgres\", \"sqlx-mysql\"]\n";
    assert!(has_features(both, &dep));
}

/// THE REPRODUCTION OF THE BETA REPORT, as a test.
///
/// The report was: creating `form_1.crawform` produced neither
/// `form_1.designer.rs` nor `form_1.rs`, the Explorer read
/// `2 not generated yet · 1 stale`, and `form_main.designer.rs` went stale with
/// it. Nobody had covered this path: the one existing test creates a form with
/// nowhere to generate into and asserts the explanation, so the REAL case — a
/// form created inside a member's `src/`, which is what the Explorer does — ran
/// in production without a single assertion over it.
#[test]
fn a_second_form_is_born_generated_and_leaves_the_first_alone() {
    let base = std::env::temp_dir().join("crawrad-test-second-form");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).expect("the temporary folder must be creatable");
    let member = crate::project_template::create_or_add(
        None,
        &base,
        "twoforms",
        "gui_app",
        false,
        crawrad_codegen::AlvoGerador::Makepad,
    )
    .expect("a gui project must be producible");
    let src = member.join("src");
    let first_generated = src.join(format!("form_main{}", crawrad_codegen::SUFIXO_GERADO));
    assert!(
        first_generated.exists(),
        "the project was born without its own generated form, so this test is \
         measuring the wrong thing: {}",
        first_generated.display()
    );
    let before_generated =
        std::fs::read_to_string(&first_generated).expect("the first form's code must be readable");
    // The USER's file matters more than the generated one: the generated file can
    // be rebuilt from the document, and the hand-written one cannot.
    let first_handwritten = src.join("form_main.rs");
    let before_handwritten = std::fs::read_to_string(&first_handwritten).ok();
    assert!(
        before_handwritten.is_some(),
        "the project was born without the first form's hand-written file: {}",
        first_handwritten.display()
    );

    let reg = crawrad_registry::Registry::builtin();
    let created = crate::creation::create_form_file(&src, &reg)
        .expect("a form inside a member's src/ must be creatable");
    assert_eq!(
        created.warning, None,
        "a form created inside a member's src/ has somewhere to generate into, \
         so there is nothing to warn about"
    );

    // 1. THE NEW FORM'S OWN CODE MUST EXIST. This is the report's first half.
    let stem = created
        .path
        .file_stem()
        .and_then(|s| s.to_str())
        .expect("the created form has a name")
        .to_string();
    let generated = src.join(format!("{stem}{}", crawrad_codegen::SUFIXO_GERADO));
    assert!(
        generated.exists(),
        "the form was created but its code was not: {}",
        generated.display()
    );

    // 2. THE FIRST FORM'S CODE MUST SURVIVE. This is the report's second half:
    // generation runs from the NEW document alone, so anything it writes for the
    // whole project is written as though the project had one form.
    assert!(
        first_generated.exists(),
        "generating the second form deleted the first form's code: {}",
        first_generated.display()
    );
    assert_eq!(
        std::fs::read_to_string(&first_generated).ok().as_deref(),
        Some(before_generated.as_str()),
        "generating the second form rewrote the first form's code, which is how it \
         went stale in the beta report"
    );

    // 3. THE FIRST FORM'S HAND-WRITTEN FILE MUST SURVIVE TOO. The rename migration
    // reads one new base plus one old base as a rename and moves this file onto the
    // new name, which loses the person's own code with no way back.
    assert_eq!(
        std::fs::read_to_string(&first_handwritten).ok(),
        before_handwritten,
        "creating a second form moved or rewrote the first form's hand-written file: {}",
        first_handwritten.display()
    );

    let _ = std::fs::remove_dir_all(&base);
}

/// The file an agent's `project.create_form` left had a struct of its own and
/// no import of the form's type: the project stopped compiling (#431).
#[test]
fn a_form_created_by_name_has_the_code_of_any_other_form() {
    let root = std::env::temp_dir().join(format!("crawrad_named_form_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let src = root.join("my_app/src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(
        root.join("my_app/Cargo.toml"),
        "[package]\nname = \"my_app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();

    let (path, _) = crate::creation::create_named_form(&src, "FormRecord").expect("the form");
    assert_eq!(path, src.join("form_record.crawform"));
    let code = std::fs::read_to_string(src.join("form_record.rs")).expect("its code");
    assert!(
        code.contains("use crate::form_record_designer::*;"),
        "{code}"
    );
    assert!(code.contains("impl FormRecord {"), "{code}");

    std::fs::write(src.join("form_record.rs"), "// mine").unwrap();
    for name in ["form_record", "2nd", "my form", ""] {
        assert!(
            crate::creation::create_named_form(&src, name).is_err(),
            "{name:?}"
        );
    }
    assert_eq!(
        std::fs::read_to_string(src.join("form_record.rs")).unwrap(),
        "// mine"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_form_is_refused_in_a_game_and_nothing_is_written() {
    let dir = std::env::temp_dir().join(format!("crawrad_game_form_{}", std::process::id()));
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"game\"\n").unwrap();
    std::fs::write(dir.join("game.crawflow"), "{}").unwrap();
    std::fs::write(src.join("main.rs"), "fn main() {}\n").unwrap();
    let reg = crawrad_registry::Registry::builtin();

    let refused = crate::creation::create_form_file(&src, &reg).err();
    let named = crate::creation::create_named_form(&src, "FormScore").err();

    assert_eq!(refused.as_deref(), Some(crate::creation::NO_FORM_IN_A_GAME));
    assert_eq!(named, refused);
    let left: Vec<_> = std::fs::read_dir(&src)
        .unwrap()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    assert_eq!(left, ["main.rs"]);
    assert_eq!(
        std::fs::read_to_string(src.join("main.rs")).unwrap(),
        "fn main() {}\n"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
