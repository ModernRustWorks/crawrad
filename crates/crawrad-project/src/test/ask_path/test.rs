use super::*;

fn never() -> Option<PathBuf> {
    panic!("the window of the system opened for an agent")
}

fn any(_: &Path) -> bool {
    true
}

/// **An agent never gets the window**: it has the path it gave, once, or a refusal that
/// says how to answer.
#[test]
fn an_agent_answers_with_a_path() {
    by_agent(Some("a.png".into()));
    assert_eq!(asked("Icon", "a file", any, never), Some("a.png".into()));
    assert_eq!(asked("Icon", "a file", any, never), None);
    let why = refusal().expect("it says why");
    assert!(why.contains("`path`") && why.contains("'Icon'"), "{why}");
    assert_eq!(refusal(), None, "told once");
}

#[test]
fn a_path_that_does_not_fit_is_refused() {
    by_agent(Some("nowhere".into()));
    assert_eq!(folder("Location"), None);
    assert_eq!(refusal().unwrap(), "'nowhere' is not a folder that exists");
    let here = std::env::temp_dir();
    by_agent(Some(here.clone()));
    assert_eq!(folder("Location"), Some(here.clone()));
    by_agent(Some(here.join("new.toml")));
    assert!(new_file("Export", "", "x.toml").is_some());
    by_agent(Some(here.join("no such folder").join("new.toml")));
    assert!(new_file("Export", "", "x.toml").is_none());
}

/// The person is asked again as soon as they use the mouse or the keyboard.
#[test]
fn a_person_gets_the_window() {
    let picked = || Some(PathBuf::from("chosen"));
    assert_eq!(asked("Icon", "a file", any, picked), Some("chosen".into()));
    by_agent(None);
    by_person();
    assert_eq!(asked("Icon", "a file", any, picked), Some("chosen".into()));
}

/// **The window of the system is opened in one place**: another would open it for an agent
/// too, and stop the IDE behind a window the agent does not see.
#[test]
fn only_a_runtime_opens_the_window_of_the_system() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut folders = vec![crates.to_path_buf()];
    let mut read = 0;
    while let Some(folder) = folders.pop() {
        for one in std::fs::read_dir(folder).unwrap().flatten() {
            let path = one.path();
            if path.is_dir() {
                let name = one.file_name();
                // The runtimes are of the programs of the user
                let runtime = name.to_string_lossy().starts_with("crawrad-runtime");
                if name != "target" && name != "test" && !runtime {
                    folders.push(path);
                }
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                read += 1;
                let text = std::fs::read_to_string(&path).unwrap();
                // What the generator writes is for a program of the user, who is a person
                let generator = path.to_string_lossy().contains("crawrad-codegen");
                let opens = text.contains("file_dialog::pick_") && !generator;
                assert!(
                    !opens && !text.contains("rfd::"),
                    "{}: ask through `ask_path`",
                    path.display()
                );
            }
        }
    }
    assert!(read > 500, "it read {read} files");
}

/// The picture an agent names is read, and nobody is asked.
#[test]
fn a_picture_given_is_read_with_no_window() {
    let dir = std::env::temp_dir().join(format!("pick-553-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let png = dir.join("a.png");
    std::fs::write(&png, b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR").unwrap();
    let got = picture(Some(png));
    assert!(
        matches!(got, Some(Ok(ref p)) if p.source() == Some("a.png")),
        "{got:?}"
    );
    std::fs::remove_dir_all(&dir).ok();
}
