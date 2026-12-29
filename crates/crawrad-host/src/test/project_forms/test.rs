//! `project_forms`: the forms on disk, read again when one changes.

use crate::HostModel;

#[test]
fn a_form_written_again_is_read_again() {
    let root = std::env::temp_dir().join(format!("crawrad_project_forms_{}", std::process::id()));
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    let file = root.join("src/form_main.crawform");
    let mut form = crawrad_ir::Document::new("form", "Form");
    form.save(&file).unwrap();
    let mut host = HostModel::new();
    host.set_active_file(Some(root.join("src/main.rs")));
    let titles = |host: &HostModel| -> Vec<(String, bool)> {
        let forms = host.project_forms().into_iter();
        let told = |d: &crawrad_ir::Document| {
            d.node(&d.root)
                .is_some_and(|n| n.props.contains_key("text"))
        };
        forms.map(|(name, doc)| (name, told(&doc))).collect()
    };
    assert_eq!(titles(&host), [("form_main".to_string(), false)]);
    let root_id = form.root.clone();
    let node = form.node_mut(&root_id).unwrap();
    node.props
        .insert("text".into(), crawrad_ir::Value::Str("New title".into()));
    form.save(&file).unwrap();
    assert_eq!(titles(&host), [("form_main".to_string(), true)]);
    assert_eq!(titles(&host), titles(&host));
    std::fs::remove_dir_all(root).unwrap();
}
