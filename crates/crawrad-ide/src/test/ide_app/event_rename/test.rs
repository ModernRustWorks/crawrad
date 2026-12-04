//! Renaming an event handler must reach the user's file and open editor at once,
//! not wait for the next save (see `.project/encargos/ENCARGO-event-rename.md`).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use crate::ide_app::IdeApp;
use crate::ide_app::dialogs::new_project::create_project_template;
use crate::ide_app::mcp_host::McpServer;
use crate::ide_app::source::Center;

static NEXT_TEMP: AtomicU64 = AtomicU64::new(1);

struct TempProject {
    root: PathBuf,
    member: PathBuf,
    form: PathBuf,
    unit: PathBuf,
    designer: PathBuf,
}

impl TempProject {
    fn create(tag: &str) -> Self {
        let seq = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "crawrad_event_rename_{tag}_{}_{seq}",
            std::process::id()
        ));
        if root.exists() {
            let _ = std::fs::remove_dir_all(&root);
        }
        std::fs::create_dir_all(&root).expect("create temp root");
        let member = create_project_template(
            &root,
            "rename_demo",
            "gui_app",
            false,
            crawrad_codegen::AlvoGerador::Makepad,
        )
        .expect("create gui_app template");
        let src = member.join("src");
        Self {
            root,
            member,
            form: src.join("form_main.crawform"),
            unit: src.join("form_main.rs"),
            designer: src.join("form_main.designer.rs"),
        }
    }

    fn unit_text(&self) -> String {
        std::fs::read_to_string(&self.unit).expect("read form_main.rs")
    }

    fn designer_text(&self) -> String {
        std::fs::read_to_string(&self.designer).expect("read form_main.designer.rs")
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn call(
    server: &mut McpServer,
    app: &mut IdeApp,
    cx: &mut makepad_widgets::Cx,
    name: &str,
    arguments: Value,
) -> Value {
    let req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    });
    let raw = server.handle_raw_request(app, cx, &req.to_string());
    serde_json::from_str(&raw).expect("valid json")
}

/// Opens a fresh `gui_app` project, places a Button, wires `on_click` to
/// `btn_ok_click`, and writes a real body into `btn_ok_click`.
fn setup_wired_button(tag: &str) -> (TempProject, makepad_widgets::Cx, IdeApp, McpServer, String) {
    let project = TempProject::create(tag);
    let (mut cx, mut app) = super::tests::create_test_ide_app();
    let mut server = McpServer::new("test-event-rename");

    assert!(
        app.abrir_formulario(&mut cx, &project.form),
        "failed to open form at {}",
        project.form.display()
    );
    app.set_center(Center::Design);

    let add = call(
        &mut server,
        &mut app,
        &mut cx,
        "designer.add_component",
        json!({ "class": "Button", "parent": "form_main", "x": 16, "y": 16 }),
    );
    assert!(add.get("error").is_none(), "add_component failed: {add}");

    let button_id = app
        .doc()
        .expect("form")
        .ir()
        .nodes
        .keys()
        .find(|k| *k != "form_main")
        .expect("placed button")
        .clone();

    let wire = call(
        &mut server,
        &mut app,
        &mut cx,
        "designer.wire_event",
        json!({ "id": button_id, "event": "on_click", "handler": "btn_ok_click" }),
    );
    assert!(wire.get("error").is_none(), "wire_event failed: {wire}");

    // Give the handler a real body so preservation is proven, not assumed.
    let before = project.unit_text();
    assert!(
        before.contains("pub fn btn_ok_click(&mut self)"),
        "premise failed: wired handler was not generated:\n{before}"
    );
    let with_body = before.replace(
        "pub fn btn_ok_click(&mut self) {\n",
        "pub fn btn_ok_click(&mut self) {\n        let kept = 42;\n",
    );
    assert_ne!(with_body, before, "premise failed: could not inject body");
    std::fs::write(&project.unit, &with_body).expect("write body into form_main.rs");

    (project, cx, app, server, button_id)
}

