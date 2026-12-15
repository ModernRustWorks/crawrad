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

// ---------------------------------------------------------------------------
// What the view is handed
// ---------------------------------------------------------------------------

#[test]
fn the_head_carries_the_reason_and_the_button_state_together() {
    let mut panel = panel(vec![change("dirty.rs", State::Unchanged, State::Modified)]);
    let (branch, tracking, why, can_commit, empty, question) = panel.view_head();

    assert_eq!(branch, "main");
    assert_eq!(tracking, "");
    assert_eq!(why, Blocked::NothingStaged.say());
    assert!(!can_commit, "nothing is staged");
    assert_eq!(empty, "", "there is a list to draw");
    assert_eq!(question, "", "nothing is waiting to be discarded");

    let mut ready = panel.status().clone();
    ready.changes = vec![change("staged.rs", State::Modified, State::Unchanged)];
    panel.show(PathBuf::from("/repo"), ready);
    panel.message = "a real message".to_string();
    let (_, _, why, can_commit, _, _) = panel.view_head();
    assert_eq!(why, "", "a button that can be pressed needs no excuse");
    assert!(can_commit);
}

#[test]
fn a_staged_row_offers_a_minus_and_no_discard() {
    let panel = panel(vec![change("staged.rs", State::Modified, State::Unchanged)]);
    let rows = panel.view_rows();

    // The heading, then the file.
    assert_eq!(rows.len(), 2);
    let (head, text, note, letter, _, _, staged, discardable) = rows[0].clone();
    assert!(head);
    assert_eq!(text, "STAGED CHANGES");
    assert_eq!(note, "1", "a heading counts its files");
    assert_eq!(letter, "");
    assert!(staged, "the staged heading unstages");
    assert!(!discardable, "nothing staged is thrown away from here");

    let (head, text, _, letter, _, _, staged, discardable) = rows[1].clone();
    assert!(!head);
    assert_eq!(text, "staged.rs");
    assert_eq!(letter, "M");
    assert!(staged);
    assert!(!discardable);
}

#[test]
fn only_an_unstaged_row_offers_a_discard() {
    let mut conflict = change("merged.rs", State::Added, State::Added);
    conflict.conflicted = true;
    let panel = panel(vec![
        conflict,
        change("dirty.rs", State::Unchanged, State::Modified),
    ]);

    let offered: Vec<(String, bool)> = panel
        .view_rows()
        .into_iter()
        .map(|row| (row.1, row.7))
        .collect();
    assert_eq!(
        offered,
        vec![
            ("MERGE CHANGES".to_string(), false),
            ("merged.rs".to_string(), false),
            ("CHANGES".to_string(), true),
            ("dirty.rs".to_string(), true),
        ]
    );
}

#[test]
fn the_selected_line_is_marked_in_the_rows() {
    let mut panel = panel(vec![change("dirty.rs", State::Unchanged, State::Modified)]);
    panel.selected = Some(1);

    let marked: Vec<bool> = panel.view_rows().into_iter().map(|row| row.5).collect();
    assert_eq!(marked, vec![false, true]);
}

#[test]
fn a_click_on_a_heading_folds_and_a_click_on_a_file_does_not() {
    let mut panel = panel(vec![change("dirty.rs", State::Unchanged, State::Modified)]);

    panel.fold_at(0);
    assert!(panel.is_collapsed(Group::Unstaged));

    panel.fold_at(0);
    assert!(!panel.is_collapsed(Group::Unstaged));
    panel.fold_at(1);
    assert!(
        !panel.is_collapsed(Group::Unstaged),
        "a file row is not a fold"
    );
}

#[test]
fn the_main_button_stages_a_change_and_unstages_a_staged_one() {
    let panel = panel(vec![
        change("staged.rs", State::Modified, State::Unchanged),
        change("dirty.rs", State::Unchanged, State::Modified),
    ]);

    assert_eq!(
        panel.primary_at(0),
        Some((Action::Unstage, vec!["staged.rs".to_string()])),
        "the staged heading unstages its whole list"
    );
    assert_eq!(
        panel.primary_at(1),
        Some((Action::Unstage, vec!["staged.rs".to_string()]))
    );
    assert_eq!(
        panel.primary_at(3),
        Some((Action::Stage, vec!["dirty.rs".to_string()]))
    );
    assert_eq!(panel.primary_at(99), None);
}

#[test]
fn the_main_button_of_a_conflict_stages_it_because_that_is_how_git_resolves() {
    let mut conflict = change("merged.rs", State::Added, State::Added);
    conflict.conflicted = true;
    let panel = panel(vec![conflict]);

    assert_eq!(
        panel.primary_at(1),
        Some((Action::Stage, vec!["merged.rs".to_string()]))
    );
}

#[test]
fn opening_a_row_gives_the_full_path_and_refuses_a_heading() {
    let panel = panel(vec![change("src/a.rs", State::Unchanged, State::Modified)]);

    assert_eq!(panel.file_at(0), None, "a heading is not a file");
    assert_eq!(
        panel.file_at(1),
        Some(PathBuf::from("/repo").join("src/a.rs"))
    );
}

#[test]
fn a_deleted_file_has_nothing_to_open() {
    // An editor opening an empty buffer over a deleted path is how a deletion
    // gets undone by accident.
    let panel = panel(vec![change("gone.rs", State::Unchanged, State::Deleted)]);

    assert_eq!(panel.file_at(1), None);
}

