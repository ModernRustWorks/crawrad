//! The Source Control tools an agent calls (#153), against real repositories:
//! the shapes of git's output are proved in `crawrad-vcs`, and what these
//! prove is that an agent reaches git through the panel's own rules.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::json;

use super::*;

fn git(root: &Path, args: &[&str]) -> String {
    let done = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .expect("git runs");
    assert!(done.status.success(), "git {args:?}: {done:?}");
    String::from_utf8_lossy(&done.stdout).trim().to_string()
}

struct Repo(PathBuf);

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A repository with one commit holding `a.rs`.
fn repo(name: &str) -> Repo {
    let root = std::env::temp_dir().join(format!("crawrad-scm-tool-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("folder");
    git(&root, &["init", "--initial-branch", "main"]);
    git(&root, &["config", "user.email", "test@example.invalid"]);
    git(&root, &["config", "user.name", "Test"]);
    git(&root, &["config", "commit.gpgsign", "false"]);
    std::fs::write(root.join("a.rs"), "one\ntwo\n").expect("write");
    git(&root, &["add", "."]);
    git(&root, &["commit", "-m", "first"]);
    Repo(root)
}

fn opened(repo: &Repo) -> SourceControl {
    let mut sc = SourceControl::default();
    sc.open(&repo.0).expect("the repository is read");
    sc
}

fn call(sc: &mut SourceControl, name: &str, args: serde_json::Value) -> Result<Value, String> {
    run(sc, name, &args).expect("a Source Control tool")
}

#[test]
fn every_listed_tool_is_answered_and_nothing_else_is() {
    let mut sc = SourceControl::default();
    for name in TOOLS {
        assert!(
            run(&mut sc, name, &json!({})).is_some(),
            "{name} unanswered"
        );
    }
    assert!(run(&mut sc, "view.get_source_control", &json!({})).is_none());
}

#[test]
fn stage_then_commit_makes_the_commit() {
    let r = repo("commit");
    std::fs::write(r.0.join("a.rs"), "one\ntwo\nthree\n").expect("edit");
    let mut sc = opened(&r);

    let staged = call(&mut sc, "scm.stage", json!({ "paths": ["a.rs"] })).expect("staged");
    assert_eq!(staged["staged"], 1, "{staged}");

    let done = call(&mut sc, "scm.commit", json!({ "message": "three" })).expect("committed");
    assert_eq!(done["changes"], 0, "{done}");
    assert_eq!(git(&r.0, &["log", "-1", "--format=%s"]), "three");
}

#[test]
fn the_panel_s_refusals_reach_the_agent_in_the_panel_s_words() {
    let r = repo("refuse");
    let mut sc = opened(&r);

    // Nothing staged: the same sentence the Commit button's tooltip says.
    let why = call(&mut sc, "scm.commit", json!({ "message": "x" })).expect_err("refused");
    let blocked = sc.blocked().map(|b| b.say()).unwrap_or_default();
    assert!(!blocked.is_empty() && why == blocked, "{why} vs {blocked}");

    let why = call(&mut sc, "scm.commit", json!({})).expect_err("no message");
    assert!(why.contains("`message`"), "{why}");

    let why =
        call(&mut sc, "scm.stage", json!({ "paths": ["nope.rs"] })).expect_err("not a change");
    assert!(
        why.contains("view.get_source_control"),
        "the fix is named: {why}"
    );

    // A branch the remote never saw has no upstream to pull from.
    let why = call(&mut sc, "scm.share", json!({ "way": "pull" })).expect_err("no upstream");
    assert!(why.contains("Publish"), "{why}");
}

#[test]
fn discard_needs_confirm_and_then_restores_the_file() {
    let r = repo("discard");
    std::fs::write(r.0.join("a.rs"), "changed\n").expect("edit");
    let mut sc = opened(&r);

    let why = call(&mut sc, "scm.discard", json!({ "paths": ["a.rs"] })).expect_err("asks");
    assert!(why.contains("confirm: true"), "{why}");
    assert_eq!(
        std::fs::read_to_string(r.0.join("a.rs")).expect("read"),
        "changed\n"
    );

    call(
        &mut sc,
        "scm.discard",
        json!({ "paths": ["a.rs"], "confirm": true }),
    )
    .expect("done");
    let back = std::fs::read_to_string(r.0.join("a.rs")).expect("read");
    assert_eq!(back.replace("\r\n", "\n"), "one\ntwo\n");
}

#[test]
fn switch_starts_a_branch_and_moves_between_existing_ones() {
    let r = repo("switch");
    let mut sc = opened(&r);

    let why = call(&mut sc, "scm.switch", json!({ "branch": "feature" })).expect_err("absent");
    assert!(why.contains("create: true"), "{why}");

    call(
        &mut sc,
        "scm.switch",
        json!({ "branch": "feature", "create": true }),
    )
    .expect("made");
    assert_eq!(git(&r.0, &["branch", "--show-current"]), "feature");

    call(&mut sc, "scm.switch", json!({ "branch": "main" })).expect("back");
    assert_eq!(git(&r.0, &["branch", "--show-current"]), "main");
}

#[test]
fn blame_answers_runs_of_lines_and_the_uncommitted_ones() {
    let r = repo("blame");
    std::fs::write(r.0.join("a.rs"), "one\ntwo\nthree\nfour\n").expect("edit");
    git(&r.0, &["commit", "-am", "second"]);
    std::fs::write(r.0.join("a.rs"), "one\ntwo\nthree\nfour\nfive\n").expect("edit");
    let mut sc = opened(&r);

    let b = call(&mut sc, "scm.blame", json!({ "path": "a.rs" })).expect("blamed");
    let runs = b["runs"].as_array().expect("runs");
    assert_eq!(b["lines"], 5, "{b}");
    assert_eq!(
        runs.len(),
        3,
        "first (1-2), second (3-4), uncommitted (5): {b}"
    );
    assert_eq!(
        (runs[0]["from"].clone(), runs[0]["to"].clone()),
        (json!(1), json!(2))
    );
    assert_eq!(runs[0]["subject"], "first");
    assert_eq!(runs[1]["subject"], "second");
    assert_eq!(runs[2]["uncommitted"], true);

    let why = call(&mut sc, "scm.blame", json!({ "path": "../x.rs" })).expect_err("outside");
    assert!(why.contains("inside"), "{why}");

    // What the MCP guardrails hand over: the same file, made absolute.
    let whole = r.0.join("a.rs").display().to_string();
    let again = call(&mut sc, "scm.blame", json!({ "path": whole })).expect("absolute inside");
    assert_eq!(again["path"], "a.rs");
    let elsewhere = std::env::temp_dir()
        .join("not-in-the-repo.rs")
        .display()
        .to_string();
    let why = call(&mut sc, "scm.blame", json!({ "path": elsewhere })).expect_err("outside");
    assert!(why.contains("inside"), "{why}");
}

#[test]
fn a_real_merge_conflict_is_read_and_resolved_but_not_staged() {
    let r = repo("conflict");
    git(&r.0, &["switch", "-c", "other"]);
    std::fs::write(r.0.join("a.rs"), "one\ntheirs\n").expect("edit");
    git(&r.0, &["commit", "-am", "theirs"]);
    git(&r.0, &["switch", "main"]);
    std::fs::write(r.0.join("a.rs"), "one\nours\n").expect("edit");
    git(&r.0, &["commit", "-am", "ours"]);
    // The merge stops on the conflict, and git says so with exit 1.
    let merge = Command::new("git")
        .args(["merge", "other"])
        .current_dir(&r.0)
        .output()
        .expect("git runs");
    assert!(!merge.status.success(), "the merge has to conflict");
    let mut sc = opened(&r);
    assert_eq!(sc.status().conflicted().len(), 1);

    let found = call(&mut sc, "scm.conflicts", json!({ "path": "a.rs" })).expect("read");
    let clash = &found["clashes"][0];
    assert_eq!(
        clash["ours"].as_str().map(|s| s.trim()),
        Some("ours"),
        "{found}"
    );
    assert_eq!(clash["theirs"].as_str().map(|s| s.trim()), Some("theirs"));

    let why = call(
        &mut sc,
        "scm.resolve",
        json!({ "path": "a.rs", "take": "both", "clash": 3 }),
    )
    .expect_err("no clash 3");
    assert!(why.contains("scm.conflicts"), "{why}");

    let done = call(
        &mut sc,
        "scm.resolve",
        json!({ "path": "a.rs", "take": "both" }),
    )
    .expect("ok");
    assert_eq!(done["left"], 0);
    assert!(
        done["said"].as_str().unwrap_or("").contains("scm.stage"),
        "{done}"
    );
    let text = std::fs::read_to_string(r.0.join("a.rs"))
        .expect("read")
        .replace("\r\n", "\n");
    assert_eq!(text, "one\nours\ntheirs\n");
    // Resolved on disk, still unmerged for git until it is staged.
    assert_eq!(sc.status().conflicted().len(), 1);

    call(&mut sc, "scm.stage", json!({ "paths": ["a.rs"] })).expect("staged");
    assert_eq!(sc.status().conflicted().len(), 0);
}

#[test]
fn run_in_refreshes_git_after_disk_changes() {
    let r = repo("refresh-disk");
    let mut sc = opened(&r);
    assert_eq!(sc.status().changes.len(), 0);

    // Modify a file on disk AFTER the initial open.
    std::fs::write(r.0.join("a.rs"), "one\ntwo\nchanged\n").expect("edit");
    let (res, wrote) = run_in(&mut sc, &r.0, "scm.stage", &json!({ "paths": ["a.rs"] }))
        .expect("a Source Control tool");
    let staged = res.expect("run_in refreshes before staging");
    assert!(wrote);
    assert_eq!(staged["staged"], 1, "{staged}");
}

#[test]
fn stage_accepts_a_file_inside_an_untracked_folder() {
    let r = repo("untracked-folder");
    let nested_dir = r.0.join("avs-capture/src/test/pacing");
    std::fs::create_dir_all(&nested_dir).expect("mkdir");
    std::fs::write(nested_dir.join("test.rs"), "fn ok() {}\n").expect("write");

    let mut sc = opened(&r);
    assert!(
        sc.status()
            .changes
            .iter()
            .any(|c| c.path == "avs-capture/src/test/pacing/")
            || sc.status().changes.iter().any(|c| c.path == "avs-capture/")
    );

    let (res, _) = run_in(
        &mut sc,
        &r.0,
        "scm.stage",
        &json!({ "paths": ["avs-capture/src/test/pacing/test.rs"] }),
    )
    .expect("a Source Control tool");
    let staged = res.expect("file inside untracked folder is accepted");
    assert_eq!(staged["staged"], 1, "{staged}");
}

#[test]
fn view_json_reads_rows_from_model_even_without_drawn_rects() {
    let r = repo("view-json");
    std::fs::write(r.0.join("a.rs"), "one\ntwo\nthree\n").expect("edit");
    let mut sc = SourceControl::default();
    ready(&mut sc, &r.0).expect("ready");

    let json = view_json(&sc, &[]);
    assert_eq!(json["branch"], json!("main"));
    let rows = json["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 2, "heading + a.rs: {json}");
    assert_eq!(rows[0]["head"], json!(true));
    assert_eq!(rows[1]["head"], json!(false));
    assert_eq!(rows[1]["text"], json!("a.rs"));
    assert!(rows[1]["rect"].is_null());
}
