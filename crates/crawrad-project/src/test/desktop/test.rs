use super::*;

fn sample() -> Desktop {
    Desktop {
        window: Some(WindowPlace {
            x: -8.0,
            y: 10.5,
            width: 1600.0,
            height: 900.0,
            maximized: true,
        }),
        tabs: vec![
            TabPlace {
                file: PathBuf::from("src/main.rs"),
                line: 12,
                byte: 4,
            },
            TabPlace {
                file: PathBuf::from("src/my form.rs"),
                line: 0,
                byte: 0,
            },
        ],
        active: Some(1),
        beside: None,
        dock: "dock v1\nline two".into(),
    }
}

/// The text round-trips whole, a path with a space and the dock's own lines
/// included.
#[test]
fn desktop_round_trips() {
    let d = sample();
    assert_eq!(Desktop::decode(&d.encode()), Some(d));
    assert_eq!(
        Desktop::decode(&Desktop::default().encode()),
        Some(Desktop::default())
    );
}

/// A foreign header throws the file away; an unknown or broken line is only
/// skipped, and an active index past the tabs is no tab.
#[test]
fn desktop_skips_what_it_cannot_read() {
    assert_eq!(Desktop::decode("crawrad-desktop 2\n"), None);
    assert_eq!(Desktop::decode(""), None);
    let d = Desktop::decode(
        "crawrad-desktop 1\nwindow 1 2 0 4 0\nzoom 3\ntab x 1 a.rs\ntab 1 2\ntab 3 4 b.rs\nactive 5\n",
    )
    .unwrap();
    assert_eq!(d.window, None);
    assert_eq!(d.tabs.len(), 1);
    assert_eq!(d.tabs[0].file, PathBuf::from("b.rs"));
    assert_eq!(d.active, None);
}

/// Only the project's files become tabs, relative to it, with their caret,
/// and the front follows its tab.
#[test]
fn desktop_takes_the_tabs_of_the_project() {
    let root = Path::new("/p");
    let files = [
        PathBuf::from("/elsewhere/x.rs"),
        PathBuf::from("/p/src/a.rs"),
        PathBuf::from("/p/src/b.rs"),
    ];
    let caret = |f: &Path| f.ends_with("b.rs").then_some((7, 2));
    let d = Desktop::default().with_tabs(root, &files, Some(2), caret);
    assert_eq!(d.tabs.len(), 2);
    assert_eq!(d.tabs[0].file, PathBuf::from("src/a.rs"));
    assert_eq!((d.tabs[0].line, d.tabs[0].byte), (0, 0));
    assert_eq!((d.tabs[1].line, d.tabs[1].byte), (7, 2));
    assert_eq!(d.active, Some(1));
    let outside = Desktop::default().with_tabs(root, &files, Some(0), caret);
    assert_eq!(outside.active, None);
}

