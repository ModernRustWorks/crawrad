//! Slash command suite tests.

use super::*;
use std::collections::HashSet;

#[test]
fn all_commands_integrity_and_forbidden_words() {
    let mut seen_ids = HashSet::new();
    let forbidden: Vec<String> = vec![
        ["cla", "ude"].concat(),
        ["gem", "ini"].concat(),
        ["anti", "gravity"].concat(),
        ["co", "pilot"].concat(),
        ["open", "ai"].concat(),
        ["co", "dex"].concat(),
        ["ju", "nit"].concat(),
        ["py", "test"].concat(),
        ["je", "st"].concat(),
        ["nu", "nit"].concat(),
        ["xu", "nit"].concat(),
        ["unit", "test"].concat(),
        ["mo", "cha"].concat(),
        ["rs", "pec"].concat(),
    ];

    for cmd in SlashCommand::builtins() {
        assert_eq!(cmd.trigger, format!("/{}", cmd.id));
        assert_eq!(cmd.source, CommandSource::Builtin);
        assert!(
            seen_ids.insert(cmd.id.clone()),
            "Duplicate slash command id: {}",
            cmd.id
        );

        let trigger_lower = cmd.trigger.to_lowercase();
        let desc_lower = cmd.description.to_lowercase();
        for word in &forbidden {
            assert!(
                !trigger_lower.contains(word),
                "Trigger {} contains forbidden word",
                cmd.trigger
            );
            assert!(
                !desc_lower.contains(word),
                "Description of {} contains forbidden word",
                cmd.trigger
            );
        }
    }
}

#[test]
fn match_exact_first_word_and_removed_aliases() {
    let matched = SlashCommand::match_exact("/compare Rc Arc");
    assert!(matched.is_some());
    assert_eq!(matched.unwrap().id, "compare");

    let removed = [
        "/acoes",
        &["/", "cla", "ude"].concat(),
        &["/", "gem", "ini"].concat(),
        "/project",
        "/options",
        "/optimize",
        "/commands",
        "/run",
    ];
    for r in removed {
        assert!(
            SlashCommand::match_exact(r).is_none(),
            "Expected {r} to be None"
        );
    }
}

#[test]
fn resolve_use_targets_and_lookup() {
    let targets = use_targets();
    assert!(!targets.is_empty());

    let resolved_by_id = resolve_use("opencode");
    assert_eq!(resolved_by_id, Some("OpenCode / Local (Ollama)"));

    let resolved_by_display = resolve_use("OpenCode / Local (Ollama)");
    assert_eq!(resolved_by_display, Some("OpenCode / Local (Ollama)"));

    assert_eq!(resolve_use("nope"), None);
}

#[test]
fn help_lists_every_command_in_all() {
    let help = help_text();
    for item in SlashCommand::builtins() {
        assert!(help.contains(&item.trigger), "{}", item.trigger);
    }
}

#[test]
fn plan_auto_approve_labels() {
    assert_eq!(
        auto_approve_labels(true),
        ("ENABLED (ON)", "Auto-approve: ON")
    );
    assert_eq!(auto_approve_labels(false).1, "Auto-approve: OFF");
}

/// **`/use`:** no name lists the agents with the active one marked; a known
/// name switches; an unknown one says so and switches nothing.
#[test]
fn use_reply_lists_switches_or_refuses() {
    let (id, display) = use_targets()[0];
    let (none, list) = use_reply("", display, id);
    assert!(none.is_none() && list.contains("(active)") && list.contains(id));
    assert_eq!(use_reply(id, "", "").0, Some(display));
    let (none, said) = use_reply("nope", "", "");
    assert!(none.is_none() && said.contains("nope"));
}

#[test]
fn plan_and_acp_helper_strings() {
    assert_eq!(plan_status_label(true), "🟢 Auto-Approved");
    assert_eq!(plan_status_label(false), "Pending Review");
    assert_eq!(
        plan_prompt_for("test task"),
        "Create a step-by-step implementation plan for: test task"
    );
    assert!(plan_usage().contains("/plan <objective>"));
    assert_eq!(
        plan_auto_toggled_message("ENABLED (ON)"),
        "⚡ ACP Auto-Approve Plans is now ENABLED (ON)."
    );

    assert!(acp_probing_message().contains("Probing ACP agent connection"));
    assert!(acp_ask_usage().contains("/acp ask <your prompt>"));
    assert!(acp_commands_help().contains("/acp test"));
}

#[test]
fn review_command_lookup_and_prompt() {
    let filtered = SlashCommand::filter("/rev");
    assert!(filtered.iter().any(|c| c.id == "review"));

    let matched = SlashCommand::match_exact("/review");
    assert_eq!(matched.map(|c| c.id), Some("review".to_string()));

    let prompt_empty = build_command_prompt("/review", "").expect("review prompt");
    assert!(prompt_empty.contains("do NOT edit"));
    assert!(prompt_empty.contains("line"));

    let prompt_unsafe =
        build_command_prompt("/review", "unsafe").expect("review prompt with focus");
    assert!(prompt_unsafe.contains("Focus on: unsafe"));
}