fn rename_via_inspector_path(
    app: &mut IdeApp,
    cx: &mut makepad_widgets::Cx,
    node: &str,
    event: &str,
    new_name: &str,
) {
    let ir = app.doc().map(|d| d.ir());
    let (action, args) = crawrad_actions::handler_edit(ir, node, event, new_name);
    assert_eq!(
        action, "event.rename",
        "Inspector handler_edit should pick event.rename"
    );
    app.execute_with(cx, action, args);
    app.refresh(cx);
}

#[test]
fn renaming_event_in_inspector_reaches_file_and_editor_without_saving() {
    let (project, mut cx, mut app, mut server, button_id) = setup_wired_button("inspector");

    // Open the user's unit in the editor tab, then return to Design to rename in the Inspector.
    app.abrir_no_editor(&mut cx, project.unit.clone());
    assert!(
        app.texto_na_vista
            .contains("pub fn btn_ok_click(&mut self)"),
        "premise failed: editor did not load btn_ok_click"
    );
    app.toggle_view(&mut cx);
    assert_eq!(app.center(), Center::Design);

    // Rename through the exact Inspector path — NO save in between.
    rename_via_inspector_path(
        &mut app,
        &mut cx,
        &button_id,
        "on_click",
        "btn_confirm_click",
    );

    let on_disk = project.unit_text();
    assert!(
        on_disk.contains("pub fn btn_confirm_click(&mut self)"),
        "user file on disk still has the stale name without saving:\n{on_disk}"
    );
    assert!(
        on_disk.contains("let kept = 42;"),
        "handler body was lost on rename:\n{on_disk}"
    );
    assert!(
        !on_disk.contains("btn_ok_click"),
        "old handler name remained in user file:\n{on_disk}"
    );
    assert_eq!(
        crawrad_codegen::elo::handlers_do_arquivo(&on_disk).len(),
        1,
        "expected a single handler, no duplicate stub:\n{on_disk}"
    );

    // Switching to Code (and reading via MCP code.read) must immediately show the new name.
    app.toggle_view(&mut cx);
    assert_eq!(app.center(), Center::Code);
    assert!(
        app.texto_na_vista
            .contains("pub fn btn_confirm_click(&mut self)"),
        "open editor still shows the stale name:\n{}",
        app.texto_na_vista
    );

    let read = call(
        &mut server,
        &mut app,
        &mut cx,
        "code.read",
        json!({ "path": project.unit.to_string_lossy() }),
    );
    let shown = read["result"]["data"]["content"].as_str().unwrap_or("");
    assert!(
        shown.contains("pub fn btn_confirm_click(&mut self)"),
        "MCP code.read did not show the renamed handler without save: {read}"
    );

    // Saving afterward must keep the body, add no duplicate stub, and point designer.rs at the new name.
    let save = call(&mut server, &mut app, &mut cx, "file.save_all", json!({}));
    assert!(save.get("error").is_none(), "save_all failed: {save}");

    let after_save = project.unit_text();
    assert!(
        after_save.contains("pub fn btn_confirm_click(&mut self)"),
        "renamed handler vanished on save:\n{after_save}"
    );
    assert!(
        after_save.contains("let kept = 42;"),
        "body vanished on save:\n{after_save}"
    );
    assert_eq!(
        crawrad_codegen::elo::handlers_do_arquivo(&after_save).len(),
        1,
        "duplicate stub appeared on save:\n{after_save}"
    );
    let designer = project.designer_text();
    assert!(
        designer.contains("btn_confirm_click") && !designer.contains("btn_ok_click"),
        "designer.rs was not updated on save"
    );
}

