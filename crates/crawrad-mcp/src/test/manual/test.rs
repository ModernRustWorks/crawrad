//! Unit tests for the server-owned skill generator and writer beside the MCP manual.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::json;

use super::*;
use crate::skills::{SKILL_FILE_NAME, parse_frontmatter_str};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn temp_dir(label: &str) -> PathBuf {
    let n = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "crawrad_manual_test_{}_{}_{}",
        std::process::id(),
        label,
        n
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp test dir");
    dir
}

struct TempGuard(PathBuf);
impl Drop for TempGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn server_skill_dir_is_under_config_skills_crawrad_mcp() {
    let manual_path = manual_file_path();
    let config_dir = manual_path.parent().expect("manual path has parent dir");
    let expected = config_dir.join("skills").join(SERVER_SKILL_NAME);
    assert_eq!(server_skill_dir(), expected);
}

#[test]
fn generated_server_skill_carries_frontmatter_operating_rules_and_no_catalogue() {
    let md = generate_server_skill_markdown();

    assert!(
        md.starts_with("---\n"),
        "SKILL.md must start with YAML frontmatter delimiter"
    );
    let frontmatter_end = md[4..]
        .find("\n---\n")
        .expect("SKILL.md must close YAML frontmatter with ---");
    let frontmatter = &md[4..4 + frontmatter_end];
    let body = &md[4 + frontmatter_end + 5..];

    assert!(frontmatter.contains("name: crawrad-mcp"));
    assert!(frontmatter.contains("description:"));
    assert!(frontmatter.contains("when_to_use:"));

    let parsed = parse_frontmatter_str(&md, "crawrad-mcp/SKILL.md")
        .expect("server SKILL.md frontmatter must parse cleanly");
    assert_eq!(parsed.name, SERVER_SKILL_NAME);
    assert!(!parsed.description.is_empty());
    assert!(parsed.listed);

    // Required operating rules.
    assert!(body.contains("code editor") && body.contains("Form Designer"));
    assert!(body.contains("wrong-view-code") && body.contains("wrong-view-design"));
    assert!(
        body.contains("ide.run_action")
            && body.contains("view.toggle_code")
            && body.contains("F12")
    );
    assert!(body.contains("project.run") && body.contains("run.start"));
    assert!(body.contains("generator") && body.contains("cargo run"));
    assert!(body.contains("PROPOSED") && body.contains("review.accept"));

    // Closing pointer to supporting catalogue by relative path.
    assert!(
        body.contains(SERVER_SKILL_TOOLS_REF),
        "SKILL.md body must point to {SERVER_SKILL_TOOLS_REF}"
    );

    // Body must NOT contain the tool catalogue inline.
    assert!(
        md.len() < 4096,
        "server SKILL.md should remain compact (< 4 KB), got {} bytes",
        md.len()
    );
    assert!(
        !body.contains("## Tool Catalogue by Family"),
        "SKILL.md body must not inline the tool catalogue"
    );
    assert!(
        !body.contains("align.left") && !body.contains("inspector.set_property"),
        "SKILL.md body must not list individual catalogue tools"
    );
}

#[test]
fn write_server_skill_supporting_catalogue_equals_generate_manual_markdown() {
    let root = temp_dir("skill_tools_eq");
    let _guard = TempGuard(root.clone());
    let skill_dir = root.join(SERVER_SKILL_NAME);

    // Verify with a focused slice first.
    let sample = vec![
        ToolDefinition {
            name: "alpha.one".to_string(),
            description: "First sample tool".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": { "target": { "type": "string" } },
                "required": ["target"]
            }),
        },
        ToolDefinition {
            name: "beta.two".to_string(),
            description: "Second sample tool".to_string(),
            input_schema: json!({ "type": "object", "properties": {} }),
        },
    ];
    let written_dir = write_server_skill_to(&skill_dir, &sample).expect("write sample skill");
    assert_eq!(written_dir, skill_dir);
    assert_eq!(
        fs::read_to_string(skill_dir.join(SKILL_FILE_NAME)).expect("read SKILL.md"),
        generate_server_skill_markdown()
    );
    assert_eq!(
        fs::read_to_string(skill_dir.join(SERVER_SKILL_TOOLS_REF))
            .expect("read references/tools.md"),
        generate_manual_markdown(&sample)
    );

    // Verify overwrite with the full live tool list matches generate_manual_markdown byte-for-byte.
    let live_tools = crate::tools::build_tools_list();
    write_server_skill_to(&skill_dir, &live_tools).expect("write live skill");
    assert_eq!(
        fs::read_to_string(skill_dir.join(SERVER_SKILL_TOOLS_REF))
            .expect("read live references/tools.md"),
        generate_manual_markdown(&live_tools)
    );
}

#[test]
fn write_server_skill_to_unwritable_target_returns_io_error() {
    let root = temp_dir("unwritable");
    let _guard = TempGuard(root.clone());
    let blocker = root.join("not-a-directory");
    fs::write(&blocker, "occupied").expect("write blocking file");

    let result = write_server_skill_to(&blocker, &[]);
    assert!(
        result.is_err(),
        "writing server skill into a regular file path must return Err"
    );
}
