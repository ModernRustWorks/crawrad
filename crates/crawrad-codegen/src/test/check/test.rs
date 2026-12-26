use super::*;
use crawrad_ir::{Document, Rect};
use crawrad_registry::Registry;
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_project(name: &str, target: AlvoGerador, title: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "crawrad_codegen_check_{}_{}_{}",
        std::process::id(),
        n,
        name
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("create src dir");

    let dep_line = match target {
        AlvoGerador::Egui => "eframe = \"0.36\"",
        AlvoGerador::Makepad => "makepad-widgets = \"1.0\"",
        AlvoGerador::Slint => "slint = \"=1.9.2\"",
    };
    let manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n{dep_line}\n"
    );
    std::fs::write(dir.join("Cargo.toml"), manifest).expect("write Cargo.toml");

    let mut doc = Document::new("form_main", "Form");
    let root = doc.node_mut("form_main").expect("root exists");
    root.set_rect(Rect::new(0.0, 0.0, 400.0, 300.0));
    root.set_name("form_main");
    root.set_text(title);
    doc.save(dir.join("src/form_main.crawform"))
        .expect("save crawform");

    dir
}

#[test]
fn check_project_reports_current_for_all_targets_after_regenerate() {
    let reg = Registry::builtin();
    for &target in AlvoGerador::TODOS {
        let dir = temp_project(target.alvo_curto(), target, "Fresh");
        let (resolved, written) =
            regenerate_project(&dir, None, &reg).expect("regenerate succeeds");
        assert_eq!(resolved, target);
        assert_eq!(written.len(), 2);

        let check = check_project(&dir, &reg).expect("check succeeds");
        assert_eq!(check.target, target);
        assert!(check.is_current(), "expected all files current: {check:?}");
        assert_eq!(check.files.len(), 2);
        for f in &check.files {
            assert_eq!(f.status, FileStatus::Current);
            assert!(f.disk_stamp.is_some());
            assert_eq!(f.disk_stamp, f.expected_stamp);
        }

        // Second regenerate is a no-op.
        let (_, written_again) =
            regenerate_project(&dir, None, &reg).expect("second regenerate succeeds");
        assert!(written_again.is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn check_project_detects_stale_generator_drift_and_form_drift_and_unstamped() {
    let reg = Registry::builtin();
    let dir = temp_project("drift_probe", AlvoGerador::Egui, "Original");
    regenerate_project(&dir, None, &reg).expect("initial regenerate");

    // Preserve a user file alongside generated files.
    let user_file = dir.join("src/form_main.rs");
    std::fs::write(&user_file, "// user code\n").expect("write user file");

    // 1. Hand-edit designer body (simulating generator drift / manual edit): Stale.
    let designer_path = dir.join("src/form_main.designer.rs");
    let original = std::fs::read_to_string(&designer_path).expect("read designer");
    std::fs::write(&designer_path, format!("{original}\n// hand edit\n")).expect("edit designer");

    let check = check_project(&dir, &reg).expect("check after edit");
    assert!(!check.is_current());
    let designer_status = check
        .files
        .iter()
        .find(|f| f.path == Path::new("src/form_main.designer.rs"))
        .expect("designer in report");
    assert_eq!(designer_status.status, FileStatus::Stale);
    assert!(designer_status.disk_stamp.is_some());
    let main_status = check
        .files
        .iter()
        .find(|f| f.path == Path::new("src/main.rs"))
        .expect("main in report");
    assert_eq!(main_status.status, FileStatus::Current);

    // 2. Strip stamp header from designer: Unstamped.
    let without_header = original
        .split_once('\n')
        .map(|(_, rest)| rest)
        .unwrap_or(&original);
    std::fs::write(&designer_path, without_header).expect("strip header");

    let check = check_project(&dir, &reg).expect("check unstamped");
    let designer_status = check
        .files
        .iter()
        .find(|f| f.path == Path::new("src/form_main.designer.rs"))
        .expect("designer in report");
    assert_eq!(designer_status.status, FileStatus::Unstamped);
    assert!(designer_status.disk_stamp.is_none());

    // Restore designer via regenerate, verify user file untouched.
    regenerate_project(&dir, None, &reg).expect("restore");
    assert_eq!(
        std::fs::read_to_string(&user_file).expect("read user file"),
        "// user code\n"
    );
    assert!(
        check_project(&dir, &reg)
            .expect("restored check")
            .is_current()
    );

    // 3. Move `.crawform` forward without regenerating: Stale on both owned files,
    //    with disk digest differing from expected digest.
    let form_path = dir.join("src/form_main.crawform");
    let mut doc = Document::load(&form_path).expect("load form");
    doc.node_mut("form_main")
        .expect("root")
        .set_text("Updated Title");
    doc.save(&form_path).expect("save updated form");

    let check = check_project(&dir, &reg).expect("check after form edit");
    assert!(!check.is_current());
    for f in &check.files {
        assert_eq!(
            f.status,
            FileStatus::Stale,
            "{} should be stale",
            f.path.display()
        );
        assert_ne!(f.disk_stamp, f.expected_stamp);
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_project_with_languages_is_not_regenerated_without_them() {
    let dir = temp_project("languages", AlvoGerador::Makepad, "Form");
    let locales = dir.join("locales");
    std::fs::create_dir_all(&locales).expect("locales folder");
    std::fs::write(locales.join("notes.txt"), "").expect("notes");
    let reg = Registry::builtin();
    regenerate_project(&dir, None, &reg).expect("no language yet");
    std::fs::write(locales.join("de.toml"), "").expect("a language");
    let refused = regenerate_project(&dir, None, &reg);
    let _ = std::fs::remove_dir_all(&dir);
    let refused = refused.expect_err("its texts would be lost").to_string();
    assert!(refused.contains("project.generate"), "{refused}");
}
