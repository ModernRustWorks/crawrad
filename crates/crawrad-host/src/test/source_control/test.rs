//! The source control panel model (#153).
//!
//! The lists, the headings, the blocked reasons and the selection are proved
//! against a fed `Status`, because the shapes of git's own output are proved
//! in `crawrad-vcs`. What touches a real repository is proved against a real
//! repository.

use std::path::PathBuf;
use std::process::Command;

use crawrad_vcs::status::{Change, State, Status};

use super::*;

fn change(path: &str, index: State, worktree: State) -> Change {
    Change {
        path: path.to_string(),
        from: None,
        index,
        worktree,
        conflicted: false,
    }
}

fn panel(changes: Vec<Change>) -> SourceControl {
    let mut panel = SourceControl::default();
    panel.show(
        PathBuf::from("/repo"),
        Status {
            branch: Some("main".to_string()),
            upstream: Some("origin/main".to_string()),
            ahead: 0,
            behind: 0,
            unborn: false,
            changes,
        },
    );
    panel
}

#[test]
fn a_staged_file_is_in_the_staged_list_only() {
    let panel = panel(vec![change(
        "src/lib.rs",
        State::Modified,
        State::Unchanged,
    )]);

    assert_eq!(panel.rows(Group::Staged).len(), 1);
    assert!(panel.rows(Group::Unstaged).is_empty());
    assert!(panel.rows(Group::Merge).is_empty());
}

#[test]
fn an_unstaged_file_is_in_the_changes_list_only() {
    let panel = panel(vec![change(
        "src/lib.rs",
        State::Unchanged,
        State::Modified,
    )]);

    assert!(panel.rows(Group::Staged).is_empty());
    assert_eq!(panel.rows(Group::Unstaged).len(), 1);
}

#[test]
fn a_file_staged_and_edited_again_is_in_both_lists() {
    // A partial stage is a real state of a repository: the next commit holds
    // one version and the disk holds another. One row would hide half of it.
    let panel = panel(vec![change("src/lib.rs", State::Added, State::Modified)]);

    let staged = panel.rows(Group::Staged);
    let unstaged = panel.rows(Group::Unstaged);
    assert_eq!(staged.len(), 1);
    assert_eq!(unstaged.len(), 1);
    assert_eq!(staged[0].letter, "A");
    assert_eq!(unstaged[0].letter, "M");
    assert_eq!(staged[0].path, unstaged[0].path);
}

#[test]
fn an_untracked_file_is_only_an_unstaged_change() {
    let panel = panel(vec![change("new.rs", State::Untracked, State::Untracked)]);

    assert!(panel.rows(Group::Staged).is_empty());
    assert_eq!(panel.rows(Group::Unstaged)[0].letter, "U");
}

#[test]
fn a_conflicted_file_is_in_the_merge_list_and_nowhere_else() {
    // Its two letters read `AA` or `UU`, which `staged()` would otherwise
    // take for a staged add. Offering to commit it offers the markers.
    let mut both = change("src/lib.rs", State::Added, State::Added);
    both.conflicted = true;
    let panel = panel(vec![both]);

    assert_eq!(panel.rows(Group::Merge).len(), 1);
    assert!(panel.rows(Group::Staged).is_empty());
    assert!(panel.rows(Group::Unstaged).is_empty());
}

#[test]
fn a_row_carries_the_name_and_the_folders_apart() {
    let panel = panel(vec![change(
        "crates/a/src/my form.rs",
        State::Modified,
        State::Unchanged,
    )]);
    let row = &panel.rows(Group::Staged)[0];

    assert_eq!(row.name, "my form.rs");
    assert_eq!(row.folder, "crates/a/src");
    assert_eq!(row.path, "crates/a/src/my form.rs");
}

#[test]
fn a_file_at_the_root_has_no_folder() {
    let panel = panel(vec![change(
        "Cargo.toml",
        State::Modified,
        State::Unchanged,
    )]);
    let row = &panel.rows(Group::Staged)[0];

    assert_eq!(row.name, "Cargo.toml");
    assert_eq!(row.folder, "");
}

#[test]
fn a_rename_keeps_where_it_came_from() {
    let mut renamed = change("src/new.rs", State::Renamed, State::Unchanged);
    renamed.from = Some("src/old.rs".to_string());
    let panel = panel(vec![renamed]);

    assert_eq!(
        panel.rows(Group::Staged)[0].from.as_deref(),
        Some("src/old.rs")
    );
}

