//! The complete MCP tool manual written to disk at startup.
//!
//! MCP clients (such as Claude Code) truncate initialization instructions at ~4 KB.
//! To ensure agents have access to the full 50+ KB catalogue of tools and schemas
//! without truncation, CrawRAD writes this full manual to the IDE's configuration
//! directory at startup, generated directly from the live tool definitions in
//! `build_tools_list()`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::protocol::ToolDefinition;

/// The filename used for the MCP tool manual in the configuration directory.
pub const MANUAL_FILE_NAME: &str = "mcp-manual.md";

/// Canonical name and directory segment of the MCP server's own skill.
pub const SERVER_SKILL_NAME: &str = "crawrad-mcp";

/// Relative path of the supporting tool catalogue inside the server's own skill directory.
pub const SERVER_SKILL_TOOLS_REF: &str = "references/tools.md";

static FILE_WRITE_LOCK: Mutex<()> = Mutex::new(());

/// Returns the IDE configuration directory (matching `crawrad_project::workspace::config_folder`).
pub fn config_folder() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    }?;
    let ours = base.join(if cfg!(windows) { "CrawRAD" } else { "crawrad" });
    std::fs::create_dir_all(&ours).ok()?;
    Some(ours)
}

fn resolved_config_folder() -> PathBuf {
    config_folder().unwrap_or_else(|| {
        let base = std::env::temp_dir();
        base.join(if cfg!(windows) { "CrawRAD" } else { "crawrad" })
    })
}

/// Returns the absolute path where the MCP manual should be written.
pub fn manual_file_path() -> PathBuf {
    resolved_config_folder().join(MANUAL_FILE_NAME)
}

/// Returns the directory holding the MCP server's own generated skill (`<config>/skills/crawrad-mcp`).
pub fn server_skill_dir() -> PathBuf {
    resolved_config_folder()
        .join("skills")
        .join(SERVER_SKILL_NAME)
}

/// Purpose descriptions for each tool family.
pub fn family_purpose(family: &str) -> &'static str {
    match family {
        "acp" => "Agent Client Protocol integration and external assistant connections.",
        "action" => "Action list management and action trigger execution.",
        "ai" => "AI assistant configuration, context management, and completions.",
        "align" => "Visual component alignment and distribution in the form designer.",
        "binding" => "Data binding and dataset connections for visual controls.",
        "build" => "Project compilation, syntax checking, and build diagnostics.",
        "chat" => "Chat sessions, messaging, and prompt interactions.",
        "code" => "Safe source code reading with content hash and verified atomic editing.",
        "collection" => "Component collection item editing and management.",
        "component" => "Form component manipulation, palette insertion, and deletion.",
        "data" => "Data Explorer connections, schema trees, table pages, pending edits, and SQL.",
        "debug" => "Debugging sessions, breakpoints, stepping, and execution inspection.",
        "designer" => "Visual form designer operations, selection, and widget manipulation.",
        "dialog" => "System dialogs and modal prompt interactions.",
        "edit" => "Buffer editing operations including undo, redo, and clipboard.",
        "editor" => "Code editor navigation, bookmarks, folding, and buffer controls.",
        "event" => "Component event handler inspection and navigation.",
        "explorer" => "Project tree and file explorer navigation.",
        "file" => "File operations, opening, saving, closing, and tab management.",
        "flow" => "Flow diagram editing for .crawflow games.",
        "form" => "Form file operations and form creation.",
        "help" => "IDE documentation and help resources.",
        "ide" => "Global IDE actions and command invocation.",
        "inspector" => "Object Inspector property and event editing.",
        "layout" => "Visual layout anchors, docking, and spatial positioning.",
        "lsp" => "Language Server Protocol queries (definition, hover, references).",
        "order" => "Component visual z-order, tab order, and hierarchy.",
        "page" => "Multi-page container and notebook tab navigation.",
        "project" => "Project lifecycle, configuration, units, and execution.",
        "review" => "Code diff inspection and pending change review guards.",
        "run" => "Process runner and external command execution.",
        "skills" => {
            "Procedural skills catalogue with integrity verification, origin tagging, and untrusted-input framing."
        }
        "strings" => "String list and text collection property editing.",
        "templates" => "User-installed cargo-generate project templates.",
        "tools" => "IDE external tools and utility execution.",
        "view" => "View toggling, layout switching, and panel visibility.",
        _ => "Tools and operations for this family.",
    }
}

