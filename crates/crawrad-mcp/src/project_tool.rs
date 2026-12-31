//! The `project.*` tools that only touch files: the tree, a new form, a
//! deleted file and the dependencies. Pure of the window, so they live here;
//! the shell opens or closes what the IDE shows and writes the audit line.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// Why `project.open` / `project.create` refuse while the open project has unsaved
/// work: switching would close it, and only the person at the IDE may discard it.
pub const UNSAVED_SWITCH: &str = "The open project has unsaved changes. Save them     (file.save_all) or ask the user, then resend — opening another project closes this one.";

use crate::cargo_tool;
use crate::protocol::ToolCallResult;
use crate::run_tool::{Answer, no_project};
use crawrad_note::note;

fn missing(key: &str) -> Answer {
    let said = format!("Missing '{key}' parameter");
    (ToolCallResult::error_text("invalid-params", said), "error")
}

fn io_error(said: String) -> Answer {
    (ToolCallResult::error_text("io-error", said), "error")
}

#[note("project-tool-get-tree")]
pub fn get_tree(root: Option<PathBuf>, args: &Value) -> Answer {
    let Some(root) = root else {
        return no_project();
    };
    let max_depth = args.get("max_depth").and_then(Value::as_u64).unwrap_or(4) as usize;
    let tree = crate::project_tree::walk(&root, 1, max_depth);
    let data = json!({ "root": root.display().to_string(), "tree": tree });
    (ToolCallResult::success_read_json(data), "applied")
}

/// The folder the caller means. The file tools count from the workspace, so
/// `app/src` is a natural answer for a project in `app`: joined to the project it
/// named `app/app/src`, and a second project was born inside the first.
fn form_folder(root: &Path, folder: &str) -> PathBuf {
    let mut above = root.ancestors().skip(1).map(|parent| parent.join(folder));
    let inside = root.join(folder);
    if inside.is_dir() {
        return inside;
    }
    above
        .find(|meant| meant.is_dir() && meant.starts_with(root))
        .unwrap_or(inside)
}

#[note("project-tool-create-form")]
pub fn create_form(
    root: Option<PathBuf>,
    args: &Value,
    create: impl FnOnce(&Path, &str) -> Result<(PathBuf, Option<String>), String>,
) -> (Answer, Option<PathBuf>) {
    let Some(name) = cargo_tool::nonempty(args, "name") else {
        return (missing("name"), None);
    };
    let Some(root) = root else {
        return (no_project(), None);
    };
    let folder = args.get("folder").and_then(Value::as_str).unwrap_or("src");
    let (form_path, warning) = match create(&form_folder(&root, folder), name) {
        Ok(created) => created,
        Err(why) => return (io_error(why), None),
    };
    let mut said = format!(
        "Form created at '{}' and opened in designer.",
        form_path.display()
    );
    if let Some(why) = &warning {
        said.push_str(&format!(" Warning: {why}"));
    }
    let data = json!({
        "form_file": form_path.display().to_string(),
        "code_file": form_path.with_extension("rs").display().to_string(),
        "warning": warning,
        "status": "created"
    });
    (
        (ToolCallResult::success_json(data, said), "applied"),
        Some(form_path),
    )
}

/// The tests of this crate delete for real and leave the Recycle Bin alone.
fn discard(file: &Path, folder_too: bool) -> std::io::Result<()> {
    if file.is_dir() && !folder_too {
        Err(std::io::Error::other("it is a folder, not a file"))
    } else if cfg!(test) && file.is_dir() {
        std::fs::remove_dir_all(file)
    } else if cfg!(test) {
        std::fs::remove_file(file)
    } else {
        crawrad_os::trash::move_to_trash(file)
    }
}