#[test]
fn the_lines_are_a_heading_per_group_that_has_files() {
    let mut conflict = change("merged.rs", State::Added, State::Added);
    conflict.conflicted = true;
    let panel = panel(vec![
        conflict,
        change("staged.rs", State::Modified, State::Unchanged),
        change("dirty.rs", State::Unchanged, State::Modified),
    ]);

    let lines = panel.lines();
    let heads: Vec<_> = lines
        .iter()
        .filter_map(|line| match line {
            Line::Head { group, count, .. } => Some((*group, *count)),
            Line::File(_) => None,
        })
        .collect();
    assert_eq!(
        heads,
        vec![(Group::Merge, 1), (Group::Staged, 1), (Group::Unstaged, 1)]
    );
    assert_eq!(lines.len(), 6);
}

#[test]
fn an_empty_group_draws_no_heading() {
    let panel = panel(vec![change("dirty.rs", State::Unchanged, State::Modified)]);

    let lines = panel.lines();
    assert_eq!(lines.len(), 2);
    assert!(matches!(
        lines[0],
        Line::Head {
            group: Group::Unstaged,
            ..
        }
    ));
}

#[test]
fn a_collapsed_group_keeps_its_heading_and_hides_its_files() {
    let mut panel = panel(vec![change("dirty.rs", State::Unchanged, State::Modified)]);

    panel.toggle(Group::Unstaged);
    assert!(panel.is_collapsed(Group::Unstaged));
    let lines = panel.lines();
    assert_eq!(lines.len(), 1);
    assert!(matches!(
        lines[0],
        Line::Head {
            collapsed: true,
            ..
        }
    ));

    panel.toggle(Group::Unstaged);
    assert_eq!(panel.lines().len(), 2);
}

#[test]
fn the_head_is_the_branch_name_and_detached_is_a_word() {
    let mut panel = panel(vec![]);
    assert_eq!(panel.head(), "main");

    let mut detached = panel.status().clone();
    detached.branch = None;
    panel.show(PathBuf::from("/repo"), detached);
    assert_eq!(panel.head(), "(detached)");

    assert_eq!(SourceControl::default().head(), "(no repository)");
}

#[test]
fn the_tracking_line_says_nothing_when_there_is_nothing_to_say() {
    let mut panel = panel(vec![]);
    assert_eq!(panel.tracking(), None);

    let mut ahead = panel.status().clone();
    ahead.ahead = 2;
    panel.show(PathBuf::from("/repo"), ahead);
    assert_eq!(panel.tracking().as_deref(), Some("2 ahead"));

    let mut behind = panel.status().clone();
    behind.ahead = 0;
    behind.behind = 3;
    panel.show(PathBuf::from("/repo"), behind);
    assert_eq!(panel.tracking().as_deref(), Some("3 behind"));

    let mut diverged = panel.status().clone();
    diverged.ahead = 1;
    panel.show(PathBuf::from("/repo"), diverged);
    assert_eq!(panel.tracking().as_deref(), Some("1 ahead, 3 behind"));
}

#[test]
fn a_branch_with_no_upstream_or_no_commit_has_no_tracking_line() {
    let mut panel = panel(vec![]);

    let mut alone = panel.status().clone();
    alone.upstream = None;
    alone.ahead = 4;
    panel.show(PathBuf::from("/repo"), alone);
    assert_eq!(panel.tracking(), None);

    let mut fresh = panel.status().clone();
    fresh.upstream = Some("origin/main".to_string());
    fresh.unborn = true;
    panel.show(PathBuf::from("/repo"), fresh);
    assert_eq!(panel.tracking(), None);
}

#[test]
fn a_clean_repository_has_one_sentence_instead_of_a_list() {
    let panel = panel(vec![]);

    assert!(panel.lines().is_empty());
    assert_eq!(
        panel.nothing_to_show().as_deref(),
        Some("Nothing has changed since the last commit.")
    );
}

#[test]
fn a_repository_before_its_first_commit_says_so() {
    let mut panel = panel(vec![]);
    let mut fresh = panel.status().clone();
    fresh.unborn = true;
    panel.show(PathBuf::from("/repo"), fresh);

    assert_eq!(
        panel.nothing_to_show().as_deref(),
        Some("Nothing is committed yet, and nothing has changed.")
    );
}