/// Formats a single tool definition for the manual.
pub fn format_tool_entry(tool: &ToolDefinition) -> String {
    let desc = tool.description.replace(['\r', '\n'], " ");
    let mut params_str = String::new();
    if let Some(props) = tool
        .input_schema
        .get("properties")
        .and_then(|p| p.as_object())
        .filter(|props| !props.is_empty())
    {
        let required: HashSet<&str> = tool
            .input_schema
            .get("required")
            .and_then(|r| r.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str()).collect())
            .unwrap_or_default();
        let mut keys: Vec<&String> = props.keys().collect();
        keys.sort();
        let param_parts: Vec<String> = keys
            .into_iter()
            .map(|k| {
                if required.contains(k.as_str()) {
                    format!("{k} [required]")
                } else {
                    k.clone()
                }
            })
            .collect();
        params_str = format!(" ({})", param_parts.join(", "));
    }
    format!("- {}{}: {}", tool.name, params_str, desc)
}

/// Generates the full markdown text of the MCP tool manual from a slice of tool definitions.
pub fn generate_manual_markdown(tools: &[ToolDefinition]) -> String {
    let count = tools.len();

    let mut families: std::collections::BTreeMap<String, Vec<&ToolDefinition>> =
        std::collections::BTreeMap::new();
    for tool in tools {
        let prefix = tool.name.split('.').next().unwrap_or("general").to_string();
        families.entry(prefix).or_default().push(tool);
    }
    let family_count = families.len();

    let mut out = String::with_capacity(64 * 1024);

    out.push_str("# CrawRAD IDE MCP Tool Manual\n\n");
    out.push_str(&format!(
        "This manual is generated directly from the running CrawRAD IDE tool catalogue (`build_tools_list()`). It documents all {count} tools across {family_count} families available over the Model Context Protocol.\n\n"
    ));

    out.push_str("## Non-Negotiable Operational Rules\n\n");
    out.push_str(
        "- View affinity: The IDE operates in distinct view modes. Code tools require the code editor view, while form and designer tools require the Form Designer view. If the IDE is in the other view, call `ide.run_action` with `id: \"view.toggle_code\"` (the F12 action) to switch views before invoking the tool.\n",
    );
    out.push_str(
        "- Safe edits: Modifying code via `code.edit` strictly requires a matching `base_hash` obtained from a prior `code.read` on the target file buffer to guarantee synchronization and prevent clobbering concurrent changes.\n",
    );
    out.push_str(
        "- Run vs build: Prefer `project.run` over `run.start`. `project.run` generates source code from form definitions through the project's own generator, builds the project, and launches it (the path taken by the Run button). In contrast, `run.start` merely invokes `cargo run` directly and bypasses form code generation.\n",
    );
    out.push_str(
        "- Proposed edits and diff reviews: Code and form edits are proposed changes that create a pending diff review. They require `review.accept` to land or `review.reject` to discard. Pending reviews must be resolved before saving.\n\n",
    );

    out.push_str("## Error Recovery\n\n");
    out.push_str(
        "When a tool is invoked in the wrong IDE view, the server returns an error response with error code `wrong-view-code` (if a form or designer tool was called while the code editor is active) or `wrong-view-design` (if a code tool was called while the form designer is active), stating that the required view is not active.\n",
    );
    out.push_str("To recover from a wrong-view rejection:\n");
    out.push_str(
        "1. Call `ide.run_action` with `id: \"view.toggle_code\"` (the F12 action) to switch to the required view.\n",
    );
    out.push_str("2. Resend the original tool call once the view switch has completed.\n\n");

    out.push_str("## Tool Catalogue by Family\n\n");
    for (family, mut list) in families {
        list.sort_by_key(|t| &t.name);
        let purpose = family_purpose(&family);
        out.push_str(&format!(
            "### {family} ({} tools)\nPurpose: {purpose}\n",
            list.len()
        ));
        for tool in list {
            out.push_str(&format_tool_entry(tool));
            out.push('\n');
        }
        out.push('\n');
    }

    out
}