// ---------------------------------------------------------------------------
// The question a Discard needs
// ---------------------------------------------------------------------------

#[test]
fn discard_asks_before_it_does_anything() {
    let mut panel = panel(vec![change("dirty.rs", State::Unchanged, State::Modified)]);

    assert_eq!(panel.question(), None);
    assert!(panel.ask_discard(1));
    assert_eq!(
        panel.question().as_deref(),
        Some("Throw away the changes in dirty.rs? Nothing can bring them back.")
    );
    assert_eq!(panel.view_head().5, panel.question().unwrap());
}

#[test]
fn the_question_counts_the_files_when_a_heading_asks_it() {
    let mut panel = panel(vec![
        change("a.rs", State::Unchanged, State::Modified),
        change("b.rs", State::Unchanged, State::Modified),
    ]);

    assert!(panel.ask_discard(0));
    assert_eq!(
        panel.question().as_deref(),
        Some("Throw away the changes in 2 files? Nothing can bring them back.")
    );
}

#[test]
fn nothing_staged_and_no_conflict_can_be_discarded_from_here() {
    let mut conflict = change("merged.rs", State::Added, State::Added);
    conflict.conflicted = true;
    let mut panel = panel(vec![
        conflict,
        change("staged.rs", State::Modified, State::Unchanged),
    ]);

    for at in 0..panel.lines().len() {
        assert!(!panel.ask_discard(at), "line {at} offered a discard");
    }
    assert_eq!(panel.question(), None);
}

#[test]
fn keeping_drops_the_question_and_changes_nothing() {
    let mut panel = panel(vec![change("dirty.rs", State::Unchanged, State::Modified)]);
    assert!(panel.ask_discard(1));

    panel.keep();

    assert_eq!(panel.question(), None);
    assert_eq!(
        panel.rows(Group::Unstaged).len(),
        1,
        "the file is still there"
    );
}

#[test]
fn a_discard_nobody_asked_for_does_nothing() {
    // The second click on a question already answered must not throw away
    // whatever happens to be selected.
    let mut panel = panel(vec![change("dirty.rs", State::Unchanged, State::Modified)]);

    panel
        .discard_now()
        .expect("nothing waiting is not an error");

    assert_eq!(panel.rows(Group::Unstaged).len(), 1);
}