#[test]
fn a_folder_outside_a_repository_says_so_instead_of_failing() {
    let panel = SourceControl::default();

    assert_eq!(panel.root(), None);
    assert_eq!(
        panel.nothing_to_show().as_deref(),
        Some("This folder is not in a git repository.")
    );
    assert_eq!(panel.blocked(), Some(Blocked::NoRepository));
}

#[test]
fn a_dirty_repository_has_no_sentence_because_it_has_a_list() {
    let panel = panel(vec![change("dirty.rs", State::Unchanged, State::Modified)]);

    assert_eq!(panel.nothing_to_show(), None);
}

#[test]
fn commit_is_blocked_by_conflicts_before_anything_else() {
    let mut conflict = change("merged.rs", State::Added, State::Added);
    conflict.conflicted = true;
    let mut panel = panel(vec![
        conflict,
        change("staged.rs", State::Modified, State::Unchanged),
    ]);
    panel.message = "a real message".to_string();

    assert_eq!(panel.blocked(), Some(Blocked::Conflicts(1)));
}

#[test]
fn commit_is_blocked_when_nothing_is_staged_and_when_the_message_is_blank() {
    let mut panel = panel(vec![change("dirty.rs", State::Unchanged, State::Modified)]);
    panel.message = "a real message".to_string();
    assert_eq!(panel.blocked(), Some(Blocked::NothingStaged));

    let mut ready = panel.status().clone();
    ready.changes = vec![change("staged.rs", State::Modified, State::Unchanged)];
    panel.show(PathBuf::from("/repo"), ready);
    panel.message = "   \t ".to_string();
    assert_eq!(panel.blocked(), Some(Blocked::NoMessage));

    panel.message = "a real message".to_string();
    assert_eq!(panel.blocked(), None);
}

#[test]
fn every_blocked_reason_has_a_sentence_and_counts_one_file_in_words() {
    assert_eq!(
        Blocked::Conflicts(1).say(),
        "One file still has a conflict. Resolve it, then stage it."
    );
    assert_eq!(
        Blocked::Conflicts(3).say(),
        "3 files still have conflicts. Resolve them, then stage them."
    );
    for why in [
        Blocked::NoRepository,
        Blocked::NothingStaged,
        Blocked::NoMessage,
    ] {
        assert!(why.say().ends_with('.'), "{why:?} has no sentence");
    }
}

#[test]
fn only_discard_asks_before_doing_it() {
    assert!(Action::Discard.asks_first());
    assert!(!Action::Stage.asks_first());
    assert!(!Action::Unstage.asks_first());
}

#[test]
fn the_selection_stops_at_both_ends() {
    let mut panel = panel(vec![
        change("staged.rs", State::Modified, State::Unchanged),
        change("dirty.rs", State::Unchanged, State::Modified),
    ]);
    // Two headings and two files.
    assert_eq!(panel.lines().len(), 4);

    panel.move_selection(-1);
    assert_eq!(panel.selected, Some(0));
    panel.move_selection(10);
    assert_eq!(panel.selected, Some(3));
    panel.move_selection(-1);
    assert_eq!(panel.selected, Some(2));
}

#[test]
fn the_selection_disappears_with_the_list() {
    let mut panel = panel(vec![change("dirty.rs", State::Unchanged, State::Modified)]);
    panel.move_selection(1);
    assert!(panel.selected.is_some());

    let clean = panel.status().clone();
    let mut empty = clean;
    empty.changes.clear();
    panel.show(PathBuf::from("/repo"), empty);
    panel.move_selection(0);
    assert_eq!(panel.selected, None);
}

#[test]
fn the_paths_of_a_group_are_what_its_heading_button_acts_on() {
    let panel = panel(vec![
        change("a.rs", State::Unchanged, State::Modified),
        change("b.rs", State::Unchanged, State::Modified),
        change("c.rs", State::Modified, State::Unchanged),
    ]);

    assert_eq!(panel.paths(Group::Unstaged), vec!["a.rs", "b.rs"]);
    assert_eq!(panel.paths(Group::Staged), vec!["c.rs"]);
}

// ---------------------------------------------------------------------------
// Against a real repository
// ---------------------------------------------------------------------------

fn git(root: &std::path::Path, args: &[&str]) {
    let done = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .expect("git runs");
    assert!(done.status.success(), "git {args:?}: {done:?}");
}

