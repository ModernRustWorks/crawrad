use super::*;

#[test]
fn round_trip_with_quotes_equals_and_non_ascii_text() {
    let tmp = crate::fixture::folder("locales-round-trip");
    let entries = vec![
        (
            "form.label.text".to_string(),
            "Non-ASCII: Olá mundo, çãé!".to_string(),
            "Non-ASCII: Hello world!".to_string(),
        ),
        (
            "form.special.text".to_string(),
            "With \"quotes\" and key=value pairs".to_string(),
            "With \"quotes\" and a=b".to_string(),
        ),
    ];
    write_locale(&tmp, "pt-BR", &entries).unwrap();
    let read_back = read_locale(&tmp, "pt-BR");
    assert_eq!(read_back, entries);
}

#[test]
fn bad_entry_is_skipped_and_missing_file_is_empty() {
    let tmp = crate::fixture::folder("locales-bad-entry");

    let missing = read_locale(&tmp, "nonexistent");
    assert!(missing.is_empty());

    let locales_dir = tmp.join(LOCALES_DIR);
    std::fs::create_dir_all(&locales_dir).unwrap();
    let toml_content = r#"
"good.one" = { text = "Valid Text", from = "English" }
"bad.scalar" = 42
"bad.missing_from" = { text = "Only text" }
"bad.missing_text" = { from = "Only from" }
"bad.non_string" = { text = 123, from = "From" }
"good.two" = { text = "Second Valid", from = "Second English" }
"#;
    std::fs::write(locales_dir.join("es.toml"), toml_content).unwrap();

    let read_back = read_locale(&tmp, "es");
    assert_eq!(
        read_back,
        vec![
            (
                "good.one".to_string(),
                "Valid Text".to_string(),
                "English".to_string()
            ),
            (
                "good.two".to_string(),
                "Second Valid".to_string(),
                "Second English".to_string()
            ),
        ]
    );
}

#[test]
fn list_locales_returns_sorted_codes() {
    let tmp = crate::fixture::folder("locales-list");
    let dummy_entries = vec![("key".to_string(), "text".to_string(), "from".to_string())];
    write_locale(&tmp, "pt-BR", &dummy_entries).unwrap();
    write_locale(&tmp, "de", &dummy_entries).unwrap();
    write_locale(&tmp, "fr", &dummy_entries).unwrap();
    write_locale(&tmp, "es", &dummy_entries).unwrap();

    std::fs::write(tmp.join(LOCALES_DIR).join("notes.txt"), "ignore me").unwrap();

    let codes = list_locales(&tmp);
    assert_eq!(codes, vec!["de", "es", "fr", "pt-BR"]);
}

#[test]
fn remove_locale_deletes_file_and_tolerates_missing() {
    let tmp = crate::fixture::folder("locales-remove");
    let dummy_entries = vec![("key".to_string(), "text".to_string(), "from".to_string())];
    write_locale(&tmp, "de", &dummy_entries).unwrap();
    assert_eq!(list_locales(&tmp), vec!["de"]);

    remove_locale(&tmp, "de").unwrap();
    assert!(list_locales(&tmp).is_empty());
    assert!(read_locale(&tmp, "de").is_empty());

    assert!(remove_locale(&tmp, "de").is_ok());
}

#[test]
fn set_entry_replaces_the_key_and_read_all_lists_every_locale() {
    let dir = std::env::temp_dir().join(format!("crawrad-locales-set-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    write_locale(&dir, "de", &[]).expect("write de");
    set_entry(&dir, "pt-BR", "f.b.text", "Ok", "OK").expect("set");
    set_entry(&dir, "pt-BR", "f.b.text", "Certo", "OK").expect("set again");
    set_entry(&dir, "pt-BR", "f.a.text", "Nome", "Name").expect("set other");
    let all = read_all(&dir);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].0, "de");
    assert!(all[0].1.is_empty());
    assert_eq!(all[1].0, "pt-BR");
    assert_eq!(
        all[1].1,
        vec![
            (
                "f.a.text".to_string(),
                "Nome".to_string(),
                "Name".to_string()
            ),
            (
                "f.b.text".to_string(),
                "Certo".to_string(),
                "OK".to_string()
            ),
        ]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_translations_are_kept_in_the_project_and_an_old_folder_goes_to_it() {
    let group = std::env::temp_dir().join(format!("crawrad-locales-of-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&group);
    let (app, other) = (group.join("app"), group.join("other"));
    let manifest = |dir: &Path, text: &str| {
        std::fs::create_dir_all(dir).expect("folder");
        std::fs::write(dir.join("Cargo.toml"), text).expect("manifest");
    };
    manifest(&group, "[workspace]\nmembers = [\"app\"]\n");
    manifest(&app, "[package]\nname = \"app\"\n");
    set_entry(&group, "pt-BR", "f.a.text", "Nome", "Name").expect("the old place");

    let (some_app, some_group) = (Some(app.clone()), Some(group.clone()));
    assert_eq!(project_of(some_app.clone(), some_group.clone()), some_app);
    write_locale(&app, "en", &[]).expect("not a translation");
    assert_eq!(translated(Some(&app)), ["pt-BR"]);
    assert!(!group.join(LOCALES_DIR).exists());
    assert_eq!(
        project_of(None, some_group.clone()),
        some_app,
        "nothing open"
    );

    // With two projects nobody knows whose they were: they stay.
    manifest(&group, "[workspace]\nmembers = [\"app\", \"other\"]\n");
    manifest(&other, "[package]\nname = \"other\"\n");
    set_entry(&group, "de", "f.a.text", "Name", "Name").expect("the old place");
    assert_eq!(
        project_of(Some(other.clone()), some_group.clone()),
        Some(other)
    );
    assert_eq!(list_locales(&group), ["de"]);
    let _ = std::fs::remove_dir_all(&group);
}

#[test]
fn a_text_of_several_lines_keeps_the_others() {
    let dir = crate::fixture::folder("locales-lines");
    let many = "Um\nDois\r\n\tTr\u{ea}s\u{1}\u{7f}";
    set_entry(&dir, "pt-BR", "a.text", "Nome", "Name").expect("the first");
    set_entry(&dir, "pt-BR", "b.text", many, "One\nTwo").expect("the lines");
    set_entry(&dir, "pt-BR", "c.text", "Fim", "End").expect("the last");
    let entry = |key: &str, text: &str, from: &str| (key.into(), text.into(), from.into());
    assert_eq!(
        read_locale(&dir, "pt-BR"),
        [
            entry("a.text", "Nome", "Name"),
            entry("b.text", many, "One\nTwo"),
            entry("c.text", "Fim", "End"),
        ]
    );
}

#[test]
fn a_file_that_would_lose_something_is_left_as_it_is() {
    let dir = crate::fixture::folder("locales-refused");
    let folder = dir.join(LOCALES_DIR);
    std::fs::create_dir_all(&folder).expect("folder");
    let good = "\"a.text\" = { text = \"Nome\", from = \"Name\" }\n";
    for (code, more) in [
        ("es", "\"b.text\" = { text = \"broken"),
        ("de", "\"b.text\" = 42\n"),
    ] {
        let path = folder.join(format!("{code}.toml"));
        let whole = format!("{good}{more}");
        std::fs::write(&path, &whole).expect("written");
        let why = set_entry(&dir, code, "c.text", "x", "y").expect_err("refused");
        assert!(why.contains(&format!("{code}.toml")), "{why}");
        assert_eq!(std::fs::read_to_string(&path).expect("read"), whole);
    }
}