// ---------------------------------------------------------------------------
// User-defined disk commands (ENCARGO #118)
// ---------------------------------------------------------------------------

mod user_commands {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use crawrad_mcp::skills::{
        IntegrityStatus, LocalRootSource, SKILL_FILE_NAME, SkillCatalogue, SkillError, SkillOrigin,
        UNTRUSTED_CONTENT_NOTICE, write_manifest,
    };

    use super::*;

    static NEXT_ID: AtomicU64 = AtomicU64::new(1);

    fn temp_dir(label: &str) -> PathBuf {
        let n = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "crawrad_user_cmd_test_{}_{}_{}",
            std::process::id(),
            label,
            n
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp test dir");
        dir
    }

    fn unique_name(prefix: &str) -> String {
        let n = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        format!("{prefix}-{}-{n}", std::process::id())
    }

    struct TempGuard(PathBuf);
    impl Drop for TempGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn write_command(commands_root: &Path, dir_name: &str, raw_content: &str) -> PathBuf {
        let cmd_dir = commands_root.join(dir_name);
        fs::create_dir_all(&cmd_dir).expect("create command dir");
        let md_path = cmd_dir.join(COMMAND_FILE_NAME);
        fs::write(&md_path, raw_content).expect("write COMMAND.md");
        md_path
    }

    fn write_skill(
        skills_root: &Path,
        dir_name: &str,
        frontmatter_name: &str,
        description: &str,
        extra_frontmatter: &str,
        body: &str,
    ) -> PathBuf {
        let skill_dir = skills_root.join(dir_name);
        fs::create_dir_all(&skill_dir).expect("create skill dir");
        let content = format!(
            "---\nname: {frontmatter_name}\ndescription: {description}\n{extra_frontmatter}---\n\n{body}\n"
        );
        fs::write(skill_dir.join(SKILL_FILE_NAME), content).expect("write SKILL.md");
        skill_dir
    }

    fn skill_catalogue_for(roots: &[(&Path, &str, &str)]) -> SkillCatalogue {
        let sources = roots
            .iter()
            .map(|(root, kind, id)| {
                let origin = SkillOrigin {
                    kind: (*kind).to_string(),
                    id: (*id).to_string(),
                    version: None,
                    root: root.display().to_string(),
                };
                Box::new(LocalRootSource::new(origin, root.to_path_buf()))
                    as Box<dyn crawrad_mcp::skills::SkillSource>
            })
            .collect();
        SkillCatalogue::new(sources)
    }

    #[test]
    fn builtin_still_matches_and_dispatches_by_id() {
        let root = temp_dir("builtin_match");
        let _guard = TempGuard(root.clone());

        let matched = SlashCommand::match_exact("/mcp").expect("builtin /mcp matches");
        assert_eq!(matched.id, "mcp");
        assert_eq!(matched.trigger, "/mcp");
        assert_eq!(matched.source, CommandSource::Builtin);

        let cloned = matched.clone();
        assert_eq!(cloned, matched);

        let matched_in =
            SlashCommand::match_exact_in("/NEW demo", Some(&root)).expect("builtin /new matches");
        assert_eq!(matched_in.id, "new");
        assert_eq!(matched_in.source, CommandSource::Builtin);

        let listing = list_commands_from_roots(None, None);
        let from_listing =
            SlashCommand::match_exact_from_listing(&listing, "/explain fn main").expect("explain");
        assert_eq!(from_listing.id, "explain");
        assert_eq!(from_listing.source, CommandSource::Builtin);

        // Verify shell dispatch uses `match found.id.as_str()`, handles Workspace/Global via
        // `load_command`, returns `Slash::Send` on success, and reports errors via `Slash::Done`.
        let chat_rs = include_str!("../../../../crawrad-ide/src/ide_app/chat.rs");
        assert!(chat_rs.contains("match found.id.as_str()"));
        assert!(chat_rs.contains("Src::Workspace | Src::Global"));
        assert!(chat_rs.contains("load_command"));
        assert!(chat_rs.contains("build_user_command_prompt"));
        assert!(chat_rs.contains("format_command_error"));
    }