fn a_repository(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("crawrad-panel-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("the folder is made");
    git(&root, &["init", "--initial-branch", "main"]);
    git(&root, &["config", "user.email", "test@example.invalid"]);
    git(&root, &["config", "user.name", "Test"]);
    root
}

#[test]
fn opening_a_folder_outside_a_repository_leaves_the_panel_empty() {
    let folder = std::env::temp_dir().join(format!("crawrad-panel-bare-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the folder is made");

    let mut panel = SourceControl::default();
    panel
        .open(&folder)
        .expect("not a repository is not an error");

    assert_eq!(panel.root(), None);
    assert!(panel.lines().is_empty());

    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn staging_through_the_panel_moves_the_row_between_the_lists() {
    let root = a_repository("stage");
    std::fs::write(root.join("a.rs"), "fn main() {}\n").expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    assert_eq!(panel.rows(Group::Unstaged).len(), 1);
    assert!(panel.rows(Group::Staged).is_empty());

    panel
        .act(Action::Stage, &["a.rs".to_string()])
        .expect("staged");
    assert_eq!(panel.rows(Group::Staged).len(), 1);
    assert!(panel.rows(Group::Unstaged).is_empty());

    panel
        .act(Action::Unstage, &["a.rs".to_string()])
        .expect("unstaged");
    assert_eq!(panel.rows(Group::Unstaged).len(), 1);

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn committing_through_the_panel_clears_the_message_and_the_lists() {
    let root = a_repository("commit");
    std::fs::write(root.join("a.rs"), "fn main() {}\n").expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel
        .act(Action::Stage, &["a.rs".to_string()])
        .expect("staged");
    panel.message = "the first commit".to_string();
    assert_eq!(panel.blocked(), None);

    let said = panel.commit().expect("committed");
    assert!(said.contains("the first commit"), "git said: {said}");
    assert!(panel.message.is_empty());
    assert!(panel.lines().is_empty());
    assert_eq!(panel.blocked(), Some(Blocked::NothingStaged));

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_action_without_a_repository_refuses_with_the_reason() {
    let mut panel = SourceControl::default();

    let why = panel
        .act(Action::Stage, &["a.rs".to_string()])
        .expect_err("there is no repository to stage in");
    assert_eq!(why, Blocked::NoRepository.say());

    let why = panel
        .commit()
        .expect_err("there is no repository to commit in");
    assert_eq!(why, Blocked::NoRepository.say());
}

#[test]
fn the_split_follows_what_git_said_not_the_disk() {
    let mut untracked = change("fresh.rs", State::Untracked, State::Untracked);
    untracked.from = None;
    let panel = panel(vec![
        change("kept.rs", State::Unchanged, State::Modified),
        untracked,
    ]);

    let (tracked, fresh) = panel.split_by_tracking(&[
        "kept.rs".to_string(),
        "fresh.rs".to_string(),
        "never-heard-of.rs".to_string(),
    ]);
    assert_eq!(tracked, vec!["kept.rs", "never-heard-of.rs"]);
    assert_eq!(fresh, vec!["fresh.rs"]);
}

#[test]
fn discarding_a_mixed_selection_discards_both_kinds() {
    // The defect this prevents is measured in `crawrad-vcs`: `git restore`
    // refuses the whole call when an untracked path is in it, so one new
    // file in the selection would leave every other file untouched and the
    // panel showing an error about a pathspec.
    let root = a_repository("discard");
    std::fs::write(root.join("kept.rs"), "one\n").expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged");
    panel.message = "the first commit".to_string();
    panel.commit().expect("committed");

    std::fs::write(root.join("kept.rs"), "one\ntwo\n").expect("written");
    std::fs::write(root.join("fresh.rs"), "new\n").expect("written");
    panel.refresh().expect("read again");
    assert_eq!(panel.rows(Group::Unstaged).len(), 2);

    panel
        .act(
            Action::Discard,
            &["kept.rs".to_string(), "fresh.rs".to_string()],
        )
        .expect("both kinds are discarded");

    // Compared without the line endings: git writes a restored file with the
    // platform's own, so on Windows the content comes back as `one\r\n`.
    let back = std::fs::read_to_string(root.join("kept.rs")).expect("still there");
    assert_eq!(
        back.replace("\r\n", "\n"),
        "one\n",
        "the tracked file went back to the commit"
    );
    assert!(!root.join("fresh.rs").exists(), "the new file is gone");
    assert!(panel.lines().is_empty(), "nothing is left to show");

    let _ = std::fs::remove_dir_all(&root);
}
