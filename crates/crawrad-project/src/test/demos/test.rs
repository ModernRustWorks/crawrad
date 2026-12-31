use super::*;
use std::process::Command;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        Self(crate::fixture::folder(name))
    }

    fn names(&self) -> Vec<String> {
        let inside = std::fs::read_dir(&self.0).unwrap().flatten();
        let mut names: Vec<String> = inside
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn list(folder: &str, picture: &str) -> String {
    format!(
        "version = 1\n\n[[demo]]\nid = \"budget\"\nname = \"Home budget\"\ngroup = \"Desktop\"\n\
         summary = \"Money in and out\"\nabout = \"Month by month.\"\nshows = [\"SQLite\"]\n\
         folder = '{folder}'\npicture = '{picture}'\n"
    )
}

/// The demos as they come: one project, its picture and what a build left in it.
fn demos_in(root: &Path) {
    let project = root.join("desktop/budget");
    std::fs::create_dir_all(project.join("budget/src")).unwrap();
    std::fs::create_dir_all(project.join("target/debug")).unwrap();
    std::fs::write(project.join("Cargo.toml"), "[workspace]\n").unwrap();
    std::fs::write(project.join("budget/src/main.rs"), "fn main() {}\n").unwrap();
    std::fs::write(project.join("target/debug/old.exe"), "x").unwrap();
    std::fs::write(project.join("budget.jpg"), "jpg").unwrap();
    let text = list("desktop/budget", "desktop/budget/budget.jpg");
    std::fs::write(root.join("demos.toml"), text).unwrap();
}

#[test]
fn a_version_uses_the_demos_of_its_first_two_numbers() {
    assert_eq!(tag("1.0.0"), "v1.0");
    assert_eq!(tag("1.12.3"), "v1.12");
    assert_eq!(tag("2.0-beta.1"), "v2.0");
}

#[test]
fn a_list_says_each_demo_and_a_bad_one_says_why() {
    let demos = parse(&list("desktop/budget", "a.jpg")).expect("read");
    assert_eq!(demos.len(), 1);
    assert_eq!((&*demos[0].id, &*demos[0].group), ("budget", "Desktop"));
    assert_eq!(demos[0].shows, ["SQLite"]);
    assert!(demos[0].runs_on.is_empty(), "what is not said is empty");

    let refused = |text: &str, why: &str| {
        let said = parse(text).expect_err(why);
        assert!(said.contains(why), "{said}");
    };
    refused("", "missing field `version`");
    refused("version = 2\n", "needs a newer CrawRAD");
    refused(
        "version = 1\n[[demo]]\nid = \"x\"\n",
        "missing field `name`",
    );
    refused(&list("../../secret", "a.jpg"), "must not contain `..`");
    refused(&list("a", r"C:\pictures\a.jpg"), "drive prefix");
    let one = list("a", "a.jpg");
    let twice = format!("{one}{}", one.trim_start_matches("version = 1"));
    refused(&twice, "has 'budget' twice");
}

#[test]
fn a_demo_becomes_a_project_and_never_goes_over_another() {
    let root = Folder::new("demos-copy");
    let cache = root.0.join("cache");
    demos_in(&cache);
    let demo = saved(&cache).unwrap().remove(0);
    let into = root.0.join("mine/budget");
    assert_eq!(copy(&cache, &demo, &into), Ok(into.clone()));
    assert!(into.join("budget/src/main.rs").is_file());
    assert!(
        !into.join("target").exists(),
        "what a build left stays behind"
    );

    // The person's own work is there now
    std::fs::write(into.join("budget/src/main.rs"), "mine").unwrap();
    let why = copy(&cache, &demo, &into).unwrap_err();
    assert!(why.contains("already has something"), "{why}");
    let kept = std::fs::read_to_string(into.join("budget/src/main.rs")).unwrap();
    assert_eq!(kept, "mine");

    let empty = root.0.join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    assert!(
        copy(&cache, &demo, &empty).is_ok(),
        "an empty folder serves"
    );

    // A file where the folder would go, and a demo that did not come
    let file = root.0.join("file");
    std::fs::write(&file, "x").unwrap();
    assert!(copy(&cache, &demo, &file).is_err());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "x");
    let gone = Demo {
        folder: "games/none".to_string(),
        ..demo
    };
    let why = copy(&cache, &gone, &root.0.join("none")).unwrap_err();
    assert!(why.contains("did not come with the list"), "{why}");
    assert_eq!(
        root.names(),
        ["cache", "empty", "file", "mine"],
        "no leftover"
    );
}

#[test]
fn the_demos_of_the_version_come_and_a_failure_keeps_the_ones_of_before() {
    let root = Folder::new("demos-bring");
    let repo = root.0.join("repo");
    demos_in(&repo);
    let git = |args: &[&str]| {
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        let done = Command::new("git")
            .args(who)
            .args(args)
            .current_dir(&repo)
            .output();
        assert!(done.expect("git").status.success(), "{args:?}");
    };
    git(&["init"]);
    git(&["add", "."]);
    git(&["commit", "-m", "first"]);
    git(&["tag", "v1.0"]);
    let text = std::fs::read_to_string(repo.join("demos.toml")).unwrap();
    std::fs::write(
        repo.join("demos.toml"),
        text.replace("Home budget", "Newer"),
    )
    .unwrap();
    git(&["commit", "-am", "second"]);

    let shown = repo.to_string_lossy().replace('\\', "/");
    let url = format!("file:///{}", shown.trim_start_matches('/'));
    let cache = root.0.join("kept/v1.0");
    let brought = bring(&cache, &url, "v1.0").expect("brought");
    assert_eq!(
        (&*brought.demos[0].name, brought.newest),
        ("Home budget", false)
    );

    // A version with no demos of its own gets the newest, and is told so
    let brought = bring(&root.0.join("kept/v9.9"), &url, "v9.9").expect("brought");
    assert_eq!((&*brought.demos[0].name, brought.newest), ("Newer", true));

    // No network, and a list this version does not know: the one of before stays
    assert!(bring(&cache, &format!("{url}-gone"), "v1.0").is_err());
    std::fs::write(repo.join("demos.toml"), "version = 2\n").unwrap();
    git(&["commit", "-am", "third"]);
    let why = bring(&cache, &url, "v9.9").unwrap_err();
    assert!(why.contains("needs a newer CrawRAD"), "{why}");
    assert_eq!(saved(&cache).unwrap()[0].name, "Home budget");
    let kept = Folder(root.0.join("kept"));
    assert_eq!(kept.names(), ["v1.0", "v9.9"], "no leftover");
}
