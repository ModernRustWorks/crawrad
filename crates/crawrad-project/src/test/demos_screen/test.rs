use super::*;
use std::time::{Duration, Instant};

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const NOWHERE: &str = "file:///no/such/crawrad-demos";

fn entry(id: &str, name: &str, group: &str, shows: &str) -> String {
    format!(
        "[[demo]]\nid = \"{id}\"\nname = \"{name}\"\ngroup = \"{group}\"\nsummary = \"One line\"\n\
         about = \"What it is.\"\nshows = [\"{shows}\"]\nruns_on = [\"Windows\", \"Linux\"]\n\
         folder = \"all/{id}\"\npicture = \"all/{id}/{id}.jpg\"\n"
    )
}

/// Four demos on the disk, each a small project.
fn write_demos(root: &Path) {
    let demos = [
        entry("budget", "Home budget", "Desktop", "SQLite"),
        entry("sheet", "Time sheet", "Desktop", "Timer"),
        entry("sizes", "Folder sizes", "Console", "Threads"),
        entry("pong", "Pong", "Games", "Scenes"),
    ];
    for id in ["budget", "sheet", "sizes", "pong"] {
        let project = root.join("all").join(id);
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(project.join("Cargo.toml"), "[workspace]\n").unwrap();
    }
    let text = format!("version = 1\n{}", demos.join(""));
    std::fs::write(root.join("demos.toml"), text).unwrap();
}

/// Makes `folder` a repository with one commit, and gives its address.
fn publish(folder: &Path) -> String {
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    for args in [
        &["init", "-q"][..],
        &["add", "."],
        &["commit", "-qm", "all"],
    ] {
        let mut git = std::process::Command::new("git");
        let done = git.args(who).args(args).current_dir(folder).output();
        assert!(done.expect("git").status.success(), "{args:?}");
    }
    let shown = folder.to_string_lossy().replace('\\', "/");
    format!("file:///{}", shown.trim_start_matches('/'))
}

/// The screen over a cache with the four demos and no network.
fn offline(name: &str) -> (Folder, DemosScreen) {
    let root = Folder(crate::fixture::folder(name));
    let cache = root.0.join("cache/v1.0");
    write_demos(&cache);
    let screen = DemosScreen::open_from(cache, NOWHERE, "v1.0", &root.0.join("projects"));
    (root, screen)
}

/// Follows the background until it is done; what came last.
fn settle(screen: &mut DemosScreen) -> Step {
    let until = Instant::now() + Duration::from_secs(60);
    let mut last = Step::Idle;
    while screen.is_busy() && Instant::now() < until {
        match screen.poll() {
            Step::Idle => std::thread::sleep(Duration::from_millis(10)),
            step => last = step,
        }
    }
    assert!(!screen.is_busy(), "the background never answered");
    last
}

fn cards(screen: &DemosScreen) -> Vec<String> {
    let cards = screen.parts().1.into_iter();
    cards.map(|(name, ..)| name).collect()
}

fn groups(screen: &DemosScreen) -> Vec<(String, usize, bool)> {
    screen.parts().0
}

fn row(name: &str, count: usize, shown: bool) -> GroupRow {
    (name.to_string(), count, shown)
}

#[test]
fn what_was_brought_last_time_shows_before_the_network_answers() {
    let (_root, screen) = offline("demos-screen-saved");
    assert_eq!(
        cards(&screen),
        ["Home budget", "Time sheet", "Folder sizes", "Pong"]
    );
    let groups = groups(&screen);
    assert_eq!(groups[0], row("All", 4, true));
    let names: Vec<_> = groups.iter().map(|(name, ..)| name.as_str()).collect();
    assert_eq!(names, ["All", "Games", "Desktop", "Console"]);
    let (.., detail, nothing, line, refused, button) = screen.parts();
    let (name, about, shows, runs_on, picture) = detail.expect("the first one is picked");
    assert_eq!((&*name, &*about), ("Home budget", "What it is."));
    assert_eq!(
        (shows, &*runs_on),
        (vec!["SQLite".into()], "Windows, Linux")
    );
    assert!(picture.ends_with("all/budget/budget.jpg"));
    assert_eq!((nothing, refused, button), (None, false, "Open demo"));
    assert!(line.starts_with("Demos of CrawRAD 1.0, from "), "{line}");
}

#[test]
fn with_no_network_the_saved_list_stays_and_the_screen_says_so() {
    let (_root, mut screen) = offline("demos-screen-offline");
    assert_eq!(settle(&mut screen), Step::Changed);
    assert_eq!(cards(&screen).len(), 4);
    let (.., line, refused, _) = screen.parts();
    assert!(line.contains("the ones of last time"), "{line}");
    assert!(!refused, "it is a note: every demo there still opens");
}

#[test]
fn with_no_network_and_nothing_saved_it_says_why_and_asks_again() {
    let root = Folder(crate::fixture::folder("demos-screen-empty"));
    let cache = root.0.join("cache/v1.0");
    let mut screen = DemosScreen::open_from(cache.clone(), NOWHERE, "v1.0", &root.0);
    assert_eq!(screen.parts().3.as_deref(), Some("Bringing the demos…"));
    assert!(!screen.can_retry(), "it is still being asked");
    settle(&mut screen);
    let (.., nothing, line, refused, _) = screen.parts();
    assert_eq!(nothing.as_deref(), Some("There is no demo to show."));
    assert!(refused && line.starts_with("The demos could not be brought: "));
    assert!(!line.contains('\n') && !line.contains("Cloning"), "{line}");
    assert_eq!(screen.edition(), 0, "no file changed");
    assert!(screen.can_retry());
    assert_eq!(screen.copy(), Step::Idle, "nothing is picked");
    assert_eq!(screen.source(), None);

    // The network is back.
    let public = root.0.join("public");
    write_demos(&public);
    screen.url = publish(&public);
    assert_eq!(screen.bring(), Step::Changed);
    assert_eq!(screen.bring(), Step::Idle, "one question at a time");
    settle(&mut screen);
    assert_eq!(cards(&screen).len(), 4);
    let (.., line, refused, _) = screen.parts();
    assert!(!refused && line.contains("has no demos of its own yet"));
}