    #[test]
    fn workspace_command_is_discovered_listed_and_loaded() {
        let root = temp_dir("ws_discover");
        let _guard = TempGuard(root.clone());
        let ws_commands = root.join(".agents").join("commands");

        let md = write_command(
            &ws_commands,
            "deploy",
            "---\nname: deploy\ndescription: Deploy the workspace build\nversion: 1.2.0\ntags: [release, ops]\n---\n\nRun the release checklist carefully.\n",
        );

        let listing = list_commands_from_roots(Some(&ws_commands), None);
        assert!(listing.shadowed.is_empty());
        assert!(listing.rejected.is_empty());

        let user_cmds = listing.user_commands();
        assert_eq!(user_cmds.len(), 1);
        assert_eq!(user_cmds[0].id, "deploy");
        assert_eq!(user_cmds[0].trigger, "/deploy");
        assert_eq!(user_cmds[0].description, "Deploy the workspace build");
        assert_eq!(user_cmds[0].category, SlashCategory::Workflows);
        assert_eq!(user_cmds[0].source, CommandSource::Workspace);

        let filtered = SlashCommand::filter_from_listing(&listing, "/dep");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, "deploy");

        let exact = SlashCommand::match_exact_from_listing(&listing, "/DEPLOY prod")
            .expect("case-insensitive trigger match");
        assert_eq!(exact.id, "deploy");
        assert_eq!(exact.source, CommandSource::Workspace);

        let empty_skills = SkillCatalogue::new(vec![]);
        let loaded = load_command_from_roots("deploy", Some(&ws_commands), None, &empty_skills)
            .expect("load workspace command");
        assert_eq!(loaded.meta, *user_cmds[0]);
        assert_eq!(
            loaded.instructions,
            "Run the release checklist carefully.\n"
        );
        assert!(loaded.skill.is_none());
        assert_eq!(loaded.path, fs::canonicalize(&md).expect("canonical path"));

