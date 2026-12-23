//! What the New Component wizard writes has to build inside an app: one
//! component for every base it offers, all on one form, tested by Cargo.

use crawrad_ir::{Document, Node, Rect};
use crawrad_project::installed::{ComponentScope, open_project};
use crawrad_project::new_component::{ComponentDraft, NewComponentWizard, PropDraft};
use crawrad_project::{creation, generator, new_component, project_template};
use std::path::{Path, PathBuf};
use std::process::Command;

fn cargo(what: &str, at: &Path) {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("gate-new-component");
    let ran = Command::new("cargo")
        .arg(what)
        .current_dir(at)
        .env("CARGO_TARGET_DIR", target)
        .output()
        .expect("invoke cargo");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        ran.status.success(),
        "cargo {what} in {}:\n{said}",
        at.display()
    );
}

#[test]
#[ignore = "builds a generated Makepad project; runs in the gate's #[ignore] step"]
fn a_component_of_every_base_the_wizard_offers_builds_in_an_app() {
    let base = std::env::temp_dir().join(format!("crawrad-component-gate-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let target = crawrad_codegen::AlvoGerador::Makepad;
    let member =
        project_template::create_project_template(&base, "gate_app", "gui_app", false, target)
            .expect("create the app");
    generator::set_active_target(target);

    let mut classes = Vec::new();
    let mut first = None;
    for offered in NewComponentWizard::new(Some(&member)).native_classes {
        let name = format!("My{offered}");
        let mut draft = ComponentDraft::new(&name, &offered, ComponentScope::Project);
        // One starts empty, the next where its draft says.
        if classes.len() % 2 == 1 {
            draft.props.push(PropDraft::new(
                "unit",
                "String",
                "kg",
                "data",
                "Shown after",
            ));
            draft
                .props
                .push(PropDraft::new("factor", "f64", "2", "data", ""));
        }
        let dir = new_component::target_dir(&draft, Some(&member)).expect("a folder");
        new_component::write(&draft, &dir).expect("write the component");
        first.get_or_insert(dir);
        classes.push(name);
    }

    let (_, refused) = open_project(&member);
    assert_eq!(refused, None);
    let mut doc = Document::load(member.join("src/form_main.crawform")).expect("the form");
    let root = doc.root.clone();
    for (i, class) in classes.iter().enumerate() {
        let id = format!("{}1", class.to_lowercase());
        let mut node = Node::new(id.clone(), class.clone());
        node.set_name(id);
        node.set_rect(Rect::new(10.0, 10.0 + 30.0 * i as f32, 120.0, 24.0));
        doc.add_child(&root, node).expect("place it");
    }
    let plan = generator::prepare(
        &member,
        &mut (),
        &doc,
        "gate_app",
        generator::EmptyHandlers::Keep,
    )
    .expect("generate");
    let said = generator::write(&member, plan, &mut ());
    assert!(!generator::refused(&said), "{said}");
    assert_eq!(creation::third_party_dependencies(&doc, &member), None);

    cargo("build", &member);
    // The derive's own test: the manifest and `Default` start the same.
    cargo("test", &first.expect("the wizard offers a base"));
    let _ = std::fs::remove_dir_all(&base);
}