#[note("project-tool-delete-file")]
pub fn delete_file(root: Option<&Path>, args: &Value) -> (Answer, Vec<PathBuf>) {
    let Some(path_str) = cargo_tool::nonempty(args, "path") else {
        return (missing("path"), Vec::new());
    };
    let target = crate::project_tree::resolve(path_str, root);
    if !target.exists() {
        let said = format!("File '{path_str}' does not exist.");
        return (
            (ToolCallResult::error_text("file-not-found", said), "error"),
            Vec::new(),
        );
    }
    let mut gone = Vec::new();
    for file in crawrad_ir::form_files::form_files(&target) {
        if let Err(e) = discard(&file, file != target) {
            let said = format!("Failed to delete file '{}': {e}", file.display());
            return (io_error(said), gone);
        }
        gone.push(file);
    }
    let said = format!(
        "File '{}' moved to {}.",
        target.display(),
        crawrad_os::trash::PLACE
    );
    let data = json!({ "deleted_path": target.display().to_string(), "deleted": gone, "status": "deleted" });
    ((ToolCallResult::success_json(data, said), "applied"), gone)
}

#[note("project-tool-get-dependencies")]
pub fn get_dependencies(root: Option<PathBuf>) -> Answer {
    let Some(root) = root else {
        return no_project();
    };
    let Ok(toml) = std::fs::read_to_string(root.join("Cargo.toml")) else {
        return io_error("Failed to read Cargo.toml in project root.".into());
    };
    let deps = cargo_tool::dependencies(&toml);
    let data = json!({ "dependencies": deps, "count": deps.len() });
    (ToolCallResult::success_read_json(data), "applied")
}

#[note("project-tool-create-args")]
pub fn create_args(args: &Value) -> Result<(&str, &str, &str, bool, Option<&str>), Answer> {
    let empty = |key: &str| {
        let said = format!("Missing or empty '{key}' parameter");
        (ToolCallResult::error_text("invalid-params", said), "error")
    };
    let name = cargo_tool::nonempty(args, "name").ok_or_else(|| empty("name"))?;
    let folder = cargo_tool::nonempty(args, "folder").ok_or_else(|| empty("folder"))?;
    let template = args
        .get("template")
        .and_then(Value::as_str)
        .unwrap_or("gui_app");
    let git_init = args
        .get("git_init")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let framework = args.get("framework").and_then(Value::as_str);
    Ok((name, folder, template, git_init, framework))
}

#[note("project-tool-created")]
pub fn created(made: &Result<PathBuf, String>, name: &str, template: &str) -> Answer {
    match made {
        Ok(dir) => {
            let at = dir.display().to_string();
            let said = format!("Project '{name}' created successfully at '{at}'");
            let data = json!({ "created_path": at, "template": template, "status": "ok" });
            (ToolCallResult::success_json(data, said), "applied")
        }
        Err(e) => (
            ToolCallResult::error_text("creation-error", e.clone()),
            "error",
        ),
    }
}

/// Builds the workspace and buffer status summary for `project.info`.
///
/// `workspace_root` is the folder of the workspace `Cargo.toml`, where cargo
/// runs and `[patch]` lives; `active_member` the member Run and Generate
/// work on. It used to give the member under the root's name.
pub fn workspace_info(
    (root, member): (Option<String>, Option<String>),
    active_file: Option<String>,
    center_view: &str,
    is_dirty: bool,
    open_buffers: Vec<String>,
) -> ToolCallResult {
    let slash = |p: String| p.replace('\\', "/");
    let slashes = |p: Option<String>| p.map(slash);
    let result = json!({
        "workspace_root": slashes(root),
        "active_member": slashes(member),
        "active_file": slashes(active_file),
        "center_view": center_view,
        "is_dirty": is_dirty,
        "open_buffers": open_buffers.into_iter().map(slash).collect::<Vec<_>>(),
    });
    ToolCallResult::success_read_json(result)
}

/// Builds the audited answer pair for `project.info` from raw host paths.
pub fn workspace_info_answer(
    (root, member): (Option<&Path>, Option<&Path>),
    active_file: Option<&Path>,
    center_view: &str,
    is_dirty: bool,
    open_files: &[&Path],
) -> Answer {
    let text = |p: Option<&Path>| p.map(|p| p.display().to_string());
    let a = text(active_file);
    let o = open_files.iter().map(|p| p.display().to_string()).collect();
    let roots = (text(root), text(member));
    (
        workspace_info(roots, a, center_view, is_dirty, o),
        "applied",
    )
}