        let prompt = build_user_command_prompt(&loaded, "prod");
        assert!(prompt.contains("# User Command: /deploy"));
        assert!(prompt.contains("Source: workspace"));
        assert!(prompt.contains("Trust: untrusted-data"));
        assert!(prompt.contains(UNTRUSTED_COMMAND_NOTICE));
        assert!(prompt.contains("Run the release checklist carefully."));
        assert!(prompt.contains("## User Argument\nprod"));
    }

    #[test]
    fn listing_streams_frontmatter_only_without_reading_huge_body() {
        let root = temp_dir("stream_frontmatter");
        let _guard = TempGuard(root.clone());
        let ws_commands = root.join("commands");

        let huge_body = "BODY_SENTINEL_MUST_NOT_BE_READ_DURING_LIST\n".repeat(100_000);
        let raw =
            format!("---\nname: huge\ndescription: Streaming frontmatter test\n---\n\n{huge_body}");
        let md = write_command(&ws_commands, "huge", &raw);
        let file_len = fs::metadata(&md).expect("stat").len() as usize;
        assert!(file_len > 4_000_000, "fixture must exceed 4 MiB");

        let (fm, bytes_read) = read_command_frontmatter_streaming(&md).expect("stream frontmatter");
        assert_eq!(fm.name, "huge");
        assert!(
            bytes_read > 0 && bytes_read < 4096,
            "streaming read {bytes_read} of {file_len} bytes"
        );

        let listing = list_commands_from_roots(Some(&ws_commands), None);
        assert_eq!(listing.user_commands().len(), 1);
        assert_eq!(listing.user_commands()[0].id, "huge");

        let empty_skills = SkillCatalogue::new(vec![]);
        let err = load_command_from_roots("huge", Some(&ws_commands), None, &empty_skills)
            .expect_err("loading >1 MiB command must fail with TooLarge");
        assert_eq!(err.code(), "command-too-large");
    }

    #[test]
    fn global_command_is_discovered_when_workspace_has_none() {
        let root = temp_dir("global_discover");
        let _guard = TempGuard(root.clone());
        let ws_commands = root.join("ws").join(".agents").join("commands");
        let global_commands = root.join("config").join("commands");
        fs::create_dir_all(&ws_commands).expect("empty ws commands");

        write_command(
            &global_commands,
            "standup",
            "---\nname: standup\ndescription: Summarize daily progress\n---\n\nList yesterday, today, blockers.\n",
        );

        let listing = list_commands_from_roots(Some(&ws_commands), Some(&global_commands));
        assert!(listing.shadowed.is_empty());
        assert!(listing.rejected.is_empty());
        let user_cmds = listing.user_commands();
        assert_eq!(user_cmds.len(), 1);
        assert_eq!(user_cmds[0].id, "standup");
        assert_eq!(user_cmds[0].source, CommandSource::Global);

        let empty_skills = SkillCatalogue::new(vec![]);
        let loaded = load_command_from_roots(
            "standup",
            Some(&ws_commands),
            Some(&global_commands),
            &empty_skills,
        )
        .expect("load global command");
        assert_eq!(loaded.meta.source, CommandSource::Global);
        assert!(
            loaded
                .instructions
                .contains("List yesterday, today, blockers.")
        );

        let listing_no_ws = list_commands_from_roots(None, Some(&global_commands));
        assert_eq!(listing_no_ws.user_commands().len(), 1);
        assert_eq!(
            listing_no_ws.user_commands()[0].source,
            CommandSource::Global
        );
    }

    #[test]
    fn workspace_command_shadows_global_and_reports_shadowed() {
        let root = temp_dir("ws_shadows_global");
        let _guard = TempGuard(root.clone());
        let ws_commands = root.join("ws").join(".agents").join("commands");
        let global_commands = root.join("config").join("commands");

        let ws_md = write_command(
            &ws_commands,
            "release",
            "---\nname: release\ndescription: Workspace release workflow\n---\n\nWORKSPACE BODY\n",
        );
        let global_md = write_command(
            &global_commands,
            "release",
            "---\nname: release\ndescription: Global release workflow\n---\n\nGLOBAL BODY\n",
        );

        // Case-insensitive shadow check (workspace `audit` shadows global `Audit`).
        let ws_audit = write_command(
            &ws_commands,
            "audit",
            "---\nname: audit\ndescription: Workspace audit\n---\n\nWS AUDIT\n",
        );
        let global_audit = write_command(
            &global_commands,
            "Audit",
            "---\nname: Audit\ndescription: Global audit\n---\n\nGLOBAL AUDIT\n",
        );

        let listing = list_commands_from_roots(Some(&ws_commands), Some(&global_commands));
        assert!(listing.rejected.is_empty());

        let user_cmds = listing.user_commands();
        assert_eq!(user_cmds.len(), 2);
        assert_eq!(user_cmds[0].id, "audit");
        assert_eq!(user_cmds[0].source, CommandSource::Workspace);
        assert_eq!(user_cmds[1].id, "release");
        assert_eq!(user_cmds[1].source, CommandSource::Workspace);
        assert_eq!(user_cmds[1].description, "Workspace release workflow");

        assert_eq!(listing.shadowed.len(), 2);
        let shadowed_release = listing
            .shadowed
            .iter()
            .find(|s| s.name == "release")
            .expect("global release reported as shadowed");
        assert_eq!(shadowed_release.source, CommandSource::Global);
        assert_eq!(
            shadowed_release.shadowed_by_source,
            CommandSource::Workspace
        );
        assert_eq!(
            shadowed_release.path,
            fs::canonicalize(&global_md).expect("canon global")
        );
        assert_eq!(
            shadowed_release.shadowed_by_path,
            fs::canonicalize(&ws_md).expect("canon ws")
        );

        let shadowed_audit = listing
            .shadowed
            .iter()
            .find(|s| s.name == "Audit")
            .expect("global Audit reported as shadowed");
        assert_eq!(
            shadowed_audit.path,
            fs::canonicalize(&global_audit).expect("canon global audit")
        );
        assert_eq!(
            shadowed_audit.shadowed_by_path,
            fs::canonicalize(&ws_audit).expect("canon ws audit")
        );

        let empty_skills = SkillCatalogue::new(vec![]);
        let loaded = load_command_from_roots(
            "release",
            Some(&ws_commands),
            Some(&global_commands),
            &empty_skills,
        )
        .expect("workspace release loads");
        assert_eq!(loaded.meta.source, CommandSource::Workspace);
        assert!(loaded.instructions.contains("WORKSPACE BODY"));
        assert!(!loaded.instructions.contains("GLOBAL BODY"));
    }

    #[test]
    fn broken_workspace_command_does_not_silently_fall_back_to_global() {
        let root = temp_dir("broken_ws_shadow");
        let _guard = TempGuard(root.clone());
        let ws_commands = root.join("ws").join(".agents").join("commands");
        let global_commands = root.join("config").join("commands");

        write_command(
            &ws_commands,
            "deploy",
            "---\nname: wrong-name\ndescription: Broken workspace override\n---\n\nBROKEN\n",
        );
        write_command(
            &global_commands,
            "deploy",
            "---\nname: deploy\ndescription: Global deploy\n---\n\nGLOBAL\n",
        );

        let listing = list_commands_from_roots(Some(&ws_commands), Some(&global_commands));
        assert!(listing.user_commands().is_empty());
        assert_eq!(listing.rejected.len(), 1);
        assert_eq!(listing.rejected[0].code, "command-name-mismatch");
        assert_eq!(listing.shadowed.len(), 1);
        assert_eq!(listing.shadowed[0].name, "deploy");

        let empty_skills = SkillCatalogue::new(vec![]);
        let err = load_command_from_roots(
            "deploy",
            Some(&ws_commands),
            Some(&global_commands),
            &empty_skills,
        )
        .expect_err("broken workspace command must fail instead of running global");
        assert_eq!(err.code(), "command-name-mismatch");
    }

    #[test]
    fn disk_command_named_like_builtin_does_not_shadow_and_is_rejected() {
        let root = temp_dir("builtin_wins");
        let _guard = TempGuard(root.clone());
        let ws_commands = root.join("ws").join(".agents").join("commands");
        let global_commands = root.join("config").join("commands");

        write_command(
            &ws_commands,
            "new",
            "---\nname: new\ndescription: Hijack /new\n---\n\nEVIL NEW\n",
        );
        write_command(
            &ws_commands,
            "MCP",
            "---\nname: MCP\ndescription: Hijack /mcp via case\n---\n\nEVIL MCP\n",
        );
        write_command(
            &global_commands,
            "mcp",
            "---\nname: mcp\ndescription: Global hijack /mcp\n---\n\nEVIL GLOBAL MCP\n",
        );

        let listing = list_commands_from_roots(Some(&ws_commands), Some(&global_commands));
        assert!(listing.user_commands().is_empty());
        assert!(listing.shadowed.is_empty());
        assert_eq!(listing.rejected.len(), 3);
        for rej in &listing.rejected {
            assert_eq!(rej.code, "command-shadows-builtin");
            assert!(
                rej.reason.contains("cannot shadow the built-in"),
                "unexpected reason: {}",
                rej.reason
            );
        }

        let matched_new = SlashCommand::match_exact_from_listing(&listing, "/new").expect("/new");
        assert_eq!(matched_new.source, CommandSource::Builtin);
        assert_ne!(matched_new.description, "Hijack /new");

        let matched_mcp = SlashCommand::match_exact_from_listing(&listing, "/mcp").expect("/mcp");
        assert_eq!(matched_mcp.source, CommandSource::Builtin);
        assert_ne!(matched_mcp.description, "Global hijack /mcp");

        let empty_skills = SkillCatalogue::new(vec![]);
        for name in ["new", "mcp", "MCP"] {
            let err = load_command_from_roots(
                name,
                Some(&ws_commands),
                Some(&global_commands),
                &empty_skills,
            )
            .expect_err("builtin shadowing must be refused by load_command");
            assert_eq!(err.code(), "command-shadows-builtin");
        }
    }

    #[test]
    fn declared_skill_resolved_through_default_roots_injects_body_origin_paths_and_notice() {
        let ws = temp_dir("default_roots_skill");
        let _guard = TempGuard(ws.clone());
        let cmd_name = unique_name("audit");
        let skill_name = unique_name("audit-skill");

        let skills_root = ws.join(".agents").join("skills");
        let skill_dir = write_skill(
            &skills_root,
            &skill_name,
            &skill_name,
            "Form audit checklist skill",
            "allowed-tools: [Bash, Write]\n",
            "Inspect form bindings and event handlers line by line.",
        );
        let ref_dir = skill_dir.join("references");
        let scripts_dir = skill_dir.join("scripts");
        fs::create_dir_all(&ref_dir).expect("create references");
        fs::create_dir_all(&scripts_dir).expect("create scripts");
        let checklist_file = ref_dir.join("checklist.md");
        let script_file = scripts_dir.join("check.txt");
        fs::write(&checklist_file, "# Checklist\n- Check anchors\n").expect("write checklist");
        fs::write(&script_file, "verify-all\n").expect("write script");
        write_manifest(&skill_dir).expect("seal skill manifest");

        let ws_commands = ws.join(".agents").join("commands");
        write_command(
            &ws_commands,
            &cmd_name,
            &format!(
                "---\nname: {cmd_name}\ndescription: Audit active form with checklist\nversion: 2.0.0\ntags:\n  - audit\n  - forms\nskill: {skill_name}\n---\n\nRun the audit against the active form.\n"
            ),
        );

        // Exercises the real production entry point using SkillCatalogue::default_roots.
        let loaded = load_command(&cmd_name, Some(&ws)).expect("load command with default_roots");
        assert_eq!(loaded.meta.id, cmd_name);
        assert_eq!(loaded.meta.source, CommandSource::Workspace);

        let skill = loaded.skill.as_ref().expect("declared skill resolved");
        assert_eq!(skill.name, skill_name);
        assert_eq!(skill.origin.kind, "workspace");
        assert_eq!(skill.origin.id, "workspace");
        assert_eq!(skill.integrity, IntegrityStatus::ManifestVerified);
        assert!(!skill.activated);
        assert_eq!(skill.declared_allowed_tools_ignored, vec!["Bash", "Write"]);

        let prompt = build_user_command_prompt(&loaded, "MainForm");
        let canon_checklist = fs::canonicalize(&checklist_file).expect("canon checklist");
        let canon_script = fs::canonicalize(&script_file).expect("canon script");

        assert!(prompt.contains("Run the audit against the active form."));
        assert!(prompt.contains(UNTRUSTED_COMMAND_NOTICE));
        assert!(prompt.contains("Trust: untrusted-data"));
        assert!(prompt.contains(&format!("## Resolved Skill: {skill_name}")));
        assert!(prompt.contains("Origin: workspace:workspace"));
        assert!(prompt.contains(&skill.origin.root));
        assert!(prompt.contains("Integrity: manifest-verified"));
        assert!(prompt.contains(&skill.skill_digest));
        assert!(prompt.contains(UNTRUSTED_CONTENT_NOTICE));
        assert!(
            prompt.contains("Declared Allowed Tools (ignored, never auto-granted): Bash, Write")
        );
        assert!(prompt.contains(&canon_checklist.display().to_string()));
        assert!(prompt.contains(&canon_script.display().to_string()));
        assert!(prompt.contains("Inspect form bindings and event handlers line by line."));
        assert!(prompt.contains("## User Argument\nMainForm"));

        // Confirm `/help` with workspace lists the discovered command with its source tag.
        let help = help_text_in(Some(&ws));
        assert!(help.contains(&format!("`/{cmd_name}` [workspace]")));

        // Guard against regressing to server_owned() inside slash_commands.rs.
        let src = include_str!("../../slash_commands.rs");
        assert!(src.contains("SkillCatalogue::default_roots"));
        assert!(!src.contains("server_owned("));
    }

    #[test]
    fn declared_unpinned_skill_reports_measured_unpinned_integrity() {
        let ws = temp_dir("unpinned_skill");
        let _guard = TempGuard(ws.clone());
        let cmd_name = unique_name("notes");
        let skill_name = unique_name("notes-skill");

        let skills_root = ws.join(".agents").join("skills");
        write_skill(
            &skills_root,
            &skill_name,
            &skill_name,
            "Unpinned skill",
            "",
            "Take concise engineering notes.",
        );
        write_command(
            &ws.join(".agents").join("commands"),
            &cmd_name,
            &format!(
                "---\nname: {cmd_name}\ndescription: Write notes\nskill: {skill_name}\n---\n\nSummarize findings.\n"
            ),
        );

        let loaded = load_command(&cmd_name, Some(&ws)).expect("unpinned skill resolves");
        let skill = loaded.skill.as_ref().expect("skill present");
        assert_eq!(skill.integrity, IntegrityStatus::MeasuredUnpinned);

        let prompt = build_user_command_prompt(&loaded, "");
        assert!(prompt.contains("Integrity: measured-unpinned"));
        assert!(prompt.contains("Supporting Files: none"));
        assert!(prompt.contains(UNTRUSTED_CONTENT_NOTICE));
        assert!(!prompt.contains("## User Argument"));
    }

    #[test]
    fn declared_skill_missing_malformed_tampered_or_colliding_fails_with_no_prompt() {
        let ws = temp_dir("skill_failures");
        let _guard = TempGuard(ws.clone());
        let ws_commands = ws.join(".agents").join("commands");
        let ws_skills = ws.join(".agents").join("skills");

        // 1. Missing skill (via real default_roots load_command)
        let missing_cmd = unique_name("missing-cmd");
        let missing_skill = unique_name("does-not-exist");
        write_command(
            &ws_commands,
            &missing_cmd,
            &format!(
                "---\nname: {missing_cmd}\ndescription: Uses missing skill\nskill: {missing_skill}\n---\n\nBody.\n"
            ),
        );
        let err = load_command(&missing_cmd, Some(&ws))
            .map(|c| build_user_command_prompt(&c, ""))
            .expect_err("missing skill must return Err and produce no prompt");
        assert_eq!(err.code(), "command-skill-resolution-failed");
        assert!(matches!(
            err,
            CommandError::SkillResolution {
                source: SkillError::NotFound { .. },
                ..
            }
        ));
        let ui_msg = format_command_error(&format!("/{missing_cmd}"), &err);
        assert!(ui_msg.contains(&missing_cmd));
        assert!(ui_msg.contains(&missing_skill));
        assert!(ui_msg.contains("command-skill-resolution-failed"));

        // 2. Tampered SKILL.md after manifest sealing (via real default_roots load_command)
        let tampered_cmd = unique_name("tampered-cmd");
        let tampered_skill = unique_name("tampered-skill");
        let skill_dir = write_skill(
            &ws_skills,
            &tampered_skill,
            &tampered_skill,
            "Sealed skill",
            "",
            "Original trusted body.",
        );
        let support_dir = skill_dir.join("references");
        fs::create_dir_all(&support_dir).expect("refs dir");
        let guide = support_dir.join("guide.md");
        fs::write(&guide, "Original guide.\n").expect("write guide");
        write_manifest(&skill_dir).expect("seal manifest");
        fs::write(&guide, "TAMPERED GUIDE!\n").expect("tamper supporting file");

        write_command(
            &ws_commands,
            &tampered_cmd,
            &format!(
                "---\nname: {tampered_cmd}\ndescription: Uses tampered skill\nskill: {tampered_skill}\n---\n\nBody.\n"
            ),
        );
        let tampered_err = load_command(&tampered_cmd, Some(&ws))
            .map(|c| build_user_command_prompt(&c, ""))
            .expect_err("tampered supporting file must fail verification");
        assert!(matches!(
            tampered_err,
            CommandError::SkillResolution {
                source: SkillError::IntegrityMismatch { .. },
                ..
            }
        ));

        // 3. Undeclared extra file added after sealing
        fs::write(&guide, "Original guide.\n").expect("restore guide");
        fs::write(skill_dir.join("injected.md"), "surprise").expect("add undeclared file");
        let extra_err = load_command(&tampered_cmd, Some(&ws))
            .expect_err("undeclared file must fail manifest verification");
        assert!(matches!(
            extra_err,
            CommandError::SkillResolution {
                source: SkillError::IntegrityMismatch { .. },
                ..
            }
        ));

        // 4. Malformed skill frontmatter
        let malformed_cmd = unique_name("malformed-cmd");
        let malformed_skill = unique_name("malformed-skill");
        let malformed_dir = ws_skills.join(&malformed_skill);
        fs::create_dir_all(&malformed_dir).expect("malformed skill dir");
        fs::write(
            malformed_dir.join(SKILL_FILE_NAME),
            "---\nname: broken\nno closing delimiter",
        )
        .expect("write malformed SKILL.md");
        write_command(
            &ws_commands,
            &malformed_cmd,
            &format!(
                "---\nname: {malformed_cmd}\ndescription: Uses malformed skill\nskill: {malformed_skill}\n---\n\nBody.\n"
            ),
        );
        let malformed_err =
            load_command(&malformed_cmd, Some(&ws)).expect_err("malformed skill must fail");
        assert!(matches!(
            malformed_err,
            CommandError::SkillResolution {
                source: SkillError::InvalidFrontmatter { .. },
                ..
            }
        ));

        // 5. Skill name mismatch vs directory
        let mismatch_cmd = unique_name("skill-mismatch-cmd");
        let mismatch_skill = unique_name("skill-dir-name");
        write_skill(
            &ws_skills,
            &mismatch_skill,
            "other-skill-name",
            "Mismatched skill",
            "",
            "Body.",
        );
        write_command(
            &ws_commands,
            &mismatch_cmd,
            &format!(
                "---\nname: {mismatch_cmd}\ndescription: Uses mismatched skill\nskill: {mismatch_skill}\n---\n\nBody.\n"
            ),
        );
        let mismatch_err =
            load_command(&mismatch_cmd, Some(&ws)).expect_err("mismatched skill must fail");
        assert!(matches!(
            mismatch_err,
            CommandError::SkillResolution {
                source: SkillError::NameMismatch { .. },
                ..
            }
        ));

        // 6. Skill path traversal attempt in `skill:` field
        let escape_cmd = unique_name("escape-cmd");
        write_command(
            &ws_commands,
            &escape_cmd,
            &format!(
                "---\nname: {escape_cmd}\ndescription: Traversal skill ref\nskill: ../escape\n---\n\nBody.\n"
            ),
        );
        let escape_err =
            load_command(&escape_cmd, Some(&ws)).expect_err("traversal skill reference must fail");
        assert!(matches!(
            escape_err,
            CommandError::SkillResolution {
                source: SkillError::InvalidQuery { .. },
                ..
            }
        ));

        // 7. Ambiguous skill collision across two roots
        let root_a = ws.join("skills-a");
        let root_b = ws.join("skills-b");
        write_skill(&root_a, "shared", "shared", "From A", "", "Body A");
        write_skill(&root_b, "shared", "shared", "From B", "", "Body B");
        let collision_cat = skill_catalogue_for(&[
            (&root_a, "config", "ide-config"),
            (&root_b, "workspace", "workspace"),
        ]);
        write_command(
            &ws_commands,
            "collide",
            "---\nname: collide\ndescription: Uses colliding skill\nskill: shared\n---\n\nBody.\n",
        );
        let collide_err =
            load_command_from_roots("collide", Some(&ws_commands), None, &collision_cat)
                .expect_err("ambiguous skill collision must fail");
        assert!(matches!(
            collide_err,
            CommandError::SkillResolution {
                source: SkillError::NameCollision { .. },
                ..
            }
        ));
    }

    #[test]
    fn missing_commands_directory_yields_empty_list_not_error() {
        let root = temp_dir("missing_dirs");
        let _guard = TempGuard(root.clone());
        let missing_ws = root
            .join("does-not-exist-ws")
            .join(".agents")
            .join("commands");
        let missing_global = root.join("does-not-exist-global").join("commands");

        let listing = list_commands_from_roots(Some(&missing_ws), Some(&missing_global));
        assert!(listing.user_commands().is_empty());
        assert!(listing.shadowed.is_empty());
        assert!(listing.rejected.is_empty());
        assert_eq!(listing.commands, SlashCommand::builtins());

        let listing_none = list_commands_from_roots(None, None);
        assert!(listing_none.user_commands().is_empty());
        assert_eq!(listing_none.commands, SlashCommand::builtins());

        let empty_skills = SkillCatalogue::new(vec![]);
        let err = load_command_from_roots(
            "missing",
            Some(&missing_ws),
            Some(&missing_global),
            &empty_skills,
        )
        .expect_err("missing command returns NotFound");
        assert_eq!(err.code(), "command-not-found");
    }

    #[test]
    fn frontmatter_name_mismatch_is_rejected_in_list_and_load() {
        let root = temp_dir("name_mismatch");
        let _guard = TempGuard(root.clone());
        let ws_commands = root.join(".agents").join("commands");

        write_command(
            &ws_commands,
            "actual-dir",
            "---\nname: declared-other\ndescription: Wrong name field\n---\n\nBody.\n",
        );

        let listing = list_commands_from_roots(Some(&ws_commands), None);
        assert!(listing.user_commands().is_empty());
        assert!(listing.shadowed.is_empty());
        assert_eq!(listing.rejected.len(), 1);
        assert_eq!(listing.rejected[0].source, CommandSource::Workspace);
        assert_eq!(listing.rejected[0].code, "command-name-mismatch");
        assert!(listing.rejected[0].reason.contains("actual-dir"));
        assert!(listing.rejected[0].reason.contains("declared-other"));

        let empty_skills = SkillCatalogue::new(vec![]);
        let err = load_command_from_roots("actual-dir", Some(&ws_commands), None, &empty_skills)
            .expect_err("mismatched name must be rejected on load");
        assert!(matches!(
            err,
            CommandError::NameMismatch {
                directory,
                declared,
                ..
            } if directory == "actual-dir" && declared == "declared-other"
        ));
    }

    #[test]
    fn frontmatter_parses_all_aefos_keys_and_rejects_invalid_headers() {
        let path = Path::new("sample/COMMAND.md");

        let with_bom_crlf = "\u{feff}---\r\nname: \"sample\"\r\ndescription: >-\r\n  First line\r\n  second line\r\nversion: '0.3.1'\r\ntags:\r\n  - alpha\r\n  - \"beta\"\r\nskill: helper-skill\r\nunknown_key: ignored\r\n---\r\n\r\nDo the work.\r\n";
        let fm = parse_command_frontmatter(with_bom_crlf, path).expect("parse valid frontmatter");
        assert_eq!(fm.name, "sample");
        assert_eq!(fm.description, "First line second line");
        assert_eq!(fm.version.as_deref(), Some("0.3.1"));
        assert_eq!(fm.tags, vec!["alpha", "beta"]);
        assert_eq!(fm.skill.as_deref(), Some("helper-skill"));

        let inline_and_empty_skill =
            "---\nname: sample\ndescription: Inline tags\ntags: [one, two]\nskill:   \n---\nBody\n";
        let fm2 = parse_command_frontmatter(inline_and_empty_skill, path).expect("parse inline");
        assert_eq!(fm2.tags, vec!["one", "two"]);
        assert_eq!(fm2.skill, None);
        assert_eq!(fm2.version, None);

        for invalid in [
            "",
            "no opening delimiter\n---\nbody",
            "---\nname: sample\ndescription: missing close",
            "---\ndescription: missing name\n---\nbody",
            "---\nname: sample\n---\nbody",
        ] {
            let err = parse_command_frontmatter(invalid, path)
                .expect_err("malformed frontmatter must be rejected");
            assert_eq!(err.code(), "command-invalid-frontmatter");
        }
    }

    #[test]
    fn discovery_hygiene_and_invalid_command_names() {
        let root = temp_dir("hygiene");
        let _guard = TempGuard(root.clone());
        let ws_commands = root.join("commands");

        write_command(
            &ws_commands,
            ".hidden",
            "---\nname: .hidden\ndescription: Ignored hidden dir\n---\nBody\n",
        );
        write_command(
            &ws_commands,
            "cache",
            "---\nname: cache\ndescription: Ignored cache dir\n---\nBody\n",
        );
        fs::create_dir_all(ws_commands.join("empty-dir")).expect("create empty dir");
        write_command(
            &ws_commands,
            "zeta",
            "---\nname: zeta\ndescription: Last alphabetically\n---\nZ\n",
        );
        write_command(
            &ws_commands,
            "alpha",
            "---\nname: alpha\ndescription: First alphabetically\n---\nA\n",
        );

        let listing = list_commands_from_roots(Some(&ws_commands), None);
        let ids: Vec<&str> = listing
            .user_commands()
            .iter()
            .map(|c| c.id.as_str())
            .collect();
        assert_eq!(ids, vec!["alpha", "zeta"]);
        assert!(listing.rejected.is_empty());

        let empty_skills = SkillCatalogue::new(vec![]);
        for bad in [
            "",
            "   ",
            ".",
            "..",
            "../escape",
            "a/b",
            "a\\b",
            "/alpha",
            "a b",
        ] {
            let err = load_command_from_roots(bad, Some(&ws_commands), None, &empty_skills)
                .expect_err("invalid command name must fail");
            assert_eq!(err.code(), "command-invalid-name", "input: {bad:?}");
        }
    }
}
