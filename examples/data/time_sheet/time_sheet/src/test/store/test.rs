use super::*;

fn fresh(name: &str) -> (std::path::PathBuf, String) {
    let file = std::env::temp_dir().join(format!("time_sheet_{name}_{}.db", std::process::id()));
    let _ = std::fs::remove_file(&file);
    let url = format!("sqlite:{}", file.display());
    prepare(&url).expect("the first time");
    prepare(&url).expect("and again");
    (file, url)
}

/// The clock goes on when the program closes, and is forgotten once stopped.
#[test]
fn the_clock_is_kept() {
    let (file, url) = fresh("clock");
    assert_eq!(running(&url), Ok(None));
    let mut clock = Running {
        since: 1_798_538_400,
        day: "2026-12-29".to_string(),
        started: "09:00".to_string(),
        project: "Study".to_string(),
        note: "A book, chapter 3".to_string(),
    };
    keep_running(&url, Some(&clock)).expect("started");
    assert_eq!(running(&url), Ok(Some(clock.clone())));
    clock.note = "Chapter 4".to_string();
    keep_running(&url, Some(&clock)).expect("changed");
    assert_eq!(running(&url), Ok(Some(clock)));
    keep_running(&url, None).expect("stopped");
    keep_running(&url, None).expect("and nothing to stop");
    assert_eq!(running(&url), Ok(None));
    let _ = std::fs::remove_file(&file);
}

/// A project renamed takes its entries along.
#[test]
fn a_renamed_project_keeps_its_entries() {
    let (file, url) = fresh("rename");
    let entries = PortaDbBridge::open_table(&url, "entries").expect("entries");
    entries.insert().expect("a new one");
    for (field, value) in [("day", "2026-12-29"), ("project", "Client work"), ("minutes", "90")] {
        entries.field_or_create(field).set(value.to_string());
    }
    entries.post().expect("saved");
    let projects = PortaDbBridge::open_table(&url, "projects").expect("projects");
    projects.edit().expect("the first one");
    projects.field_or_create("name").set("Bakery".to_string());
    projects.post().expect("renamed");
    let entries = PortaDbBridge::open_table(&url, "entries").expect("entries");
    assert_eq!(entries.collection().window(0, 10)[0]["project"], "Bakery");
    let _ = std::fs::remove_file(&file);
}