/// Parses arguments for `project.create_file`.
pub fn parse_create_file_args(args: &Value) -> Result<(&str, &str, bool), Answer> {
    let Some(path_str) = cargo_tool::nonempty(args, "path") else {
        return Err((
            ToolCallResult::error_text("invalid-params", "Missing 'path' parameter"),
            "error",
        ));
    };
    let content = args.get("content").and_then(Value::as_str).unwrap_or("");
    let open_in_editor = args
        .get("open_in_editor")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    Ok((path_str, content, open_in_editor))
}

/// Builds the success envelope for a created project file.
pub fn file_created_result(path: &str, bytes_written: usize) -> ToolCallResult {
    let created = json!({ "path": path, "bytes_written": bytes_written, "status": "created" });
    ToolCallResult::success_json(created, format!("File '{path}' created successfully."))
}

/// Builds the success envelope for an opened file in editor tab.
pub fn open_file_result(path_str: &str) -> ToolCallResult {
    ToolCallResult::success_read_json(json!({
        "path": path_str,
        "status": "opened"
    }))
}

/// Parses and validates the crate name argument for `project.add_dependency`.
pub fn parse_add_dependency_arg(args: &Value) -> Result<&str, Answer> {
    let Some(crate_name) = cargo_tool::nonempty(args, "crate_name") else {
        return Err((
            ToolCallResult::error_text("invalid-params", "Missing 'crate_name' parameter"),
            "error",
        ));
    };
    Ok(crate_name)
}

/// Builds the error response when unsaved changes exist in project.
pub fn unsaved_changes_refusal() -> Answer {
    (
        ToolCallResult::error_text("unsaved-changes", UNSAVED_SWITCH),
        "error",
    )
}

/// Builds the refusal when the open visual form has unsaved work.
pub fn unsaved_work_refusal() -> Answer {
    let said = "The open form has unsaved changes: run file.save_all or close it";
    (ToolCallResult::error_text("unsaved-work", said), "rejected")
}

/// Builds the refusal of a framework there is not, with `why`.
pub fn no_framework(why: String) -> Answer {
    (ToolCallResult::error_text("invalid-params", why), "error")
}

/// Validates the path argument for `project.open`.
pub fn check_open_path(args: &Value) -> Result<PathBuf, Answer> {
    let Some(path_str) = cargo_tool::nonempty(args, "path") else {
        let said = "Missing or empty 'path' parameter";
        return Err((ToolCallResult::error_text("invalid-params", said), "error"));
    };
    let target = PathBuf::from(path_str);
    if !target.exists() {
        let said = format!("Path '{path_str}' does not exist.");
        return Err((ToolCallResult::error_text("not-found", said), "error"));
    }
    Ok(target)
}

/// Builds the answer for extension installation or uninstallation.
pub fn extension_tool_result(done: Result<String, String>) -> Answer {
    match done {
        Ok(said) => (
            ToolCallResult::success_json(json!({ "status": said }), said),
            "applied",
        ),
        Err(said) => (
            ToolCallResult::error_text("extension-refused", said),
            "error",
        ),
    }
}

/// Adds a crate dependency in the project root directory.
pub fn add_dependency_in_project(root: Option<PathBuf>, args: &Value) -> Answer {
    let crate_name = match parse_add_dependency_arg(args) {
        Ok(name) => name,
        Err(refused) => return refused,
    };
    crate::run_tool::in_project(root, |d| cargo_tool::add_dependency(d, crate_name, args))
}

/// Dispatches workspace inspection and dependency queries.
pub fn dispatch_workspace(name: &str, root: Option<PathBuf>, args: &Value) -> Option<Answer> {
    if let Some(answer) = crate::skills_tool::dispatch(name, root.as_deref(), args) {
        return Some(answer);
    }
    match name {
        "project.get_tree" => Some(get_tree(root, args)),
        "project.get_dependencies" => Some(get_dependencies(root)),
        "project.add_dependency" => Some(add_dependency_in_project(root, args)),
        _ => None,
    }
}

/// The target of an open command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenDestination {
    /// Opens an entire project folder.
    Project(PathBuf),
    /// Opens a visual form file (`.crawform`).
    Form(PathBuf),
    /// Opens a generic file in the text editor.
    File(PathBuf),
}

