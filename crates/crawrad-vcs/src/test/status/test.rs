use super::{State, parse, read, repo_root};

/// `git status --porcelain=v2 --branch` in a repository built for this, on
/// 08/12/2026: an ordinary change, a deletion, a rename, a staged add and an
/// untracked file. Copied from the terminal, not written from memory.
const MEASURED: &str = "\
# branch.oid fa52b968bf896e4948d969d27457b73a7bc51427
# branch.head master
1 .D N... 100644 100644 000000 2bdf67abb163a4ffb2d7f3f0880c9fe5068ce782 2bdf67abb163a4ffb2d7f3f0880c9fe5068ce782 deleted.txt
1 .M N... 100644 100644 100644 5626abf0f72e58d7a153368ba57db4c673c0e171 5626abf0f72e58d7a153368ba57db4c673c0e171 kept.txt
2 R. N... 100644 100644 100644 f719efd430d52bcfc8566a43b2eb655688d38871 f719efd430d52bcfc8566a43b2eb655688d38871 R100 now.txt\trenamed.txt
1 A. N... 000000 100644 100644 0000000000000000000000000000000000000000 19d9cc8584ac2c7dcf57d2680375e80f099dc481 staged.txt
? untracked.txt
";

/// The same command on this repository's `main`, which has an upstream.
const WITH_UPSTREAM: &str = "\
# branch.oid 89f2f03a6929baebec812ea3d75ac22d5814bed6
# branch.head main
# branch.upstream origin/main
# branch.ab +0 -5
";

/// The conflict left by an add/add merge, measured in the same repository.
const CONFLICTED: &str = "\
# branch.oid cbb1dfcef65060bd66ae21618ad19b5e210c5f10
# branch.head master
u AA N... 000000 100644 100644 100644 0000000000000000000000000000000000000000 d35ec7eec71c50f6bad793b8775d1367141e1e28 cbb1dfcef65060bd66ae21618ad19b5e210c5f10 fight.txt
";

#[test]
fn every_line_git_writes_about_a_file_is_read() {
    let status = parse(MEASURED);
    assert_eq!(status.branch.as_deref(), Some("master"));
    assert_eq!(status.upstream, None);
    assert!(!status.unborn);
    assert!(status.dirty());

    let names: Vec<&str> = status.changes.iter().map(|c| c.path.as_str()).collect();
    assert_eq!(
        names,
        [
            "deleted.txt",
            "kept.txt",
            "now.txt",
            "staged.txt",
            "untracked.txt"
        ]
    );

    // A deletion on disk and nothing staged.
    let deleted = &status.changes[0];
    assert_eq!(
        (deleted.index, deleted.worktree),
        (State::Unchanged, State::Deleted)
    );
    assert!(!deleted.staged());

    // A rename carries where it came from -- the panel cannot say
    // `renamed.txt -> now.txt` without it, and nothing else in the line does.
    let renamed = &status.changes[2];
    assert_eq!(renamed.from.as_deref(), Some("renamed.txt"));
    assert_eq!(renamed.index, State::Renamed);
    assert!(renamed.staged());

    // A staged add is staged; an untracked file is not, however it looks.
    assert!(status.changes[3].staged());
    assert_eq!(status.changes[4].index, State::Untracked);
    assert!(!status.changes[4].staged());
    assert!(status.conflicted().is_empty());
}

#[test]
fn the_upstream_and_the_distance_from_it_are_read() {
    let status = parse(WITH_UPSTREAM);
    assert_eq!(status.branch.as_deref(), Some("main"));
    assert_eq!(status.upstream.as_deref(), Some("origin/main"));
    assert_eq!((status.ahead, status.behind), (0, 5));
    assert!(!status.dirty(), "a clean tree has nothing to show");
}

#[test]
fn a_conflict_is_marked_as_one_and_is_not_staged() {
    let status = parse(CONFLICTED);
    assert_eq!(status.conflicted().len(), 1);
    let fight = status.conflicted()[0];
    assert_eq!(fight.path, "fight.txt");
    // Both sides say `A`, and that is not something to commit: it is
    // something to resolve. A panel that offered to commit it would be
    // offering to commit the conflict markers.
    assert_eq!((fight.index, fight.worktree), (State::Added, State::Added));
    assert!(!fight.staged());
}