#[test]
fn handler_renamed_by_hand_is_never_touched_by_event_rename() {
    let (project, mut cx, mut app, _server, button_id) = setup_wired_button("hand_renamed");

    // User manually renames the method in form_main.rs behind the form's back.
    let hand_edited = project.unit_text().replace(
        "pub fn btn_ok_click(&mut self)",
        "pub fn my_custom_fn(&mut self)",
    );
    std::fs::write(&project.unit, &hand_edited).expect("write hand-renamed unit");

    rename_via_inspector_path(
        &mut app,
        &mut cx,
        &button_id,
        "on_click",
        "btn_confirm_click",
    );

    let on_disk = project.unit_text();
    assert!(
        on_disk.contains("pub fn my_custom_fn(&mut self)"),
        "handler renamed by hand was modified:\n{on_disk}"
    );
    assert!(
        on_disk.contains("let kept = 42;"),
        "body of hand-renamed handler was lost:\n{on_disk}"
    );
    assert!(
        !on_disk.contains("btn_confirm_click"),
        "event.rename should not hijack a method the user renamed by hand:\n{on_disk}"
    );
}

#[test]
fn renaming_event_via_mcp_reaches_code_without_saving() {
    let (project, mut cx, mut app, mut server, button_id) = setup_wired_button("mcp");

    let rename = call(
        &mut server,
        &mut app,
        &mut cx,
        "event.rename",
        json!({ "node": button_id, "event": "on_click", "name": "btn_confirm_click" }),
    );
    assert!(
        rename.get("error").is_none(),
        "event.rename failed: {rename}"
    );
    assert_eq!(
        rename["result"]["isError"],
        Value::Null,
        "event.rename returned error: {rename}"
    );

    let on_disk = project.unit_text();
    assert!(
        on_disk.contains("pub fn btn_confirm_click(&mut self)"),
        "MCP event.rename did not reach user file without saving:\n{on_disk}"
    );
    assert!(
        on_disk.contains("let kept = 42;"),
        "MCP event.rename lost the handler body:\n{on_disk}"
    );
}

#[test]
fn renaming_event_preserves_unsaved_edits_in_open_editor_buffer() {
    let (project, mut cx, mut app, mut server, button_id) = setup_wired_button("unsaved_buf");

    // Simulate unsaved user edits sitting in the open editor buffer.
    let unsaved = project
        .unit_text()
        .replace("let kept = 42;", "let unsaved_work = 99;");
    app.host.set_buffer(project.unit.clone(), unsaved);

    rename_via_inspector_path(
        &mut app,
        &mut cx,
        &button_id,
        "on_click",
        "btn_confirm_click",
    );

    // The open buffer must carry BOTH the new handler name AND the unsaved body.
    let buf = app
        .host
        .buffer(&project.unit)
        .expect("unsaved buffer must remain dirty until saved");
    assert!(
        buf.contains("pub fn btn_confirm_click(&mut self)"),
        "open buffer still has old handler name:\n{buf}"
    );
    assert!(
        buf.contains("let unsaved_work = 99;"),
        "unsaved edits in open buffer were lost:\n{buf}"
    );

    // MCP code.read reads the buffer first and must see the updated name and unsaved body.
    app.set_center(Center::Code);
    let read = call(
        &mut server,
        &mut app,
        &mut cx,
        "code.read",
        json!({ "path": project.unit.to_string_lossy() }),
    );
    let shown = read["result"]["data"]["content"].as_str().unwrap_or("");
    assert!(
        shown.contains("pub fn btn_confirm_click(&mut self)")
            && shown.contains("let unsaved_work = 99;"),
        "code.read did not reflect renamed unsaved buffer: {read}"
    );
}

#[test]
fn handler_cited_by_neighbour_file_is_not_moved() {
    let (project, mut cx, mut app, _server, button_id) = setup_wired_button("neighbour");

    let helper = Path::new(&project.member).join("src").join("helper.rs");
    std::fs::write(
        &helper,
        "pub fn call_it(f: &mut crate::form_main::FormMain) { f.btn_ok_click(); }\n",
    )
    .expect("write neighbour file");

    rename_via_inspector_path(
        &mut app,
        &mut cx,
        &button_id,
        "on_click",
        "btn_confirm_click",
    );

    let on_disk = project.unit_text();
    assert!(
        on_disk.contains("pub fn btn_ok_click(&mut self)"),
        "handler cited in another file should not be moved behind its caller's back:\n{on_disk}"
    );
}