/// Evaluates unsaved changes guard and resolves the target destination for `project.open`.
///
/// A `Cargo.toml` names its project: it opens the folder that holds it, as
/// `project.open_folder` does. It used to open as text, and the answer said
/// "Opened" while the Explorer still showed no folder.
pub fn plan_open(args: &Value, has_unsaved_changes: bool) -> Result<OpenDestination, Answer> {
    let target_path = check_open_path(args)?;
    let target_path = match target_path.file_name() {
        Some(name) if name == "Cargo.toml" && target_path.is_file() => target_path
            .parent()
            .map_or(target_path.clone(), std::path::Path::to_path_buf),
        _ => target_path,
    };
    if target_path.is_dir() && has_unsaved_changes {
        return Err(unsaved_changes_refusal());
    }
    if target_path.is_dir() {
        Ok(OpenDestination::Project(target_path))
    } else if target_path.extension().is_some_and(|ext| ext == "crawform") {
        Ok(OpenDestination::Form(target_path))
    } else {
        Ok(OpenDestination::File(target_path))
    }
}

/// Where a new file goes. A path counts from the workspace; one that starts in a folder
/// only the project in front has, such as `src`, counts from that project: in the
/// workspace it would make a second `src`, which no crate compiles.
pub fn new_file_path(path: &str, root: Option<&Path>, member: Option<&Path>) -> PathBuf {
    let in_root = crate::project_tree::resolve(path, root);
    let first = Path::new(path).components().next();
    match (root, member, first) {
        (Some(root), Some(member), Some(std::path::Component::Normal(first)))
            if Path::new(path).components().count() > 1
                && !root.join(first).exists()
                && member.join(first).is_dir() =>
        {
            member.join(path)
        }
        _ => in_root,
    }
}

/// Prepares parameters and verifies guards for `project.create_file`.
pub fn prepare_create_file<'a>(
    args: &'a Value,
    root: Option<&Path>,
    pending_review: bool,
    disable_gate: bool,
) -> Result<(&'a str, &'a str, bool, PathBuf, String), Answer> {
    let (path_str, content, open_in_editor) = parse_create_file_args(args)?;
    let target_path = crate::project_tree::resolve(path_str, root);
    if let Some(busy) = crate::edit::check_review_busy(pending_review, disable_gate, path_str) {
        return Err(busy);
    }
    let path = target_path.display().to_string();
    Ok((path_str, content, open_in_editor, target_path, path))
}

/// Writes a newly created file to disk, creating parent folders if needed.
pub fn write_created_file(
    target_path: &Path,
    content: &str,
    path_str: &str,
) -> Result<usize, Answer> {
    if let Some(parent) = target_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    crawrad_os::safe_file::write(target_path, content)
        .map(|()| content.len())
        .map_err(|e| {
            (
                ToolCallResult::error_text(
                    "io-error",
                    format!("Failed to create file '{path_str}': {e}"),
                ),
                "error",
            )
        })
}

/// Validates arguments and state guards for creating a new project.
pub fn check_create_guards(
    args: &Value,
    has_unsaved_changes: bool,
    has_unsaved_doc: bool,
) -> Result<(&str, &str, &str, bool, Option<&str>), Answer> {
    let parsed = create_args(args)?;
    if has_unsaved_changes {
        return Err(unsaved_changes_refusal());
    }
    if has_unsaved_doc {
        return Err(unsaved_work_refusal());
    }
    Ok(parsed)
}

/// The answer after `project.open`: it says WHAT was opened and where, so an
/// agent can tell a project from a file shown as text.
pub fn open_destination_result(dest: &OpenDestination) -> ToolCallResult {
    let (kind, path) = match dest {
        OpenDestination::Project(p) => ("the project folder", p),
        OpenDestination::Form(p) => ("the form", p),
        OpenDestination::File(p) => ("the file in the code editor", p),
    };
    let path = path.display().to_string().replace('\\', "/");
    ToolCallResult::success_json(
        json!({ "opened": kind, "path": path }),
        format!("Opened {kind} '{path}'."),
    )
}

#[cfg(test)]
#[path = "test/project_tool/test.rs"]
mod tests;
