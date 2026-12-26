use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("crawrad-name-prompt-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn typed(ask: NameAsk, text: &str) -> NamePrompt {
    NamePrompt {
        text: text.into(),
        ..NamePrompt::new(ask)
    }
}

#[test]
fn a_new_file_path_creates_its_folders_and_an_empty_file() {
    let dir = scratch("nested");
    let made = typed(NameAsk::NewFile(dir.clone()), "driving/scenery.rs")
        .apply()
        .unwrap();
    assert_eq!(made, dir.join("driving").join("scenery.rs"));
    assert_eq!(std::fs::read_to_string(&made).unwrap(), "");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_new_folder_is_made_with_the_name_typed() {
    let dir = scratch("folder");
    let made = typed(NameAsk::NewFolder(dir.clone()), " assets ")
        .apply()
        .unwrap();
    assert!(made.is_dir());
    assert_eq!(made, dir.join("assets"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rename_keeps_the_item_in_its_folder() {
    let dir = scratch("rename");
    let from = dir.join("old.rs");
    std::fs::write(&from, "x").unwrap();
    let made = typed(NameAsk::Rename(from.clone()), "new.rs")
        .apply()
        .unwrap();
    assert_eq!(made, dir.join("new.rs"));
    assert!(!from.exists());
    assert_eq!(std::fs::read_to_string(made).unwrap(), "x");
    let moved = typed(NameAsk::Rename(dir.join("new.rs")), "sub/new.rs").destination();
    assert_eq!(moved, Err("Rename takes a name, not a path".into()));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_name_is_refused_before_anything_is_written() {
    let dir = scratch("refused");
    std::fs::write(dir.join("taken.rs"), "").unwrap();
    let ask = || NameAsk::NewFile(dir.clone());
    assert_eq!(typed(ask(), "  ").apply(), Err("Type a name".into()));
    assert!(
        typed(ask(), "../out.rs")
            .apply()
            .unwrap_err()
            .contains("no `..`")
    );
    assert!(
        typed(ask(), "taken.rs")
            .apply()
            .unwrap_err()
            .contains("already exists")
    );
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_prompt_says_what_it_is_for() {
    let file = NamePrompt::new(NameAsk::NewFile(PathBuf::from("src")));
    assert_eq!(
        (file.title(), file.primary(), file.text.as_str()),
        ("New File", "Create", "new_file.rs")
    );
    let rename = NamePrompt::new(NameAsk::Rename(PathBuf::from("src/main.rs")));
    assert_eq!(
        (rename.title(), rename.primary(), rename.text.as_str()),
        ("Rename", "Rename", "main.rs")
    );
    assert_eq!(rename.what(), "Rename `main.rs` to");
    let refused = NamePrompt {
        message: "no".into(),
        ..file
    };
    assert_eq!(refused.hint(), "no");
}

#[test]
fn a_round_of_events_types_refuses_and_then_creates() {
    let dir = scratch("answer");
    let mut p = NamePrompt::new(NameAsk::NewFile(dir.clone()));
    assert_eq!(p.answer(Some(" ".into()), false, true), Answer::Open);
    assert_eq!(p.labels()[2], "Type a name");
    assert_eq!(p.answer(Some("a.rs".into()), false, false), Answer::Open);
    assert_eq!(
        p.labels()[2],
        NamePrompt::new(NameAsk::NewFile(dir.clone())).hint()
    );
    let made = dir.join("a.rs");
    let done = format!("Created {}", made.display());
    assert_eq!(
        p.answer(None, false, true),
        Answer::Done(made.clone(), done)
    );
    assert!(made.is_file());
    assert_eq!(p.answer(None, true, true), Answer::Closed);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_path_shown_and_made_has_one_kind_of_separator() {
    let dir = scratch("separators");
    let mixed = PathBuf::from(format!("{}/sub", dir.display()));
    std::fs::create_dir_all(&mixed).unwrap();
    let p = typed(NameAsk::NewFile(mixed), "a/b.rs");
    let made = p.destination().unwrap();
    let main = std::path::MAIN_SEPARATOR;
    let other = if main == '/' { '\\' } else { '/' };
    assert!(
        !made.to_string_lossy().contains(other),
        "{}",
        made.display()
    );
    assert!(!p.what().contains(other), "{}", p.what());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn delete_asks_first_and_only_deletes_when_confirmed() {
    let dir = scratch("delete");
    let file = dir.join("gone.rs");
    std::fs::write(&file, "").unwrap();
    let mut p = NamePrompt::new(NameAsk::Delete(file.clone()));
    assert!(!p.takes_name() && !p.focus);
    assert_eq!((p.title(), p.primary()), ("Delete", "Delete"));
    assert_eq!(p.what(), "Delete `gone.rs`?");
    assert!(p.hint().contains(crawrad_os::trash::PLACE));
    assert_eq!(p.answer(None, false, false), Answer::Open);
    assert_eq!(p.answer(None, true, false), Answer::Closed);
    assert!(file.exists(), "nothing is deleted before the button");
    let done = format!("Deleted {}", file.display());
    assert_eq!(
        p.answer(None, false, true),
        Answer::Done(file.clone(), done)
    );
    assert!(!file.exists());
    let folder = dir.join("sub");
    std::fs::create_dir_all(folder.join("deep")).unwrap();
    let form = folder.with_file_name("form_x.crawform");
    std::fs::write(&form, "{}").unwrap();
    std::fs::write(form.with_extension("rs"), "").unwrap();
    let p = NamePrompt::new(NameAsk::Delete(form.clone()));
    assert_eq!(p.what(), "Delete the form `form_x.crawform` and its code?");
    assert_eq!(p.left_behind(), [form.clone(), form.with_extension("rs")]);
    p.apply().unwrap();
    assert!(!form.exists() && !form.with_extension("rs").exists());
    let p = NamePrompt::new(NameAsk::Delete(folder.clone()));
    assert_eq!(p.what(), "Delete the folder `sub` and everything in it?");
    p.apply().unwrap();
    assert!(!folder.exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn renaming_a_form_gives_it_the_name_and_not_only_the_file() {
    let dir = scratch("form");
    let old = dir.join("form_main.crawform");
    let form = crawrad_ir::Document::new("form_main", "Form");
    form.save(&old).unwrap();
    for (name, why) in [
        ("form_edit.rs", "A form keeps its `.crawform`"),
        ("2nd form.crawform", "2nd form"),
    ] {
        let refused = typed(NameAsk::Rename(old.clone()), name).apply();
        assert!(refused.unwrap_err().contains(why), "{name}");
        assert!(old.exists());
    }
    let p = typed(NameAsk::Rename(old.clone()), "form_edit.crawform");
    assert!(p.hint().contains("modules"), "{}", p.hint());
    assert_eq!(p.left_behind(), [old.clone(), dir.join("form_main.rs")]);
    let made = p.apply().unwrap();
    assert_eq!(made, dir.join("form_edit.crawform"));
    assert!(!old.exists());
    let back = crawrad_ir::Document::load(&made).unwrap();
    assert_eq!(back.node(&back.root).unwrap().name(), "form_edit");
    std::fs::remove_dir_all(dir).unwrap();
}