#[test]
fn answering_the_question_throws_the_change_away() {
    let root = a_repository("question");
    std::fs::write(root.join("kept.rs"), "one\n").expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged");
    panel.message = "the first commit".to_string();
    panel.commit().expect("committed");
    std::fs::write(root.join("kept.rs"), "one\ntwo\n").expect("written");
    panel.refresh().expect("read again");

    assert!(panel.ask_discard(1));
    panel.discard_now().expect("discarded");

    let back = std::fs::read_to_string(root.join("kept.rs")).expect("still there");
    assert_eq!(back.replace("\r\n", "\n"), "one\n");
    assert_eq!(panel.question(), None);
    assert!(panel.lines().is_empty());

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_folder_that_fits_is_shown_whole() {
    assert_eq!(short_folder("src", 26), "src");
    assert_eq!(short_folder("", 26), "");
    let exact = "a".repeat(26);
    assert_eq!(
        short_folder(&exact, 26),
        exact,
        "exactly the room is not too much"
    );
}

#[test]
fn a_folder_too_deep_keeps_its_end_and_never_grows() {
    // The end is what tells files apart: a dozen crates all start `crates/`.
    let deep = "crates/crawrad-ide/src/ide_app";
    let short = short_folder(deep, 26);

    assert!(
        short.ends_with("src/ide_app"),
        "it kept the wrong end: {short}"
    );
    assert!(
        short.starts_with('\u{2026}'),
        "it did not say it was cut: {short}"
    );
    assert_eq!(
        short.chars().count(),
        26,
        "a row has room for 26 and not one more: what does not fit WRAPS, \
         and a wrapped folder climbs over the row above it"
    );
}

#[test]
fn the_rows_carry_the_short_folder_and_the_path_stays_whole() {
    let deep = "crates/crawrad-ide/src/ide_app/source_control.rs";
    let panel = panel(vec![change(deep, State::Unchanged, State::Modified)]);

    let (_, name, note, ..) = panel.view_rows()[1].clone();
    assert_eq!(name, "source_control.rs");
    assert_eq!(
        note.chars().count(),
        folder_room(&name),
        "the folder gets what the name leaves"
    );
    assert_eq!(
        panel.rows(Group::Unstaged)[0].path,
        deep,
        "what a command is given is never the shortened one"
    );
}

#[test]
fn shortening_never_panics_on_a_tiny_room() {
    for room in 0..4 {
        let _ = short_folder("crates/crawrad-ide/src", room);
    }
}

#[test]
fn a_very_long_name_is_cut_instead_of_pushing_the_buttons_off() {
    // The old rule here was that the name is never cut. Measured on the
    // running IDE, a 48-character note file ate the row, took the Discard
    // and Stage buttons off the panel and ran under the scroll bar: a name
    // nobody can act on is worse than a name with its head cut off.
    let long = format!("{}-tail.md", "a".repeat(ROW_ROOM));
    let path = format!("crates/crawrad-ide/src/{long}");
    let panel = panel(vec![change(&path, State::Unchanged, State::Modified)]);

    let (_, name, note, ..) = panel.view_rows()[1].clone();
    assert_eq!(name.chars().count(), NAME_ROOM, "it did not fit the row");
    assert!(
        name.ends_with("-tail.md"),
        "it cut the end, which is what tells files apart: {name}"
    );
    assert_eq!(note, "", "and the folder gives way as well");
}

#[test]
fn a_name_that_fits_is_left_whole() {
    let panel = panel(vec![change(
        "crates/crawrad-ide/src/main.rs",
        State::Unchanged,
        State::Modified,
    )]);
    let (_, name, note, ..) = panel.view_rows()[1].clone();
    assert_eq!(name, "main.rs");
    assert!(!note.is_empty(), "a short name leaves the folder its room");
}

#[test]
fn a_name_costs_more_room_than_a_folder_character() {
    // The name is the code font at 9.0 and the folder the plain one at 8.0:
    // counting both as one cut the Stage button in half on the longest row.
    assert!(folder_room("a.rs") > folder_room("a_much_longer_name.rs"));
    assert_eq!(folder_room(&"a".repeat(ROW_ROOM)), 0);
}

// ---------------------------------------------------------------------------
// What the change bars measure against
// ---------------------------------------------------------------------------

#[test]
fn a_path_is_made_relative_the_way_git_writes_it() {
    let panel = panel(vec![]);
    let root = PathBuf::from("/repo");

    assert_eq!(
        panel.relative(&root.join("src").join("a.rs")).as_deref(),
        Some("src/a.rs"),
        "forward slashes, whatever this platform uses"
    );
    assert_eq!(
        panel.relative(&PathBuf::from("/elsewhere/a.rs")),
        None,
        "a file outside the repository has no path git would know"
    );
    assert_eq!(SourceControl::default().relative(&root), None);
}

#[test]
fn the_baseline_is_the_commit_and_not_the_disk_or_the_index() {
    let root = a_repository("baseline");
    std::fs::write(root.join("kept.rs"), "one\n").expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged");
    panel.message = "the first commit".to_string();
    panel.commit().expect("committed");

    std::fs::write(root.join("kept.rs"), "one\ntwo\n").expect("written");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged again");

    let base = panel
        .baseline(&root.join("kept.rs"))
        .expect("the commit has it");
    assert_eq!(base.replace("\r\n", "\n"), "one\n");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_file_with_no_commit_behind_it_has_no_baseline() {
    let root = a_repository("baseline-none");
    std::fs::write(root.join("fresh.rs"), "new\n").expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");

    assert_eq!(panel.baseline(&root.join("fresh.rs")), None);
    assert_eq!(
        SourceControl::default().baseline(&root.join("fresh.rs")),
        None,
        "no repository, no baseline"
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_committed_side_carries_the_text_and_the_date_of_that_commit() {
    let root = a_repository("committed-side");
    std::fs::write(root.join("kept.rs"), "one\n").expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged");
    panel.message = "the first commit".to_string();
    panel.commit().expect("committed");
    std::fs::write(root.join("kept.rs"), "one\ntwo\n").expect("written");

    let (text, at) = panel
        .committed_side(&root.join("kept.rs"))
        .expect("there is a repository");

    assert_eq!(
        text.replace("\r\n", "\n"),
        "one\n",
        "the commit, not the disk"
    );
    let now = crate::history::now();
    let at = at.expect("the commit has a date");
    assert!(at <= now && now - at < 300, "dated {at} against now {now}");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_file_the_commit_does_not_have_opens_as_an_empty_side_not_as_nothing() {
    // The one place this differs from `baseline`, and the reason it exists:
    // every line of a new file is an added line, which IS a diff, while a
    // change bar with no baseline has nothing to draw.
    let root = a_repository("committed-side-new");
    std::fs::write(root.join("fresh.rs"), "new\n").expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");

    assert_eq!(panel.baseline(&root.join("fresh.rs")), None);
    assert_eq!(
        panel.committed_side(&root.join("fresh.rs")),
        Some((String::new(), None)),
        "inside the repository, with nothing on the committed side"
    );
    // No repository at all is the one case with nothing to compare against.
    assert_eq!(
        SourceControl::default().committed_side(&root.join("fresh.rs")),
        None,
    );

    let _ = std::fs::remove_dir_all(&root);
}

// ---------------------------------------------------------------------------
// The ways of committing (the reference the owner gave, 08/12/2026)
// ---------------------------------------------------------------------------

#[test]
fn the_menu_lists_four_ways_in_the_order_of_the_reference() {
    let labels: Vec<&str> = CommitWay::ALL.into_iter().map(CommitWay::label).collect();

    assert_eq!(
        labels,
        vec!["Commit", "Commit (Amend)", "Commit & Push", "Commit & Sync"]
    );
}

#[test]
fn every_way_of_committing_does_something_now() {
    // This test used to prove the opposite: that Push and Sync refused out
    // loud, naming the brick that would wire them. The brick landed, so the
    // test says what is true now.
    for way in CommitWay::ALL {
        assert!(way.is_wired(), "{way:?} went quiet again");
    }
}

#[test]
fn amending_warns_that_it_rewrites_history_and_the_others_do_not() {
    assert!(CommitWay::Amend.warning().is_some());
    for way in [CommitWay::Plain, CommitWay::AndPush, CommitWay::AndSync] {
        assert_eq!(way.warning(), None);
    }
}

#[test]
fn amending_needs_a_message_but_not_something_staged() {
    // Rewording the last commit is a real use of it.
    let mut panel = panel(vec![]);
    panel.message = "a better message".to_string();

    assert_eq!(panel.blocked(), Some(Blocked::NothingStaged));
    assert_eq!(panel.blocked_for(CommitWay::Amend), None);

    panel.message.clear();
    assert_eq!(
        panel.blocked_for(CommitWay::Amend),
        Some(Blocked::NoMessage)
    );
}

#[test]
fn a_conflict_blocks_every_way_of_committing() {
    let mut conflict = change("merged.rs", State::Added, State::Added);
    conflict.conflicted = true;
    let mut panel = panel(vec![conflict]);
    panel.message = "a real message".to_string();

    for way in CommitWay::ALL {
        assert_eq!(
            panel.blocked_for(way),
            Some(Blocked::Conflicts(1)),
            "{way:?} was offered during a merge"
        );
    }
}

#[test]
fn the_menu_rows_carry_their_warning_and_whether_they_can_be_pressed() {
    let mut panel = panel(vec![change("a.rs", State::Modified, State::Unchanged)]);
    panel.message = "a real message".to_string();

    let ways = panel.view_ways();
    assert_eq!(ways.len(), 4);
    assert_eq!(ways[0], ("Commit".to_string(), String::new(), true));
    assert!(ways[1].2, "amend can be pressed");
    assert!(!ways[1].1.is_empty(), "and it warns first");
    assert!(ways[2].2, "push is wired now");
    assert!(ways[3].2, "and so is sync");
    assert!(
        ways[2].1.is_empty() && ways[3].1.is_empty(),
        "only amending rewrites history, so only amending warns"
    );
}

#[test]
fn a_row_past_the_menu_was_not_pressed() {
    let mut panel = panel(vec![]);

    assert_eq!(panel.commit_way_at(99), Ok(String::new()));
}

#[test]
fn amending_through_the_panel_replaces_the_last_commit() {
    let root = a_repository("amend");
    std::fs::write(
        root.join("kept.rs"),
        "one
",
    )
    .expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged");
    panel.message = "the frist commit".to_string();
    panel.commit().expect("committed");

    panel.message = "the first commit".to_string();
    panel
        .commit_by(CommitWay::Amend)
        .expect("the message is replaced");

    let said = crawrad_vcs::commands::last_commit(&root).expect("there is a commit");
    assert_eq!(said, "the first commit");
    let count = std::process::Command::new("git")
        .args(["rev-list", "--count", "HEAD"])
        .current_dir(&root)
        .output()
        .expect("git runs");
    assert_eq!(
        String::from_utf8_lossy(&count.stdout).trim(),
        "1",
        "amending must not add a commit"
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_file_is_found_when_the_folder_has_two_spellings() {
    // git answers one spelling and the editor holds another: on macOS
    // `/var/...` is a symlink to `/private/var/...`, and Windows can hand
    // back an 8.3 short name. A plain prefix comparison then says "outside
    // the repository" about a file that is inside it, and the change bars
    // go quiet with nothing to say why.
    //
    // Both CI runners failed on exactly this before the fix.
    let root = a_repository("two-spellings");
    std::fs::write(root.join("kept.rs"), "one").expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");

    let other = std::fs::canonicalize(root.join("kept.rs")).expect("the file is there");
    assert_eq!(
        panel.relative(&other).as_deref(),
        Some("kept.rs"),
        "the other spelling of the same file was not recognised"
    );

    let _ = std::fs::remove_dir_all(&root);
}

// ---------------------------------------------------------------------------
// Commit & Push, against a REAL remote
// ---------------------------------------------------------------------------

/// A repository whose branch tracks a bare one beside it.
fn with_remote(name: &str) -> (PathBuf, PathBuf) {
    let root = a_repository(name);
    let bare =
        std::env::temp_dir().join(format!("crawrad-panel-{name}-bare-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&bare);
    std::fs::create_dir_all(&bare).expect("the bare folder");
    git(&bare, &["init", "-q", "--bare", "--initial-branch", "main"]);

    std::fs::write(root.join("kept.rs"), "one\n").expect("written");
    git(&root, &["add", "--all", "--"]);
    git(&root, &["commit", "-q", "-m", "the first commit"]);
    git(
        &root,
        &["remote", "add", "origin", &bare.display().to_string()],
    );
    git(&root, &["push", "-q", "-u", "origin", "main"]);
    (root, bare)
}

/// The subject of the bare repository's last commit.
fn their_last(bare: &std::path::Path) -> String {
    let out = std::process::Command::new("git")
        .args(["log", "-1", "--format=%s"])
        .current_dir(bare)
        .output()
        .expect("git runs");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn commit_and_push_moves_the_remote_and_says_both() {
    let (root, bare) = with_remote("push");
    std::fs::write(root.join("kept.rs"), "one\ntwo\n").expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged");
    panel.message = "the second commit".to_string();

    let said = panel
        .commit_by(CommitWay::AndPush)
        .expect("committed and pushed");

    assert!(said.contains("pushed"), "it did not say it pushed: {said}");
    assert_eq!(their_last(&bare), "the second commit");
    assert!(panel.lines().is_empty(), "nothing is left to show");

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&bare);
}

#[test]
fn a_push_that_fails_still_says_the_commit_was_made() {
    // The commit is made before the remote is touched. A bare "failed"
    // would read as "you lost your work".
    let root = a_repository("push-fails");
    std::fs::write(root.join("kept.rs"), "one\n").expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged");
    panel.message = "the first commit".to_string();

    let why = panel
        .commit_by(CommitWay::AndPush)
        .expect_err("there is nowhere to push to");

    assert!(
        why.starts_with("committed, and then"),
        "it did not say the commit was made: {why}"
    );
    assert!(why.contains("push"), "it did not name the step: {why}");
    assert_eq!(
        crawrad_vcs::commands::last_commit(&root).expect("there is a commit"),
        "the first commit",
        "the commit really is there"
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn commit_and_sync_brings_the_other_side_in_before_sending() {
    let (root, bare) = with_remote("sync");

    // Somebody else pushes while we were working.
    let other = std::env::temp_dir().join(format!("crawrad-panel-other-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&other);
    git(
        &std::env::temp_dir(),
        &[
            "clone",
            "-q",
            &bare.display().to_string(),
            &other.display().to_string(),
        ],
    );
    git(&other, &["config", "user.email", "test@example.invalid"]);
    git(&other, &["config", "user.name", "Test"]);
    std::fs::write(other.join("theirs.rs"), "from elsewhere\n").expect("written");
    git(&other, &["add", "--all", "--"]);
    git(&other, &["commit", "-q", "-m", "a commit from elsewhere"]);
    git(&other, &["push", "-q"]);

    std::fs::write(root.join("mine.rs"), "mine\n").expect("written");
    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel
        .act(Action::Stage, &["mine.rs".to_string()])
        .expect("staged");
    panel.message = "mine".to_string();

    let said = panel
        .commit_by(CommitWay::AndSync)
        .expect("pulled and pushed");

    assert!(said.contains("pulled and pushed"), "it said: {said}");
    assert!(
        root.join("theirs.rs").exists(),
        "the other side's file did not arrive"
    );
    assert_eq!(their_last(&bare), "mine", "ours did not go out");

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&bare);
    let _ = std::fs::remove_dir_all(&other);
}

// ---------------------------------------------------------------------------
// The branches
// ---------------------------------------------------------------------------

#[test]
fn the_branch_menu_is_read_from_git_when_it_opens_and_marks_the_one_we_are_on() {
    let root = a_repository("branches");
    std::fs::write(root.join("kept.rs"), "one\n").expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged");
    panel.message = "the first commit".to_string();
    panel.commit().expect("committed");

    // Nothing to show before it is opened: the menu does not hold a list.
    assert!(panel.view_branches().is_empty());

    panel.open_branches().expect("git lists them");
    assert!(panel.branches_open);
    assert_eq!(panel.view_branches(), vec![("main".to_string(), true)]);

    // A branch made BESIDE the IDE appears, because the list is read on
    // opening rather than kept.
    git(&root, &["branch", "feat/elsewhere"]);
    panel.open_branches().expect("git lists them again");
    assert_eq!(
        panel.view_branches(),
        vec![
            ("feat/elsewhere".to_string(), false),
            ("main".to_string(), true),
        ]
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn starting_a_branch_moves_to_it_and_a_blank_name_is_refused_out_loud() {
    let root = a_repository("branch-start");
    std::fs::write(root.join("kept.rs"), "one\n").expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged");
    panel.message = "the first commit".to_string();
    panel.commit().expect("committed");

    panel.new_branch = "   ".to_string();
    assert_eq!(
        panel.start_branch(),
        Err("a branch needs a name".to_string()),
        "a button that does nothing because a box is empty teaches nothing"
    );

    panel.new_branch = "  feat/the-new-one  ".to_string();
    panel.start_branch().expect("made and moved to");

    assert_eq!(panel.head(), "feat/the-new-one", "the name is trimmed");
    assert!(!panel.branches_open, "the menu closes behind the action");
    assert!(panel.new_branch.is_empty());

    // The same name again is git's refusal, in git's own words.
    panel.new_branch = "feat/the-new-one".to_string();
    let why = panel.start_branch().expect_err("the name is taken");
    assert!(why.to_lowercase().contains("feat/the-new-one"), "{why}");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn switching_moves_the_panel_and_a_row_that_is_not_there_was_not_pressed() {
    let root = a_repository("branch-switch");
    std::fs::write(root.join("kept.rs"), "one\n").expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged");
    panel.message = "the first commit".to_string();
    panel.commit().expect("committed");
    panel.new_branch = "feat/other".to_string();
    panel.start_branch().expect("made and moved to");

    panel.open_branches().expect("git lists them");
    let rows = panel.view_branches();
    assert_eq!(rows[0], ("feat/other".to_string(), true));
    assert_eq!(rows[1], ("main".to_string(), false));

    // The one we are on runs no git and says so plainly.
    assert_eq!(panel.switch_at(0), Ok("already on feat/other".to_string()));

    panel.open_branches().expect("git lists them");
    panel.switch_at(1).expect("moved");
    assert_eq!(panel.head(), "main");
    assert!(!panel.branches_open);

    // Past the menu: nothing pressed, nothing done, nothing said.
    assert_eq!(panel.switch_at(9), Ok(String::new()));
    assert_eq!(panel.head(), "main");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn without_a_repository_the_branch_menu_refuses_and_stays_shut() {
    let mut panel = SourceControl::default();

    assert_eq!(
        panel.open_branches(),
        Err(Blocked::NoRepository.say()),
        "an empty menu says nothing about why"
    );
    assert!(!panel.branches_open);
}

#[test]
fn the_box_filters_the_menu_and_says_how_many_it_could_not_show() {
    let root = a_repository("branches-many");
    std::fs::write(root.join("kept.rs"), "one\n").expect("written");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged");
    panel.message = "the first commit".to_string();
    panel.commit().expect("committed");
    // Fifteen branches for twelve rows, named so a filter can tell them
    // apart: a repository with more branches than the menu draws is the
    // ordinary case, not the exotic one.
    for i in 0..14 {
        git(&root, &["branch", &format!("feat/number-{i:02}")]);
    }
    panel.open_branches().expect("git lists them");

    assert_eq!(panel.view_branches().len(), BRANCH_ROWS);
    assert_eq!(panel.branches_left_over(), "3 more - type to find them");

    // Typing reaches the ones the rows could not show.
    panel.new_branch = "number-13".to_string();
    let shown = panel.view_branches();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].0, "feat/number-13");
    assert_eq!(panel.branches_left_over(), "", "nothing is hidden now");

    // And the row the person pressed is the row they SAW: indexing the
    // whole list instead of the filtered one would move somewhere else.
    panel.switch_at(0).expect("moved");
    assert_eq!(panel.head(), "feat/number-13");

    // A name that matches nothing is a name that is free.
    panel.open_branches().expect("git lists them");
    panel.new_branch = "feat/brand-new".to_string();
    assert!(panel.view_branches().is_empty());
    assert_eq!(panel.branches_left_over(), "");
    panel.start_branch().expect("made and moved to");
    assert_eq!(panel.head(), "feat/brand-new");

    let _ = std::fs::remove_dir_all(&root);
}

// ---------------------------------------------------------------------------
// Pull, Push and Sync on their own
// ---------------------------------------------------------------------------

#[test]
fn the_remote_menu_draws_three_rows_and_every_refusal_has_a_sentence() {
    // A panel pointed at nothing refuses all three, each with words.
    let empty = SourceControl::default();
    let rows = empty.view_shares();
    assert_eq!(rows.len(), 3, "always three rows");
    for (label, why) in &rows {
        assert!(!why.is_empty(), "{label} was offered with no repository");
    }

    // A tracked branch with a commit offers all three, none refused.
    let ready = panel(vec![change("a.rs", State::Added, State::Unchanged)]);
    for (label, why) in ready.view_shares() {
        assert!(why.is_empty(), "{label} was refused: {why}");
    }
    assert_eq!(
        ready
            .view_shares()
            .iter()
            .map(|(label, _)| label.clone())
            .collect::<Vec<_>>(),
        vec!["Pull", "Push", "Sync"]
    );
}

#[test]
fn a_branch_the_remote_has_never_seen_offers_only_publish() {
    let mut fresh = SourceControl::default();
    fresh.show(
        PathBuf::from("/repo"),
        Status {
            branch: Some("feature".to_string()),
            upstream: None,
            ahead: 0,
            behind: 0,
            unborn: false,
            changes: vec![],
        },
    );

    let rows = fresh.view_shares();
    // The word says what pressing it does: it sends the branch AND sets it
    // to follow the copy it creates.
    assert_eq!(rows[1].0, "Publish Branch");
    assert!(rows[1].1.is_empty(), "the way out must stay live");
    // Pull and Sync both start by bringing the upstream in, and there is no
    // upstream to bring anything in from.
    for row in [&rows[0], &rows[2]] {
        assert!(
            row.1.contains("Not on the remote yet"),
            "{} was offered with nothing to pull from: {}",
            row.0,
            row.1
        );
    }
}

#[test]
fn an_unborn_branch_and_a_detached_head_refuse_every_way_with_their_own_words() {
    let mut unborn = SourceControl::default();
    unborn.show(
        PathBuf::from("/repo"),
        Status {
            branch: Some("main".to_string()),
            upstream: None,
            ahead: 0,
            behind: 0,
            unborn: true,
            changes: vec![],
        },
    );
    let why = unborn
        .blocked_share(ShareWay::Push)
        .expect("there is nothing to send");
    assert!(why.contains("Nothing is committed"), "it said: {why}");

    let mut detached = SourceControl::default();
    detached.show(
        PathBuf::from("/repo"),
        Status {
            branch: None,
            upstream: None,
            ahead: 0,
            behind: 0,
            unborn: false,
            changes: vec![],
        },
    );
    let why = detached
        .blocked_share(ShareWay::Push)
        .expect("a detached head is not a branch");
    assert!(why.contains("detached head"), "it said: {why}");
}

#[test]
fn a_row_the_menu_never_drew_is_not_an_error() {
    let mut panel = SourceControl::default();
    assert_eq!(panel.share_at(9), Ok(String::new()));
}

#[test]
fn a_refused_row_runs_nothing_and_gives_back_its_own_sentence() {
    let (root, bare) = with_remote("share-refused");
    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    git(&root, &["switch", "-q", "--create", "feature"]);
    panel.refresh().expect("the repository is read again");

    // Pull on a branch the remote has never seen: the sentence comes from
    // the panel, not from git, and nothing was run.
    let why = panel
        .share_at(0)
        .expect_err("there is nothing to pull from");
    assert!(why.contains("Not on the remote yet"), "it said: {why}");
    assert_eq!(their_last(&bare), "the first commit");

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&bare);
}

#[test]
fn the_menu_publishes_a_branch_the_panel_itself_started() {
    // The defect this closes: the panel could start a branch and then had
    // no way to send it. A repository made by CLONING proves nothing here,
    // because the clone writes the tracking configuration itself.
    let (root, bare) = with_remote("publish");
    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel.new_branch = "feature".to_string();
    panel.open_branches().expect("the menu reads git");
    panel.start_branch().expect("the branch starts");

    std::fs::write(root.join("kept.rs"), "one\ntwo\n").expect("written");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged");
    panel.message = "a commit on the new branch".to_string();
    panel.commit().expect("committed");

    panel.open_shares();
    let said = panel.share_at(1).expect("published");

    assert!(
        said.contains("published") && said.contains("feature"),
        "it did not say what it did: {said}"
    );
    assert!(!panel.shares_open, "the menu stayed open");
    // The branch is on the remote, and it is tracked from now on.
    assert_eq!(
        panel.status().upstream,
        Some("origin/feature".to_string()),
        "the branch was sent but left untracked"
    );
    let theirs = std::process::Command::new("git")
        .args(["log", "-1", "--format=%s", "feature"])
        .current_dir(&bare)
        .output()
        .expect("git runs");
    assert_eq!(
        String::from_utf8_lossy(&theirs.stdout).trim(),
        "a commit on the new branch"
    );

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&bare);
}

#[test]
fn commit_and_push_publishes_a_new_branch_instead_of_failing() {
    // `Commit & Push` on a branch the panel started used to make the commit
    // and then report `the push failed: fatal: The current branch feature
    // has no upstream branch` -- work safe, person stuck.
    let (root, bare) = with_remote("commit-publish");
    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    git(&root, &["switch", "-q", "--create", "feature"]);
    panel.refresh().expect("the repository is read again");

    std::fs::write(root.join("kept.rs"), "one\ntwo\n").expect("written");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged");
    panel.message = "a commit on the new branch".to_string();

    let said = panel
        .commit_by(CommitWay::AndPush)
        .expect("committed and published");
    assert!(said.contains("published"), "it said: {said}");

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&bare);
}

#[test]
fn commit_and_sync_does_not_try_to_pull_a_branch_the_remote_has_never_seen() {
    // Sync is pull then push. The pull cannot work here, and skipping it is
    // what makes Sync usable on a branch that was just started.
    let (root, bare) = with_remote("commit-sync-fresh");
    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    git(&root, &["switch", "-q", "--create", "feature"]);
    panel.refresh().expect("the repository is read again");

    std::fs::write(root.join("kept.rs"), "one\ntwo\n").expect("written");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged");
    panel.message = "a commit on the new branch".to_string();

    let said = panel
        .commit_by(CommitWay::AndSync)
        .expect("committed and published");
    assert!(
        said.contains("published") && !said.contains("pulled"),
        "it claimed to pull from nowhere: {said}"
    );

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&bare);
}

#[test]
fn a_repository_with_no_remote_at_all_says_so_in_our_words() {
    let root = a_repository("no-remote");
    std::fs::write(root.join("kept.rs"), "one\n").expect("written");
    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel
        .act(Action::Stage, &["kept.rs".to_string()])
        .expect("staged");
    panel.message = "the first commit".to_string();
    panel.commit().expect("committed");

    panel.open_shares();
    let why = panel.share_at(1).expect_err("there is nowhere to send it");
    // git's own sentence here is `No configured push destination`, which is
    // true and teaches nothing inside an IDE.
    assert!(why.contains("no remote to publish to"), "it said: {why}");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn two_remotes_are_not_guessed_between() {
    let (root, bare) = with_remote("two-remotes");
    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    git(&root, &["switch", "-q", "--create", "feature"]);
    git(
        &root,
        &["remote", "add", "second", &bare.display().to_string()],
    );
    panel.refresh().expect("the repository is read again");

    let why = panel
        .share_at(1)
        .expect_err("git cannot guess, and nor can we");
    assert!(why.contains("2 remotes"), "it said: {why}");
    assert!(why.contains("cannot guess"), "it said: {why}");

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&bare);
}

#[test]
fn a_whole_untracked_folder_is_a_row_with_the_folder_s_name_on_it() {
    // git reports an untracked FOLDER as one entry with a trailing slash.
    // Splitting that on the last slash used to leave the name empty, and the
    // panel drew a row with nothing on it -- seen on the running IDE.
    let one = panel(vec![change(
        ".crawrad/",
        State::Untracked,
        State::Untracked,
    )]);
    let rows = one.rows(Group::Unstaged);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, ".crawrad/", "the row had no name on it");
    assert_eq!(rows[0].folder, "", "the folder IS the thing being reported");

    // And one deeper down keeps the folders above it apart from its name.
    let deep = panel(vec![change(
        "crates/crawrad-ide/target/",
        State::Untracked,
        State::Untracked,
    )]);
    let rows = deep.rows(Group::Unstaged);
    assert_eq!(rows[0].name, "target/");
    assert_eq!(rows[0].folder, "crates/crawrad-ide");
}

/// Commits with git itself, at a date of our choosing, so the phrase the
/// panel writes about a commit's age can be asserted at all.
fn commit_at(root: &std::path::Path, message: &str, when: u64) {
    let date = format!("@{when} +0000");
    let done = Command::new("git")
        .args(["commit", "-q", "-m", message])
        .env("GIT_AUTHOR_DATE", &date)
        .env("GIT_COMMITTER_DATE", &date)
        .current_dir(root)
        .output()
        .expect("git runs");
    assert!(done.status.success(), "git commit: {done:?}");
}

#[test]
fn the_history_opens_with_the_hash_the_subject_and_who_wrote_it_when() {
    let root = a_repository("history");
    std::fs::write(root.join("a.rs"), "one\n").expect("written");
    git(&root, &["add", "a.rs"]);
    // Two days before the test runs, so the phrase is the same whenever the
    // suite runs -- a fixed timestamp would read as "3 years ago" next year.
    let two_days_ago = crawrad_vcs::log::now() - 2 * 24 * 60 * 60;
    commit_at(&root, "the only commit", two_days_ago);

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    assert!(!panel.history_open, "it starts closed");

    panel.open_history().expect("the history is read");
    assert!(panel.history_open);
    let rows = panel.view_history();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0.len(), 7, "the short hash: {rows:?}");
    assert_eq!(rows[0].1, "the only commit");
    assert_eq!(rows[0].2, "Test - 2 days ago");
    assert!(panel.history_left_over().is_empty());
    assert!(panel.nothing_in_history().is_empty());

    panel.close_history();
    assert!(!panel.history_open, "closing closes it");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_history_draws_twelve_rows_and_says_that_the_older_ones_are_not_shown() {
    // A list that stops at twelve without saying so looks like a repository
    // with twelve commits in it.
    let root = a_repository("history-many");
    let base = crawrad_vcs::log::now() - 60 * 60;
    for i in 0..HISTORY_ROWS + 3 {
        std::fs::write(root.join("a.rs"), format!("{i}\n")).expect("written");
        git(&root, &["add", "a.rs"]);
        commit_at(&root, &format!("commit {i}"), base + i as u64);
    }

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel.open_history().expect("the history is read");

    let rows = panel.view_history();
    assert_eq!(rows.len(), HISTORY_ROWS, "the rows it can draw");
    // Newest first, so the row at the top is the last commit made.
    assert_eq!(rows[0].1, format!("commit {}", HISTORY_ROWS + 2));
    assert_eq!(panel.history_left_over(), "older commits are not shown yet");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn exactly_twelve_commits_leave_nothing_over_to_say() {
    // One more than the list can draw is what is ASKED for, so the sentence
    // has to be decided by the thirteenth and not by the twelfth.
    let root = a_repository("history-twelve");
    let base = crawrad_vcs::log::now() - 60 * 60;
    for i in 0..HISTORY_ROWS {
        std::fs::write(root.join("a.rs"), format!("{i}\n")).expect("written");
        git(&root, &["add", "a.rs"]);
        commit_at(&root, &format!("commit {i}"), base + i as u64);
    }

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel.open_history().expect("the history is read");

    assert_eq!(panel.view_history().len(), HISTORY_ROWS);
    assert!(
        panel.history_left_over().is_empty(),
        "there is nothing past the twelfth: {}",
        panel.history_left_over()
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_repository_before_its_first_commit_opens_an_empty_history_that_says_so() {
    let root = a_repository("history-unborn");

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel
        .open_history()
        .expect("an unborn branch is not an error");

    assert!(panel.history_open, "it opens");
    assert!(panel.view_history().is_empty());
    assert_eq!(panel.nothing_in_history(), "nothing has been committed yet");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_history_of_a_folder_outside_a_repository_refuses_in_our_words() {
    let folder = std::env::temp_dir().join(format!("crawrad-panel-nohist-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the folder is made");

    let mut panel = SourceControl::default();
    panel
        .open(&folder)
        .expect("a folder outside a repository is read");
    let why = panel.open_history().expect_err("there is no repository");
    assert_eq!(why, Blocked::NoRepository.say());
    assert!(!panel.history_open, "a refusal does not open it");

    let _ = std::fs::remove_dir_all(&folder);
}

/// **The history draws the branch and the merge beside the commits** (#153),
/// read from a real merge, and every row's lanes are one width so the hashes
/// stand in one column.
#[test]
fn the_history_draws_a_real_merge_in_its_lanes() {
    let root = a_repository("graph");
    git(&root, &["config", "commit.gpgsign", "false"]);
    std::fs::write(root.join("a.txt"), "a\n").expect("written");
    git(&root, &["add", "."]);
    git(&root, &["commit", "-m", "base"]);
    git(&root, &["switch", "-c", "side"]);
    std::fs::write(root.join("b.txt"), "b\n").expect("written");
    git(&root, &["add", "."]);
    git(&root, &["commit", "-m", "on the side"]);
    git(&root, &["switch", "main"]);
    std::fs::write(root.join("c.txt"), "c\n").expect("written");
    git(&root, &["add", "."]);
    git(&root, &["commit", "-m", "on main"]);
    git(&root, &["merge", "--no-ff", "-m", "merge side", "side"]);

    let mut panel = SourceControl::default();
    panel.open(&root).expect("the repository is read");
    panel.open_history().expect("the history is read");
    let rows = panel.view_history();
    let lanes: Vec<Lanes> = rows.iter().map(|r| r.3.clone()).collect();

    assert_eq!(rows[0].1, "merge side");
    assert_eq!(
        lanes[0],
        (2, 0, vec![], vec![0, 1], vec![1]),
        "the merge opens the side's lane"
    );
    assert_eq!(rows.last().map(|r| r.1.as_str()), Some("base"));
    let last = lanes.last().cloned().unwrap_or_default();
    assert_eq!(
        (last.1, last.3.clone(), last.4.clone()),
        (0, vec![], vec![1]),
        "the side closes where it was cut: {lanes:?}"
    );
    assert!(
        lanes.iter().all(|l| l.0 == 2),
        "one width for every row: {lanes:?}"
    );

    let _ = std::fs::remove_dir_all(&root);
}
