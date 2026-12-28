use super::form_files;

#[test]
fn a_form_is_its_design_its_code_and_the_modules_of_its_code() {
    let folder = std::env::temp_dir().join(format!("crawrad_form_files_{}", std::process::id()));
    std::fs::create_dir_all(folder.join("form_a")).unwrap();
    let file = |name: &str| folder.join(name);
    for name in ["form_a.crawform", "form_a.designer.rs", "form_ab.rs"] {
        std::fs::write(file(name), "").unwrap();
    }
    let form = file("form_a.crawform");
    assert_eq!(
        form_files(&form),
        [form.clone(), file("form_a.designer.rs")]
    );
    std::fs::write(file("form_a.rs"), "").unwrap();
    let all = [
        "form_a.crawform",
        "form_a.designer.rs",
        "form_a",
        "form_a.rs",
    ]
    .map(file);
    assert_eq!(form_files(&form), all);
    assert_eq!(form_files(&file("form_a.rs")), [file("form_a.rs")]);
    std::fs::remove_dir_all(&folder).unwrap();
}
