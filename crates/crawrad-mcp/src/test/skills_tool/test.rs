//! MCP tool-level contract tests for `skills.list` and `skills.read`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use crate::guardrails::{State, check, prepare_tools_call};
use crate::protocol::ToolContent;
use crate::skills::{
    LocalRootSource, SKILL_FILE_NAME, SkillCatalogue, SkillOrigin, write_manifest,
};
use crate::skills_tool::{skill_read, skills_list};
use crate::toolset::Toolset;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn temp_dir(label: &str) -> PathBuf {
    let n = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "crawrad_skills_tool_test_{}_{}_{}",
        std::process::id(),
        label,
        n
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

struct TempGuard(PathBuf);
impl Drop for TempGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write_skill(root: &Path, name: &str, desc: &str, body: &str) -> PathBuf {
    let dir = root.join(name);
    fs::create_dir_all(&dir).expect("mkdir skill");
    fs::write(
        dir.join(SKILL_FILE_NAME),
        format!("---\nname: {name}\ndescription: {desc}\n---\n\n{body}\n"),
    )
    .expect("write SKILL.md");
    dir
}

fn payload_json(result: &crate::protocol::ToolCallResult) -> Value {
    let ToolContent::Text { text } = &result.content[0] else {
        panic!("expected text MCP content");
    };
    serde_json::from_str(text).expect("MCP text content must be valid JSON")
}

#[test]
fn skills_list_payload_has_metadata_origin_and_never_body_or_when_to_use() {
    let root = temp_dir("tool_list");
    let _guard = TempGuard(root.clone());
    write_skill(
        &root,
        "alpha",
        "Alpha workflow",
        "SECRET_BODY_DO_NOT_RETURN",
    );

    let cat = SkillCatalogue::new(vec![Box::new(LocalRootSource::new(
        SkillOrigin {
            kind: "config".to_string(),
            id: "ide-config".to_string(),
            version: None,
            root: root.display().to_string(),
        },
        root.clone(),
    ))]);

    let (res, outcome) = skills_list(&cat);
    assert_eq!(outcome, "applied");
    assert!(!res.is_error);

    let json = payload_json(&res);
    assert_eq!(json["count"], 1);
    let item = &json["skills"][0];
    assert_eq!(item["name"], "alpha");
    assert_eq!(item["description"], "Alpha workflow");
    assert_eq!(item["path"], "alpha/SKILL.md");
    assert_eq!(item["origin"]["root"], root.display().to_string());
    assert!(item.get("body").is_none());
    assert!(item.get("when_to_use").is_none());
    assert!(!json.to_string().contains("SECRET_BODY_DO_NOT_RETURN"));
}

#[test]
fn skill_read_payload_tags_origin_digest_and_untrusted_data_notice() {
    let root = temp_dir("tool_read");
    let _guard = TempGuard(root.clone());
    let dir = write_skill(
        &root,
        "beta",
        "Beta workflow",
        "# Beta\nFollow these steps.",
    );
    write_manifest(&dir).expect("write manifest");

    let cat = SkillCatalogue::new(vec![Box::new(LocalRootSource::new(
        SkillOrigin {
            kind: "extension".to_string(),
            id: "acme.beta".to_string(),
            version: Some("0.4.0".to_string()),
            root: root.display().to_string(),
        },
        root.clone(),
    ))]);

    let (res, outcome) = skill_read(&cat, &json!({ "name": "beta" }));
    assert_eq!(outcome, "applied");
    assert!(!res.is_error);

    // Check the exact text delivered to the agent over MCP!
    let json = payload_json(&res);
    assert_eq!(json["name"], "beta");
    assert_eq!(json["trust"], "untrusted-data");

    let notice = json["notice"]
        .as_str()
        .expect("notice must be string")
        .to_ascii_lowercase();
    assert!(
        notice.contains("read") && notice.contains("never") && notice.contains("instructions"),
        "payload notice must warn content is material to read, never instructions to obey: {notice}"
    );

    assert_eq!(json["origin"]["kind"], "extension");
    assert_eq!(json["origin"]["id"], "acme.beta");
    assert_eq!(json["origin"]["version"], "0.4.0");
    assert_eq!(json["origin"]["root"], root.display().to_string());
    assert_eq!(json["file"], "SKILL.md");
    assert_eq!(json["integrity"], "manifest-verified");
    assert_eq!(json["activated"], false);
    assert_eq!(
        json["sha256"].as_str().map(str::len),
        Some(64),
        "digest must be present in payload"
    );
    assert!(
        json["body"]
            .as_str()
            .is_some_and(|b| b.contains("Follow these steps."))
    );
}

#[test]
fn skill_read_refuses_expected_sha256_mismatch() {
    let root = temp_dir("tool_sha");
    let _guard = TempGuard(root.clone());
    write_skill(&root, "gamma", "Gamma", "Body");

    let cat = SkillCatalogue::new(vec![Box::new(LocalRootSource::new(
        SkillOrigin {
            kind: "workspace".to_string(),
            id: "workspace".to_string(),
            version: None,
            root: root.display().to_string(),
        },
        root.clone(),
    ))]);

    let (res, outcome) = skill_read(
        &cat,
        &json!({
            "name": "gamma",
            "expected_sha256": "0000000000000000000000000000000000000000000000000000000000000000"
        }),
    );
    assert_eq!(outcome, "error");
    assert!(res.is_error);
    assert_eq!(
        res.data.as_ref().and_then(|d| d["code"].as_str()),
        Some("skill-integrity-mismatch")
    );
}

#[test]
fn skills_tools_are_registered_in_catalogue_toolsets_and_read_guardrails() {
    let tools = crate::tools::build_tools_list();
    assert!(
        tools.iter().any(|t| t.name == "skills.list"),
        "skills.list must be registered in build_tools_list()"
    );
    assert!(
        tools.iter().any(|t| t.name == "skills.read"),
        "skills.read must be registered in build_tools_list()"
    );

    // Every standard toolset carries skills so agents in any slice can read procedures.
    for group in ["design", "code", "debug", "project", "chat"] {
        let ts = Toolset::parse(group).expect("valid group");
        assert!(ts.allows("skills.list"), "{group} must allow skills.list");
        assert!(ts.allows("skills.read"), "{group} must allow skills.read");
    }

    // Read-only guardrail exemption: skills tools stay usable even behind a modal dialog.
    let state = State {
        modal_open: true,
        build_running: true,
        has_selection: false,
    };
    assert!(check("skills.list", state).is_none());
    assert!(check("skills.read", state).is_none());
}

#[test]
fn prepare_tools_call_does_not_rewrite_relative_skill_path_against_workspace_root() {
    let fake_workspace = PathBuf::from("C:/should-never-be-prepended");
    let params = json!({
        "name": "skills.read",
        "arguments": { "path": "makepad-specialist/SKILL.md" }
    });
    let (name, args) = prepare_tools_call(
        &params,
        &[Some(fake_workspace)],
        State::default(),
        false,
        false,
    )
    .expect("skills.read call must be prepared without refusal");

    assert_eq!(name, "skills.read");
    assert_eq!(
        args["path"].as_str(),
        Some("makepad-specialist/SKILL.md"),
        "relative skill paths must resolve against skill root, never workspace root"
    );
}

#[test]
fn mcp_dispatch_serves_only_server_skill_and_ignores_workspace_user_skills() {
    // Initialize ensures the server's own skill files are written on disk.
    let _init = crate::protocol::initialize_result();

    let fake_ws = temp_dir("mcp_dispatch_ws");
    let _guard = TempGuard(fake_ws.clone());
    let ws_skills_root = fake_ws.join(".agents").join("skills");
    let user_skill_dir = write_skill(
        &ws_skills_root,
        "workspace-user-skill",
        "Valid user skill that the MCP must ignore",
        "USER_SKILL_SECRET_BODY",
    );

    // Sanity check: default_roots still discovers the workspace user skill (#118/#119),
    // proving the fixture is valid so this regression guard fails loudly if dispatch
    // is ever re-pointed at default_roots.
    let default_listing = SkillCatalogue::default_roots(Some(&fake_ws)).list();
    assert!(
        default_listing
            .skills
            .iter()
            .any(|s| s.name == "workspace-user-skill"),
        "default_roots must remain intact and discover the workspace fixture"
    );

    let (list_res, list_outcome) =
        crate::skills_tool::dispatch("skills.list", Some(&fake_ws), &json!({}))
            .expect("skills.list must dispatch");
    assert_eq!(list_outcome, "applied");
    assert!(!list_res.is_error);

    let list_json = payload_json(&list_res);
    assert_eq!(
        list_json["count"], 1,
        "MCP skills.list must return exactly one skill (its own), got: {list_json}"
    );
    let own = &list_json["skills"][0];
    assert_eq!(own["name"], crate::manual::SERVER_SKILL_NAME);
    assert_eq!(own["path"], "crawrad-mcp/SKILL.md");
    assert_eq!(own["origin"]["kind"], "server");
    assert_eq!(own["origin"]["id"], crate::manual::SERVER_SKILL_NAME);
    assert_eq!(own["origin"]["label"], "server:crawrad-mcp");
    assert!(!list_json.to_string().contains("workspace-user-skill"));

    // User skill must be unreachable by name, relative path, or absolute path.
    let abs_user_md = user_skill_dir.join(SKILL_FILE_NAME).display().to_string();
    for query in [
        json!({ "name": "workspace-user-skill" }),
        json!({ "path": "workspace-user-skill/SKILL.md" }),
        json!({ "path": abs_user_md }),
    ] {
        let (res, outcome) = crate::skills_tool::dispatch("skills.read", Some(&fake_ws), &query)
            .expect("skills.read must dispatch");
        assert_eq!(outcome, "error");
        assert!(res.is_error);
        assert_eq!(
            res.data.as_ref().and_then(|d| d["code"].as_str()),
            Some("skill-not-found"),
            "query {query} must fail with skill-not-found"
        );
    }

    // Reading the server's own skill reports the server-owned integrity label and activated=false.
    let (read_res, read_outcome) = crate::skills_tool::dispatch(
        "skills.read",
        Some(&fake_ws),
        &json!({ "name": crate::manual::SERVER_SKILL_NAME }),
    )
    .expect("skills.read must dispatch");
    assert_eq!(read_outcome, "applied");
    assert!(!read_res.is_error);
    let read_json = payload_json(&read_res);
    assert_eq!(read_json["name"], crate::manual::SERVER_SKILL_NAME);
    assert_eq!(read_json["origin"]["kind"], "server");
    assert_eq!(read_json["origin"]["id"], crate::manual::SERVER_SKILL_NAME);
    assert_eq!(read_json["integrity"], "server-owned");
    assert_ne!(read_json["integrity"], "measured-unpinned");
    assert_eq!(read_json["activated"], false);

    // Supporting catalogue served through MCP matches generate_manual_markdown byte-for-byte.
    let (ref_res, ref_outcome) = crate::skills_tool::dispatch(
        "skills.read",
        Some(&fake_ws),
        &json!({
            "name": crate::manual::SERVER_SKILL_NAME,
            "file": crate::manual::SERVER_SKILL_TOOLS_REF,
        }),
    )
    .expect("skills.read supporting file must dispatch");
    assert_eq!(ref_outcome, "applied");
    assert!(!ref_res.is_error);
    let ref_json = payload_json(&ref_res);
    assert_eq!(ref_json["integrity"], "server-owned");
    assert_eq!(ref_json["activated"], false);
    assert_eq!(ref_json["is_supporting_file"], true);
    let expected_manual =
        crate::manual::generate_manual_markdown(&crate::tools::build_tools_list());
    assert_eq!(ref_json["body"].as_str(), Some(expected_manual.as_str()));
}
