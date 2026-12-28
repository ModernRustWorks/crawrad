//! Clone Repository, against real repositories on this disk: no network.

use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crawrad-clone-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A repository with one commit.
fn origin(dir: &Path) -> PathBuf {
    let repo = dir.join("origin").join("my-app");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("Cargo.toml"), "[package]\n").unwrap();
    for args in [
        &["init", "-q"][..],
        &["add", "."],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "one",
        ],
    ] {
        let mut git = crawrad_os::process::no_console("git");
        assert!(
            git.current_dir(&repo)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
    repo
}

/// Polls until the clone answers.
fn finish(c: &mut CloneRepo) -> Step {
    for _ in 0..1200 {
        match c.poll() {
            Step::Idle | Step::Changed if c.is_cloning() => {
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            step => return step,
        }
    }
    panic!("the clone never answered");
}

#[test]
fn the_folder_takes_the_repositorys_name() {
    for url in [
        "https://github.com/someone/my-app",
        "https://github.com/someone/my-app.git",
        "https://github.com/someone/my-app/",
        "  git@github.com:someone/my-app.git ",
        "git@host:my-app.git",
        "C:\\repos\\my-app",
    ] {
        assert_eq!(folder_name(url).as_deref(), Ok("my-app"), "{url}");
    }
}

#[test]
fn an_address_that_names_nothing_is_refused_before_git_runs() {
    for url in [
        "",
        "  ",
        "--upload-pack=calc",
        "https://",
        "a/..",
        "x/?q=1",
        ".git",
    ] {
        assert!(folder_name(url).is_err(), "{url}");
    }
    assert!(destination("a/b", "relative").is_err());
    let dir = scratch("taken");
    std::fs::create_dir_all(dir.join("b")).unwrap();
    let why = destination("a/b", &dir.display().to_string()).unwrap_err();
    let typed = dir.display().to_string().replace('\\', "/");
    let free = destination("a/free", &typed).unwrap();
    assert_eq!(free.as_os_str(), dir.join("free").as_os_str());
    assert!(why.contains("already exists"), "{why}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_dialog_clones_and_says_where_the_project_is() {
    let dir = scratch("whole");
    let from = origin(&dir);
    let mut c = CloneRepo::new(&dir.join("new folder"));
    assert_eq!(c.typed(None, None), Step::Idle);
    c.typed(Some(from.display().to_string()), None);
    assert!(c.says().starts_with("Clones into"), "{}", c.says());
    assert_eq!(c.start(), Step::Changed);
    assert!(c.is_cloning());
    let made = dir.join("new folder").join("my-app");
    assert_eq!(finish(&mut c), Step::Cloned(made.clone()));
    assert!(made.join("Cargo.toml").is_file());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_failure_keeps_the_dialog_with_gits_own_words() {
    let dir = scratch("failure");
    let mut c = CloneRepo::new(&dir);
    // Not beside the clone: git would make the folder, and then find it.
    let missing = dir.join("elsewhere").join("nowhere");
    c.typed(Some(missing.display().to_string()), None);
    c.start();
    assert_eq!(finish(&mut c), Step::Changed);
    assert!(c.refused() && c.says().contains("fatal:"), "{}", c.says());
    // Typing again clears the refusal, and Cancel closes an idle dialog.
    c.typed(Some("a/other".into()), None);
    assert!(!c.refused());
    assert_eq!(c.cancel(), Step::Closed);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_cancelled_clone_leaves_no_folder_behind() {
    let dir = scratch("cancel");
    let from = origin(&dir);
    let dest = dir.join("my-app");
    let why = clone(&from.display().to_string(), &dest, |_| {}, || true).unwrap_err();
    assert!(why.contains("Cancelled"), "{why}");
    assert!(!dest.exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_folder_that_was_there_is_never_touched() {
    let dir = scratch("kept");
    std::fs::write(dir.join("mine.txt"), "x").unwrap();
    assert!(clone("nowhere", &dir, |_| {}, || false).is_err());
    assert!(dir.join("mine.txt").exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn progress_is_not_part_of_the_reason() {
    let said = "Cloning into 'x'...\nReceiving objects:  10% (1/10)\nfatal: unable to access";
    assert_eq!(failure(said), "fatal: unable to access");
    assert!(!failure("").is_empty());
}