#[test]
fn a_broken_list_is_named_and_the_screen_stays() {
    let root = Folder(crate::fixture::folder("demos-screen-broken"));
    let public = root.0.join("public");
    std::fs::create_dir_all(&public).unwrap();
    std::fs::write(public.join("demos.toml"), "version = 2\n").unwrap();
    let cache = root.0.join("cache/v1.0");
    let url = publish(&public);
    let mut screen = DemosScreen::open_from(cache, &url, "v1.0", &root.0);
    settle(&mut screen);
    let (.., line, refused, _) = screen.parts();
    assert!(refused && line.contains("needs a newer CrawRAD"), "{line}");
    assert!(screen.can_retry());
}

#[test]
fn a_group_and_a_search_choose_what_shows() {
    let (_root, mut screen) = offline("demos-screen-search");
    settle(&mut screen);
    assert_eq!(screen.show_group(2), Step::Changed);
    assert_eq!(cards(&screen), ["Home budget", "Time sheet"]);
    assert_eq!(groups(&screen)[2], row("Desktop", 2, true));
    assert_eq!(screen.show_group(9), Step::Idle, "there is no such row");

    // The words are looked for in all that is said of a demo.
    screen.set_search("TIMER time".into());
    assert_eq!(cards(&screen), ["Time sheet"]);
    assert_eq!(screen.parts().2.unwrap().0, "Time sheet", "it is picked");

    // The group shown stays, empty, and All brings the rest back.
    screen.set_search("pong".into());
    assert_eq!(cards(&screen), Vec::<String>::new());
    assert_eq!(
        screen.parts().3.as_deref(),
        Some("No demo matches this search.")
    );
    assert_eq!(screen.parts().2, None);
    assert!(groups(&screen).contains(&row("Desktop", 0, true)));
    assert!(!screen.can_retry(), "asking the network would not help");
    screen.show_group(0);
    assert_eq!(cards(&screen), ["Pong"]);
}

#[test]
fn the_folder_follows_the_demo_and_is_never_one_that_is_taken() {
    let (root, mut screen) = offline("demos-screen-folder");
    let projects = root.0.join("projects");
    assert_eq!(Path::new(&screen.folder), projects.join("budget"));
    std::fs::create_dir_all(projects.join("pong")).unwrap();
    assert_eq!(screen.pick(3), Step::Changed);
    assert_eq!(Path::new(&screen.folder), projects.join("pong_2"));
    assert_eq!(screen.pick(9), Step::Idle);
    let other = root.0.join("other");
    screen.put_in(other.clone());
    assert_eq!(Path::new(&screen.folder), other.join("pong"));
    assert!(screen.source().unwrap().ends_with("/tree/main/all/pong"));
}

#[test]
fn a_demo_opens_as_a_project_of_the_person() {
    let (root, mut screen) = offline("demos-screen-copy");
    // Pressed while the list is on its way: it waits, and a second press is not a second copy.
    assert_eq!(screen.copy(), Step::Changed);
    assert_eq!(screen.parts().6, "Opening…");
    assert_eq!(screen.copy(), Step::Idle);
    let at = root.0.join("projects/budget");
    assert_eq!(settle(&mut screen), Step::Copied(at.clone()));
    assert!(at.join("Cargo.toml").is_file());
}

#[test]
fn a_folder_that_cannot_be_used_is_said_and_another_works() {
    let (root, mut screen) = offline("demos-screen-refused");
    settle(&mut screen);
    screen.set_folder("budget".into());
    assert_eq!(screen.copy(), Step::Changed);
    let said = |screen: &DemosScreen| (screen.parts().4, screen.parts().5);
    assert_eq!(
        said(&screen),
        ("Choose the folder the demo goes into.".into(), true)
    );

    let taken = root.0.join("taken");
    std::fs::create_dir_all(&taken).unwrap();
    std::fs::write(taken.join("mine.txt"), "mine").unwrap();
    screen.set_folder(taken.display().to_string());
    assert!(!said(&screen).1, "typing clears the refusal");
    screen.copy();
    assert_eq!(settle(&mut screen), Step::Changed);
    let (line, refused) = said(&screen);
    assert!(refused && line.contains("already has something"), "{line}");
    let mine = std::fs::read_to_string(taken.join("mine.txt"));
    assert_eq!(mine.unwrap(), "mine");
    assert_eq!(screen.parts().6, "Open demo");

    let free = root.0.join("free");
    screen.set_folder(free.display().to_string());
    screen.copy();
    assert_eq!(settle(&mut screen), Step::Copied(free));
}

#[test]
fn a_cancelled_copy_is_not_kept() {
    let (root, mut screen) = offline("demos-screen-cancel");
    settle(&mut screen);
    screen.copy();
    assert_eq!(screen.cancel(), Step::Closed);
    // Either the copy had already ended, and it is told, or nothing of it stays.
    let at = root.0.join("projects/budget");
    match settle(&mut screen) {
        Step::Copied(_) => assert!(at.exists()),
        _ => assert!(!at.exists()),
    }
}