/// A tab whose file is gone is dropped, and the front stays on its own tab.
///
/// The configuration folder is its own: a test that writes a desktop must
/// never leave one in the configuration of whoever is running the tests.
#[test]
fn desktop_read_drops_gone_files() {
    let cfg = config_of("gone-files");
    let root = std::env::temp_dir().join(format!("crawrad-desktop-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src/my form.rs"), "").unwrap();
    sample().write(&root).unwrap();
    let d = Desktop::read(&root).unwrap();
    assert_eq!(d.tabs.len(), 1);
    assert_eq!(d.active, Some(0));
    assert_eq!(d.dock, sample().dock);
    set_config_folder_override(None);
    let _ = std::fs::remove_dir_all(&cfg);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn problems_panel_birth_height_is_200() {
    assert_eq!(
        super::PROBLEMS_HEIGHT,
        200.0,
        "the birth height of the bottom panel must be 200.0"
    );
}

#[test]
fn dock_layout_file_path_respects_thread_override() {
    let custom = std::env::temp_dir().join("crawrad_custom_test_config");
    set_config_folder_override(Some(custom.clone()));
    assert_eq!(dock_layout_file_path(), Some(custom.join(DOCK_LAYOUT_FILE)));

    set_config_folder_override(None);
    assert_eq!(
        dock_layout_file_path(),
        Some(
            crate::workspace::config_folder()
                .unwrap()
                .join(DOCK_LAYOUT_FILE)
        )
    );
}

// ---------------------------------------------------------------------------
// The desktop belongs to the machine, not to the project
// ---------------------------------------------------------------------------

/// A folder of its own for the IDE's configuration, so these tests never
/// reach the real one.
fn config_of(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crawrad-cfg-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    set_config_folder_override(Some(dir.clone()));
    dir
}

fn project_of(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("crawrad-proj-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn a_desktop_is_never_written_inside_the_project() {
    let cfg = config_of("outside");
    let root = project_of("outside");

    sample().write(&root).unwrap();

    // Nothing at all under the project: not the file, not the folder that
    // used to hold it. An untracked change in somebody's repository is what
    // this move exists to stop.
    assert!(
        !root.join(".crawrad").exists(),
        "the IDE wrote into the project"
    );
    let kept = Desktop::file_for(&root).unwrap();
    assert!(kept.starts_with(&cfg), "it went somewhere unexpected");
    assert!(kept.is_file(), "the desktop was not kept anywhere");
    assert_eq!(Desktop::read(&root).unwrap().dock, sample().dock);

    set_config_folder_override(None);
    let _ = std::fs::remove_dir_all(&cfg);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn two_projects_of_the_same_name_keep_two_desktops() {
    let cfg = config_of("samename");
    let one = project_of("samename-a").join("app");
    let two = project_of("samename-b").join("app");
    std::fs::create_dir_all(&one).unwrap();
    std::fs::create_dir_all(&two).unwrap();

    let (a, b) = (
        Desktop::file_for(&one).unwrap(),
        Desktop::file_for(&two).unwrap(),
    );
    assert_ne!(a, b, "two different projects shared one desktop");
    // The project's own name is in there, for a person reading the folder.
    let name = a.file_name().unwrap().to_string_lossy().to_string();
    assert!(
        name.starts_with("app-"),
        "the file does not name it: {name}"
    );

    set_config_folder_override(None);
    let _ = std::fs::remove_dir_all(&cfg);
}

#[test]
fn an_old_desktop_inside_the_project_is_moved_out_and_removed() {
    let cfg = config_of("move");
    let root = project_of("move");
    // How an older IDE left it.
    std::fs::create_dir_all(root.join(".crawrad")).unwrap();
    std::fs::write(Desktop::file_in(&root), sample().encode()).unwrap();

    let read = Desktop::read(&root).expect("the old desktop is not lost");
    assert_eq!(read.dock, sample().dock);
    assert!(
        !Desktop::file_in(&root).exists(),
        "the old file was left in the repository"
    );
    assert!(
        !root.join(".crawrad").exists(),
        "the folder it was in was left behind"
    );
    assert!(Desktop::file_for(&root).unwrap().is_file());

    set_config_folder_override(None);
    let _ = std::fs::remove_dir_all(&cfg);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_sweep_keeps_the_projects_own_notes() {
    let cfg = config_of("notes");
    let root = project_of("notes");
    std::fs::create_dir_all(root.join(".crawrad").join("notes")).unwrap();
    std::fs::write(root.join(".crawrad/notes/a.md"), "a note of the project").unwrap();
    std::fs::write(Desktop::file_in(&root), sample().encode()).unwrap();

    Desktop::leave_project(&root);

    assert!(!Desktop::file_in(&root).exists(), "the desktop stayed");
    assert!(
        root.join(".crawrad/notes/a.md").is_file(),
        "the sweep took the project's own notes with it"
    );

    set_config_folder_override(None);
    let _ = std::fs::remove_dir_all(&cfg);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_desktop_saved_since_the_move_wins_over_the_old_one() {
    let cfg = config_of("newer");
    let root = project_of("newer");
    // What is kept now, and a stale one still sitting in the project.
    let mut newer = sample();
    newer.dock = "dock v1\nthe newer one".into();
    newer.write(&root).unwrap();
    std::fs::create_dir_all(root.join(".crawrad")).unwrap();
    std::fs::write(Desktop::file_in(&root), sample().encode()).unwrap();

    Desktop::leave_project(&root);

    assert_eq!(
        Desktop::read(&root).unwrap().dock,
        "dock v1\nthe newer one",
        "the stale copy overwrote the one in use"
    );
    assert!(!Desktop::file_in(&root).exists(), "the stale copy stayed");

    set_config_folder_override(None);
    let _ = std::fs::remove_dir_all(&cfg);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_second_editor_comes_back() {
    let root = Path::new("/work/app");
    let file = root.join("src/a file.rs");
    let d = Desktop::default().with_beside(root, Some(&file), true, 620);
    let back = Desktop::decode(&d.encode()).expect("reads");
    let kept = Some((PathBuf::from("src/a file.rs"), true, 620));
    assert_eq!(back.beside, kept);

    // Outside the project, or none: one editor.
    let outside = Desktop::default().with_beside(root, Some(Path::new("/x.rs")), true, 500);
    assert_eq!(outside.beside, None);
    assert_eq!(
        Desktop::decode(&outside.encode()).expect("reads").beside,
        None
    );
}
