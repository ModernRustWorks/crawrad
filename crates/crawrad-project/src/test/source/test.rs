//! Unit tests for pure source and center content resolution.

use super::{
    CenterView, NOT_GENERATED_YET, center_content, form_path_of_unit, is_module_path,
    package_name_in, without_cr,
};

#[test]
fn without_cr_strips_carriage_returns() {
    assert_eq!(without_cr("foo\r\nbar\r"), "foo\nbar");
}

#[test]
fn package_name_in_extracts_from_manifest() {
    let manifest = r#"
[package]
name = "my_app"
version = "0.1.0"
"#;
    assert_eq!(package_name_in(manifest), Some("my_app".to_string()));
}

#[test]
fn center_content_returns_not_generated_when_no_active_file() {
    let (text, status) = center_content(None, None, CenterView::Code, None);
    assert_eq!(text, NOT_GENERATED_YET);
    assert!(status.is_none());
}

#[test]
fn center_content_returns_file_content_for_opened_tab() {
    let tmp = std::env::temp_dir().join("crawrad_test_center_content");
    let _ = std::fs::remove_dir_all(&tmp);
    let _ = std::fs::create_dir_all(&tmp);
    let file = tmp.join("other.rs");
    std::fs::write(&file, "fn other() {}\r\n").unwrap();

    let (text, status) = center_content(Some(&file), None, CenterView::Code, None);
    assert_eq!(text, "fn other() {}\n");
    assert!(status.is_none());

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn form_path_of_unit_finds_companion_crawform_when_present() {
    let tmp = std::env::temp_dir().join("crawrad_test_companion_form");
    let _ = std::fs::remove_dir_all(&tmp);
    let _ = std::fs::create_dir_all(&tmp);
    let unit = tmp.join("form_main.rs");
    let form = tmp.join("form_main.crawform");
    let loose = tmp.join("standalone.rs");
    std::fs::write(&unit, "fn main() {}\n").unwrap();
    std::fs::write(&form, "form content\n").unwrap();
    std::fs::write(&loose, "fn standalone() {}\n").unwrap();

    assert_eq!(form_path_of_unit(&unit), Some(form.clone()));
    assert_eq!(form_path_of_unit(&loose), None);

    assert!(is_module_path(&form));
    assert!(is_module_path(&unit));
    assert!(!is_module_path(&loose));

    let _ = std::fs::remove_dir_all(&tmp);
}
