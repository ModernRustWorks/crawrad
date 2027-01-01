//! The file-only `project.*` tools, on a scratch project.

use super::{
    create_args, create_form, created, delete_file, file_created_result, get_dependencies,
    get_tree, new_file_path, open_file_result, workspace_info_answer,
};
use crate::protocol::{ToolCallResult, ToolContent};
use serde_json::{Value, json};
use std::path::PathBuf;

fn content_json(res: &ToolCallResult) -> Value {
    let ToolContent::Text { text } = &res.content[0] else {
        panic!("expected text content");
    };
    serde_json::from_str(text).expect("read tool content must be parseable JSON")
}

fn scratch(tag: &str) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("crawrad_mcp_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn a_new_form_writes_both_files_and_delete_removes_one() {
    let root = scratch("project_tool");
    let create = |folder: &std::path::Path, name: &str| {
        std::fs::create_dir_all(folder).unwrap();
        let form = folder.join(name).with_extension("crawform");
        std::fs::write(&form, "{}").unwrap();
        std::fs::write(form.with_extension("rs"), "").unwrap();
        Ok((form, None))
    };
    let two = json!({ "name": "form_two" });
    let ((r, outcome), form) = create_form(Some(root.clone()), &two, create);
    assert_eq!((r.is_error, outcome), (false, "applied"));
    let form = form.expect("the shell opens the new form");
    assert!(form.is_file() && root.join("src/form_two.rs").is_file());
    let ((_, outcome), gone) = delete_file(Some(&root), &json!({ "path": "src/form_two.rs" }));
    assert_eq!(outcome, "applied");
    assert_eq!(gone, [root.join("src/form_two.rs")]);
    assert!(!gone[0].exists() && form.is_file());
    let ((r, _), gone) = delete_file(Some(&root), &json!({ "path": "src/form_two.rs" }));
    assert_eq!(
        (r.data.unwrap()["code"].clone(), gone),
        (json!("file-not-found"), Vec::new())
    );
    // the form takes its code along
    std::fs::write(form.with_extension("rs"), "").unwrap();
    std::fs::create_dir_all(root.join("src/form_two")).unwrap();
    let (_, gone) = delete_file(Some(&root), &json!({ "path": "src/form_two.crawform" }));
    assert_eq!(gone.len(), 3);
    assert_eq!(std::fs::read_dir(root.join("src")).unwrap().count(), 0);
    let (_, outcome) = get_tree(Some(root.clone()), &json!({}));
    assert_eq!(outcome, "applied");
    let _ = std::fs::remove_dir_all(&root);
}

/// `app/src` is the folder a caller sees in the workspace. It made a second
/// project inside the first, `app/app/src`.
#[test]
fn a_folder_counted_from_the_workspace_is_the_projects_own() {
    let workspace = scratch("project_folder");
    let root = workspace.join("app");
    std::fs::create_dir_all(root.join("src")).unwrap();
    let into = |folder: &str| {
        let args = json!({ "name": "form_two", "folder": folder });
        let create = |at: &std::path::Path, _: &str| Ok((at.to_path_buf(), None));
        create_form(Some(root.clone()), &args, create).1.unwrap()
    };
    assert_eq!(into("app/src"), workspace.join("app/src"));
    assert_eq!(into("src"), root.join("src"));
    assert_eq!(
        into("src/new"),
        root.join("src/new"),
        "a new folder is made"
    );
    std::fs::create_dir_all(workspace.join("other/src")).unwrap();
    let not_ours = into("other/src");
    assert_eq!(not_ours, root.join("other/src"), "never another project's");
    let _ = std::fs::remove_dir_all(&workspace);
}

#[test]
fn missing_names_and_projects_refuse_without_touching_disk() {
    let refuse = |_: &std::path::Path, _: &str| panic!("nothing is created");
    let ((r, _), path) = create_form(None, &json!({}), refuse);
    assert_eq!(
        (r.data.unwrap()["code"].clone(), path),
        (json!("invalid-params"), None)
    );
    let ((r, _), _) = create_form(None, &json!({ "name": "f" }), refuse);
    assert_eq!(r.data.unwrap()["code"], json!("no-project"));
    assert_eq!(get_tree(None, &json!({})).1, "error");
    assert_eq!(get_dependencies(None).1, "error");
}