/// Generates the `SKILL.md` document for the MCP server's own skill.
///
/// Includes YAML frontmatter (`name`, `description`, `when_to_use`) and the
/// server's operating rules. The full tool catalogue lives in the supporting
/// file `references/tools.md`, never inline here.
pub fn generate_server_skill_markdown() -> String {
    format!(
        "---\n\
        name: {SERVER_SKILL_NAME}\n\
        description: Operating rules for driving a running CrawRAD IDE instance over MCP.\n\
        when_to_use: Read before issuing operational tool calls to this CrawRAD IDE MCP server.\n\
        ---\n\n\
        # CrawRAD IDE MCP Skill\n\n\
        This MCP server drives a running classic RAD IDE with two distinct views: a visual Form Designer and a code editor.\n\n\
        ## Operating Rules\n\n\
        - **View affinity**: Code tools require the code editor view, while form and designer tools require the Form Designer view.\n\
        - **Wrong-view recovery**: Invoking a tool in the other view returns error code `wrong-view-code` (form or designer tool called while the code editor is active) or `wrong-view-design` (code tool called while the Form Designer is active). Recover by calling `ide.run_action` with `id: \"view.toggle_code\"` (the F12 action) to switch views, then resend the original tool call.\n\
        - **Prefer `project.run` over `run.start`**: `project.run` generates the form code through the project's own generator, builds, and launches, which is the path the Run button takes. `run.start` is bare `cargo run` and skips form code generation.\n\
        - **Proposed edits and diff review**: An edit is PROPOSED and waits as a pending diff review in the editor. Call `review.accept` to land it before saving.\n\n\
        ## Tool Catalogue\n\n\
        The full tool catalogue lives in the supporting file [{SERVER_SKILL_TOOLS_REF}]({SERVER_SKILL_TOOLS_REF}). Read it with `skills.read` using `name: \"{SERVER_SKILL_NAME}\"` and `file: \"{SERVER_SKILL_TOOLS_REF}\"`.\n"
    )
}

fn write_if_changed(path: &Path, content: &str) -> std::io::Result<()> {
    if let Ok(existing) = std::fs::read_to_string(path)
        && existing == content
    {
        return Ok(());
    }
    std::fs::write(path, content)
}

fn write_server_skill_contents(dir: &Path, tools_markdown: &str) -> std::io::Result<PathBuf> {
    let _guard = FILE_WRITE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let ref_path = dir.join(SERVER_SKILL_TOOLS_REF);
    if let Some(ref_parent) = ref_path.parent() {
        std::fs::create_dir_all(ref_parent)?;
    }
    write_if_changed(
        &dir.join(crate::skills::SKILL_FILE_NAME),
        &generate_server_skill_markdown(),
    )?;
    write_if_changed(&ref_path, tools_markdown)?;
    Ok(dir.to_path_buf())
}

/// Writes the server's own skill files (`SKILL.md` and `references/tools.md`)
/// into `dir`, reusing [`generate_manual_markdown`] for `references/tools.md`.
pub fn write_server_skill_to(dir: &Path, tools: &[ToolDefinition]) -> std::io::Result<PathBuf> {
    let tools_markdown = generate_manual_markdown(tools);
    write_server_skill_contents(dir, &tools_markdown)
}

/// Writes the server's own skill files to disk in [`server_skill_dir`].
pub fn write_server_skill() -> std::io::Result<PathBuf> {
    let dir = server_skill_dir();
    let tools = crate::tools::build_tools_list();
    write_server_skill_to(&dir, &tools)
}

/// Ensures the server's own skill is written to disk, returning its directory path.
pub fn ensure_server_skill_written() -> PathBuf {
    match write_server_skill() {
        Ok(dir) => dir,
        Err(_) => server_skill_dir(),
    }
}

/// Writes the full manual to disk in the IDE configuration directory and
/// refreshes the server's own skill files alongside it.
pub fn write_manual() -> std::io::Result<PathBuf> {
    let tools = crate::tools::build_tools_list();
    let content = generate_manual_markdown(&tools);
    let _ = write_server_skill_contents(&server_skill_dir(), &content);
    let _guard = FILE_WRITE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = manual_file_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    write_if_changed(&path, &content)?;
    Ok(path)
}

/// Ensures the manual is written to disk, returning its absolute path.
pub fn ensure_manual_written() -> PathBuf {
    match write_manual() {
        Ok(path) => path,
        Err(_) => manual_file_path(),
    }
}

#[cfg(test)]
#[path = "test/manual/test.rs"]
mod tests;
