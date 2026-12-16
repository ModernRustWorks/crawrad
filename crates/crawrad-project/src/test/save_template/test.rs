use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crawrad_ir::{Document, Node, Value};

use super::*;
use crate::cargo_template::CargoTemplate;

struct TempGuard(PathBuf);

impl TempGuard {
    fn new(prefix: &str) -> Self {
        Self(crate::fixture::folder(prefix))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write_form(path: &Path, title: &str, db_url: Option<&str>) {
    let mut doc = Document::new("FormMain", "Form");
    if let Some(root) = doc.node_mut(&doc.root.clone()) {
        root.props
            .insert("text".to_string(), Value::Str(title.to_string()));
    }
    if let Some(url) = db_url {
        let mut conn = Node::new("Conn1", "Connection");
        conn.props
            .insert("url".to_string(), Value::Str(url.to_string()));
        doc.add_child(&doc.root.clone(), conn).unwrap();
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    doc.save(path).unwrap();
}

#[test]
fn round_trip_save_and_generate() {
    let guard = TempGuard::new("save-tpl-roundtrip");
    let proj = guard.path().join("acme_app");
    let store = guard.path().join("store");
    let dest = guard.path().join("other_app");

    std::fs::create_dir_all(proj.join("src")).unwrap();
    std::fs::create_dir_all(proj.join("target/debug")).unwrap();
    std::fs::write(proj.join("target/debug/artifact.bin"), b"ignored").unwrap();
    std::fs::write(
        proj.join("Cargo.toml"),
        "[package]\nname = \"acme_app\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(
        proj.join("src/main.rs"),
        "fn main() {\n    println!(\"acme_app says hi\");\n    let raw = \"{{keep_me}}\";\n}\n",
    )
    .unwrap();
    write_form(&proj.join("src/form_main.crawform"), "Acme", None);

    let req = SaveRequest {
        name: "Acme Starter".to_string(),
        category: "Desktop".to_string(),
        description: "Saved from acme_app".to_string(),
        values: vec![
            (
                "acme_app".to_string(),
                "project-name".to_string(),
                "the project name (always)".to_string(),
            ),
            (
                "Acme".to_string(),
                "window_title".to_string(),
                "Window title?".to_string(),
            ),
        ],
    };

    let report = save_as_template(&proj, &store, &req).unwrap();
    assert_eq!(report.id, "acme-starter");
    assert_eq!(report.folder, store.join("acme-starter"));
    assert_eq!(report.files, 3);
    assert_eq!(report.questions, 1);
    assert!(!report.folder.join("target").exists());

    let tpl = CargoTemplate::open(&report.folder).unwrap();
    let mut answers = BTreeMap::new();
    answers.insert("window_title".to_string(), "Other".to_string());
    tpl.generate(&dest, "other_app", &answers).unwrap();

    let cargo_toml = std::fs::read_to_string(dest.join("Cargo.toml")).unwrap();
    assert!(cargo_toml.contains("name = \"other_app\""), "{cargo_toml}");

    let main_rs = std::fs::read_to_string(dest.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("\"other_app says hi\""), "{main_rs}");
    assert!(main_rs.contains("{{keep_me}}"), "{main_rs}");

    let form = Document::load(dest.join("src/form_main.crawform")).unwrap();
    assert_eq!(
        form.node(&form.root).unwrap().props.get("text"),
        Some(&Value::Str("Other".to_string()))
    );
    assert!(!dest.join("target").exists());
}

#[test]
fn candidates_extracts_project_forms_authors_and_sqlite_in_order() {
    let guard = TempGuard::new("save-tpl-candidates");
    let proj = guard.path().join("contacts");
    std::fs::create_dir_all(proj.join("src")).unwrap();
    std::fs::write(
        proj.join("Cargo.toml"),
        "[package]\nname = \"contacts\"\nauthors = [\"Ada Lovelace <ada@example.com>\"]\n",
    )
    .unwrap();
    std::fs::write(proj.join("src/main.rs"), "// contacts\n").unwrap();
    write_form(
        &proj.join("src/form_main.crawform"),
        "Contacts",
        Some("sqlite://contacts.db"),
    );
    write_form(
        &proj.join("src/form_detail.crawform"),
        "Contact Detail",
        Some("sqlite://archive.db"),
    );

    let list = candidates(&proj);
    assert_eq!(list.len(), 6);

    assert_eq!(list[0].value, "contacts");
    assert_eq!(list[0].placeholder, "project-name");
    assert_eq!(list[0].found_in, "3 files");
    assert!(list[0].always);

    assert_eq!(list[1].placeholder, "window_title");
    assert_eq!(list[1].found_in, "form title");
    assert!(!list[1].always);

    assert_eq!(list[2].placeholder, "window_title_2");
    assert_eq!(list[2].found_in, "form title");

    assert_eq!(list[3].value, "Ada Lovelace");
    assert_eq!(list[3].placeholder, "authors");
    assert_eq!(list[3].found_in, "Cargo.toml authors");

    assert_eq!(list[4].placeholder, "database_file");
    assert_eq!(list[4].found_in, "form connection");

    assert_eq!(list[5].placeholder, "database_file_2");
    assert_eq!(list[5].found_in, "form connection");
}

#[test]
fn slug_and_duplicate_refusal_and_binary_copy() {
    assert_eq!(slug("  My App! 2  "), "my-app-2");
    assert_eq!(slug("foo_bar---baz"), "foo-bar-baz");
    assert_eq!(slug("---"), "");

    let guard = TempGuard::new("save-tpl-dup-bin");
    let proj = guard.path().join("bin_app");
    let store = guard.path().join("store");
    std::fs::create_dir_all(proj.join("assets")).unwrap();
    std::fs::write(
        proj.join("Cargo.toml"),
        "[package]\nname = \"bin_app\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    let raw_bytes: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0xFF, 0x00, 0xFE];
    std::fs::write(proj.join("assets/icon.png"), raw_bytes).unwrap();

    let empty_req = SaveRequest {
        name: "   ".to_string(),
        category: "Other".to_string(),
        description: String::new(),
        values: Vec::new(),
    };
    assert_eq!(
        save_as_template(&proj, &store, &empty_req).unwrap_err(),
        "Name is required."
    );

    let req = SaveRequest {
        name: "Bin App!".to_string(),
        category: "Desktop".to_string(),
        description: "Has binary".to_string(),
        values: vec![(
            "bin_app".to_string(),
            "project-name".to_string(),
            "the project name (always)".to_string(),
        )],
    };
    let report = save_as_template(&proj, &store, &req).unwrap();
    assert_eq!(
        std::fs::read(report.folder.join("assets/icon.png")).unwrap(),
        raw_bytes
    );

    let dup_err = save_as_template(&proj, &store, &req).unwrap_err();
    assert_eq!(
        dup_err,
        "A template named \"Bin App!\" is already installed."
    );
}

#[test]
fn candidates_read_the_designer_shape_text_caption_and_short_sqlite_url() {
    let guard = TempGuard::new("save-tpl-designer-shape");
    let proj = guard.path().join("shop");
    std::fs::create_dir_all(proj.join("src")).unwrap();
    std::fs::write(proj.join("Cargo.toml"), "[package]\nname = \"shop\"\n").unwrap();
    write_form(
        &proj.join("src/form_main.crawform"),
        "Shop",
        Some("sqlite:shop_data.db"),
    );
    let list = candidates(&proj);
    let values: Vec<&str> = list.iter().map(|c| c.value.as_str()).collect();
    assert_eq!(values, ["shop", "Shop", "shop_data.db"]);
}

#[test]
fn a_path_dependency_outside_the_project_becomes_absolute() {
    let guard = TempGuard::new("save-tpl-anchor");
    let proj = guard.path().join("work").join("app");
    let store = guard.path().join("store");
    std::fs::create_dir_all(proj.join("src")).unwrap();
    std::fs::write(
        proj.join("Cargo.toml"),
        "[package]\nname = \"app\"\n\n[dependencies]\nshared = { path = \"../shared\" }\ninner = { path = \"inner\" }\nserde = \"1\"\n",
    )
    .unwrap();
    std::fs::write(proj.join("src/main.rs"), "fn main() {}\n").unwrap();
    let req = SaveRequest {
        name: "Anchored".to_string(),
        category: String::new(),
        description: String::new(),
        values: vec![("app".to_string(), "project-name".to_string(), String::new())],
    };
    let report = save_as_template(&proj, &store, &req).unwrap();
    let manifest = std::fs::read_to_string(report.folder.join("Cargo.toml")).unwrap();
    let shared = guard
        .path()
        .join("work")
        .join("shared")
        .to_string_lossy()
        .replace('\\', "/");
    assert!(
        manifest.contains(&format!("path = \"{shared}\"")),
        "{manifest}"
    );
    assert!(
        manifest.contains("inner = { path = \"inner\" }"),
        "{manifest}"
    );
    assert!(manifest.contains("serde = \"1\""), "{manifest}");
}

#[test]
fn the_saved_name_is_the_name_the_store_lists() {
    let guard = TempGuard::new("save-tpl-name");
    let proj = guard.path().join("app");
    let store = guard.path().join("store");
    std::fs::create_dir_all(proj.join("src")).unwrap();
    std::fs::write(proj.join("Cargo.toml"), "[package]\nname = \"app\"\n").unwrap();
    let req = SaveRequest {
        name: "Orders GUI".to_string(),
        category: "Desktop".to_string(),
        description: String::new(),
        values: Vec::new(),
    };
    save_as_template(&proj, &store, &req).unwrap();
    let listed = crate::installed_templates::list(&store);
    assert_eq!(listed[0].id, "orders-gui");
    assert_eq!(listed[0].name, "Orders GUI");
}

#[test]
fn save_dialog_open_edit_add_request_and_save() {
    let guard = TempGuard::new("save-tpl-dialog");
    let proj = guard.path().join("billing");
    let store = guard.path().join("store");
    std::fs::create_dir_all(proj.join("src")).unwrap();
    std::fs::write(
        proj.join("Cargo.toml"),
        "[package]\nname = \"billing\"\nauthors = [\"Grace Hopper\"]\n",
    )
    .unwrap();
    std::fs::write(proj.join("src/main.rs"), "fn main() {}\n").unwrap();
    write_form(&proj.join("src/form_main.crawform"), "Billing", None);

    let mut dlg = SaveDialog::open(&proj, &store);
    assert_eq!(dlg.name, "billing");
    assert_eq!(dlg.rows.len(), 3);
    assert!(dlg.rows[0].candidate.always);
    assert!(dlg.rows[0].ticked);
    assert!(!dlg.rows[1].ticked);
    assert!(!dlg.rows[2].ticked);
    assert!(!dlg.saved);

    // Project-name row stays ticked and locked.
    dlg.set_ticked(0, false);
    dlg.set_placeholder(0, "renamed".to_string());
    dlg.set_prompt(0, "changed".to_string());
    assert!(dlg.rows[0].ticked);
    assert_eq!(dlg.rows[0].placeholder, "project-name");

    // Tick and edit the form title row.
    dlg.set_ticked(1, true);
    dlg.set_placeholder(1, "app_title".to_string());
    dlg.set_prompt(1, "App title?".to_string());
    dlg.set_name("Billing Starter".to_string());
    dlg.set_category("Desktop".to_string());
    dlg.set_description("Starter app".to_string());
    assert!(dlg.destination_display().ends_with("/billing-starter/"));

    // add_value: empty -> CHECK error.
    dlg.set_extra("   ".to_string());
    assert!(!dlg.add_value());
    assert_eq!(dlg.messages.last().unwrap().verb, "CHECK");
    assert!(dlg.messages.last().unwrap().error);

    // add_value: duplicate -> CHECK error.
    dlg.set_extra("Billing".to_string());
    assert!(!dlg.add_value());
    assert_eq!(dlg.messages.last().unwrap().verb, "CHECK");
    assert!(dlg.messages.last().unwrap().error);

    // add_value: new value -> ticked row with value_1.
    dlg.set_extra("Acme Corp".to_string());
    assert!(dlg.add_value());
    assert!(dlg.extra.is_empty());
    assert_eq!(dlg.rows.len(), 4);
    assert!(dlg.rows[3].ticked);
    assert_eq!(dlg.rows[3].placeholder, "value_1");
    assert_eq!(dlg.rows[3].prompt, "Acme Corp?");

    let req = dlg.request();
    assert_eq!(req.name, "Billing Starter");
    assert_eq!(req.category, "Desktop");
    assert_eq!(req.description, "Starter app");
    assert_eq!(req.values.len(), 3);
    assert_eq!(req.values[0].0, "billing");
    assert_eq!(req.values[1].1, "app_title");
    assert_eq!(req.values[2].0, "Acme Corp");

    // First save succeeds and logs SAVE.
    let report = dlg.save().unwrap();
    assert!(dlg.saved);
    let last = dlg.messages.last().unwrap();
    assert_eq!(last.verb, "SAVE");
    assert!(!last.error);
    let questions = match report.questions {
        1 => "1 question".to_string(),
        n => format!("{n} questions"),
    };
    assert_eq!(
        last.text,
        format!("{} files · {questions} · {}", report.files, report.id)
    );

    // Second save is refused as already installed and logs CHECK.
    let err = dlg.save().unwrap_err();
    assert!(err.contains("already installed"), "{err}");
    let last = dlg.messages.last().unwrap();
    assert_eq!(last.verb, "CHECK");
    assert!(last.error);
    assert_eq!(last.text, err);
}