#[test]
fn dependencies_come_from_the_manifest() {
    let root = scratch("project_deps");
    assert_eq!(
        get_dependencies(Some(root.clone())).0.data.unwrap()["code"],
        json!("io-error")
    );
    std::fs::write(root.join("Cargo.toml"), "[dependencies]\nserde = \"1\"\n").unwrap();
    let (r, outcome) = get_dependencies(Some(root.clone()));
    assert_eq!(
        (r.data.unwrap()["count"].clone(), outcome),
        (json!(1), "applied")
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_form_that_cannot_be_created_says_why() {
    let root = std::env::temp_dir();
    let taken = |_: &std::path::Path, name: &str| Err(format!("`{name}` already exists"));
    let ((r, outcome), form) = create_form(Some(root), &json!({ "name": "form_two" }), taken);
    assert_eq!((r.is_error, outcome, form), (true, "error", None));
}

/// **`project.create` reads `folder`; a missing name or folder refuses; the
/// answer says where, or why not.**
#[test]
fn a_new_project_takes_its_folder_and_answers_where_it_went() {
    let few = json!({ "name": "app", "folder": "C:/a" });
    assert_eq!(
        create_args(&few).ok(),
        Some(("app", "C:/a", "gui_app", false, None))
    );
    let all = json!({ "name": "app", "folder": "C:/b", "template": "cli", "git_init": true, "framework": "egui" });
    assert_eq!(
        create_args(&all).ok(),
        Some(("app", "C:/b", "cli", true, Some("egui")))
    );
    let refused = create_args(&json!({ "name": "app" })).unwrap_err();
    assert_eq!(refused.0.data.unwrap()["code"], json!("invalid-params"));
    let (made, outcome) = created(&Ok(PathBuf::from("C:/a/app")), "app", "cli");
    assert_eq!(
        (made.data.unwrap()["template"].clone(), outcome),
        (json!("cli"), "applied")
    );
    assert_eq!(created(&Err("taken".into()), "app", "cli").1, "error");
}

#[test]
fn project_info_content_contains_all_documented_fields() {
    let root = PathBuf::from("/workspace/demo");
    let active = PathBuf::from("/workspace/demo/src/form_main.crawform");
    let open = [
        PathBuf::from("/workspace/demo/src/form_main.crawform"),
        PathBuf::from("/workspace/demo/src/form_main.rs"),
    ];
    let member = PathBuf::from("/workspace/demo/app");
    let (res, outcome) = workspace_info_answer(
        (Some(root.as_path()), Some(member.as_path())),
        Some(active.as_path()),
        "design",
        true,
        &[&open[0], &open[1]],
    );
    assert_eq!(outcome, "applied");
    assert!(!res.is_error);
    let payload = content_json(&res);
    assert_eq!(payload["workspace_root"], json!("/workspace/demo"));
    assert_eq!(payload["active_member"], json!("/workspace/demo/app"));
    assert_eq!(payload["active_file"], json!(active.display().to_string()));
    assert_eq!(payload["center_view"], json!("design"));
    assert_eq!(payload["is_dirty"], json!(true));
    assert_eq!(
        payload["open_buffers"],
        json!([open[0].display().to_string(), open[1].display().to_string()])
    );
}

#[test]
fn project_read_tools_return_parseable_json_content() {
    let root = scratch("project_read_json");
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"demo\"\n[dependencies]\nserde = \"1\"\n",
    )
    .unwrap();

    let (tree_res, _) = get_tree(Some(root.clone()), &json!({}));
    let tree_payload = content_json(&tree_res);
    assert_eq!(tree_payload["root"], json!(root.display().to_string()));
    assert!(tree_payload["tree"].is_array());

    let (deps_res, _) = get_dependencies(Some(root.clone()));
    let deps_payload = content_json(&deps_res);
    assert_eq!(deps_payload["count"], json!(1));
    assert_eq!(deps_payload["dependencies"]["serde"], json!("\"1\""));

    let open_res = open_file_result("src/main.rs");
    let open_payload = content_json(&open_res);
    assert_eq!(open_payload["path"], json!("src/main.rs"));
    assert_eq!(open_payload["status"], json!("opened"));

    // Write tool stays prose in content[0]
    let write_res = file_created_result("src/new.rs", 12);
    assert_eq!(
        write_res.content[0],
        ToolContent::Text {
            text: "File 'src/new.rs' created successfully.".to_string()
        }
    );

    let _ = std::fs::remove_dir_all(&root);
}

/// #353: a `Cargo.toml` opens the project that holds it, and the answer says
/// what was opened; any other file still opens in the editor, and says so.
#[test]
fn project_open_on_a_manifest_opens_its_folder_and_says_so() {
    use super::{OpenDestination, open_destination_result, plan_open};
    let root = scratch("open_manifest");
    std::fs::write(root.join("Cargo.toml"), "[workspace]\n").unwrap();
    std::fs::write(root.join("notes.txt"), "x").unwrap();
    let manifest = root.join("Cargo.toml").display().to_string();
    let dest = plan_open(&json!({ "path": manifest }), false).expect("opens");
    assert_eq!(dest, OpenDestination::Project(root.clone()));
    let said = open_destination_result(&dest);
    let ToolContent::Text { text } = &said.content[0] else {
        panic!("expected text content");
    };
    assert!(text.starts_with("Opened the project folder"), "{text}");

    let note = root.join("notes.txt").display().to_string();
    let dest = plan_open(&json!({ "path": note }), false).expect("opens");
    assert_eq!(dest, OpenDestination::File(root.join("notes.txt")));
    let said = open_destination_result(&dest);
    let ToolContent::Text { text } = &said.content[0] else {
        panic!("expected text content");
    };
    assert!(text.contains("in the code editor"), "{text}");
    let _ = std::fs::remove_dir_all(&root);
}

/// `src/view.rs` made a second `src` beside the project, which no crate compiles.
#[test]
fn a_new_file_goes_into_the_project_that_has_its_folder() {
    let root = scratch("new_file");
    let member = root.join("app");
    std::fs::create_dir_all(member.join("src")).unwrap();
    let at = |path: &str| new_file_path(path, Some(&root), Some(&member));
    assert_eq!(at("src/view.rs"), member.join("src/view.rs"));
    assert_eq!(at("src/new/part.rs"), member.join("src/new/part.rs"));
    assert_eq!(at("app/src/view.rs"), root.join("app/src/view.rs"));
    // Nothing says these belong to the project
    assert_eq!(at("notes.md"), root.join("notes.md"));
    assert_eq!(at("docs/notes.md"), root.join("docs/notes.md"));
    // A folder the workspace has too is the workspace's
    std::fs::create_dir_all(root.join("src")).unwrap();
    assert_eq!(at("src/view.rs"), root.join("src/view.rs"));
    let alone = new_file_path("src/view.rs", Some(&member), Some(&member));
    assert_eq!(alone, member.join("src/view.rs"));
    let _ = std::fs::remove_dir_all(&root);
}