#[test]
fn a_detached_head_is_not_a_branch_and_an_unborn_one_says_so() {
    let detached = parse("# branch.oid abc123\n# branch.head (detached)\n");
    assert_eq!(detached.branch, None, "`(detached)` is a word, not a name");
    assert!(!detached.unborn);

    let fresh = parse("# branch.oid (initial)\n# branch.head main\n");
    assert!(fresh.unborn, "a repository before its first commit");
    assert_eq!(fresh.branch.as_deref(), Some("main"));
}

#[test]
fn a_path_with_spaces_survives_both_shapes() {
    // Eight fields then the path, and the path is whatever is left: a form
    // the person named `my form.rs` is the ordinary case in this IDE, not an
    // edge one.
    let text = "1 .M N... 100644 100644 100644 aaa bbb src/my form.rs\n\
         2 R. N... 100644 100644 100644 ccc ddd R100 src/new name.rs\tsrc/old name.rs\n";
    let status = parse(text);
    assert_eq!(status.changes[0].path, "src/my form.rs");
    assert_eq!(status.changes[1].path, "src/new name.rs");
    assert_eq!(status.changes[1].from.as_deref(), Some("src/old name.rs"));
}

#[test]
fn a_line_from_a_future_git_is_skipped_and_not_guessed_at() {
    // The format's own promise is that a reader may skip what it does not
    // know. A letter we cannot name is `Unchanged`, never a wrong change.
    let text = "# branch.head main\n\
         x something entirely new\n\
         1 .Z N... 100644 100644 100644 aaa bbb odd.txt\n";
    let status = parse(text);
    assert_eq!(status.changes.len(), 1, "{:#?}", status.changes);
    assert_eq!(status.changes[0].worktree, State::Unchanged);
    assert_eq!(status.changes[0].path, "odd.txt");
}

/// Builds a real repository in a temp folder and asks git about it.
///
/// The parser above is proved against text; this proves the whole path --
/// that the command is the right command, that it runs where it is told,
/// and that git's answer today still has the shape the fixtures carry.
#[test]
fn a_real_repository_answers_about_itself() {
    let dir = std::env::temp_dir().join(format!("crawrad-vcs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the test folder");

    let git = |args: &[&str]| {
        let mut command = crawrad_os::process::no_console("git");
        command.args(args).current_dir(&dir);
        let out = crawrad_os::process::wait(&mut command).expect("git runs");
        assert!(out.success, "git {args:?}: {}", out.merged());
    };
    git(&["init", "-q", "--initial-branch=main", "."]);
    git(&["config", "user.email", "nobody@example.invalid"]);
    git(&["config", "user.name", "Nobody"]);
    std::fs::write(dir.join("kept.rs"), "fn main() {}\n").expect("a file");
    git(&["add", "-A"]);
    git(&["commit", "-qm", "first"]);

    // Clean: a branch, and nothing to report.
    let clean = read(&dir).expect("git reads the repository");
    assert_eq!(clean.branch.as_deref(), Some("main"));
    assert!(!clean.dirty(), "{:#?}", clean.changes);
    assert!(!clean.unborn);

    // One change on disk, one file staged, one untracked.
    std::fs::write(dir.join("kept.rs"), "fn main() { }\n").expect("the change");
    std::fs::write(dir.join("added.rs"), "pub fn new() {}\n").expect("the new file");
    std::fs::write(dir.join("loose.txt"), "nothing\n").expect("the loose file");
    git(&["add", "added.rs"]);
    let dirty = read(&dir).expect("git reads it again");
    let by_path = |name: &str| {
        dirty
            .changes
            .iter()
            .find(|c| c.path == name)
            .unwrap_or_else(|| panic!("{name} is not in {:#?}", dirty.changes))
    };
    assert_eq!(by_path("kept.rs").worktree, State::Modified);
    assert!(!by_path("kept.rs").staged());
    assert_eq!(by_path("added.rs").index, State::Added);
    assert!(by_path("added.rs").staged());
    assert_eq!(by_path("loose.txt").index, State::Untracked);

    // And the root is the folder itself, asked of git rather than guessed.
    let root = repo_root(&dir).expect("the repository root");
    assert!(
        root.canonicalize().ok() == dir.canonicalize().ok(),
        "{} is not {}",
        root.display(),
        dir.display()
    );
    // A folder that is no repository answers nothing, instead of lying.
    let outside = std::env::temp_dir().join(format!("crawrad-not-a-repo-{}", std::process::id()));
    std::fs::create_dir_all(&outside).expect("the other folder");
    assert!(repo_root(&outside).is_none() || repo_root(&outside) == repo_root(&dir));

    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&outside);
}
