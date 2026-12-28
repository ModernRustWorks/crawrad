use super::{in_source, read};

fn pairs(found: &[(String, String)]) -> Vec<(&str, &str)> {
    found
        .iter()
        .map(|(k, e)| (k.as_str(), e.as_str()))
        .collect()
}

#[test]
fn every_text_written_in_place_is_found() {
    let source = r##"
        use crate::locales::say;
        fn a(n: usize) -> String {
            let t = crate::locales::say("app.today", "Today at \\"{time}\\"");
            // say("app.comment", "no")
            let s = "say(\"app.quoted\", \"no\")";
            format!("{} {}", say(r"app.raw", r#"Raw "text""#,), vec![say("app.deep", "Deep")].len())
        }
    "##
    .replace("\\\\", "\\");
    assert_eq!(
        pairs(&in_source(&source)),
        [
            ("app.today", "Today at \"{time}\""),
            ("app.raw", "Raw \"text\""),
            ("app.deep", "Deep"),
        ]
    );
}

#[test]
fn what_is_not_a_text_written_in_place_is_left_out() {
    let source = r#"
        fn say(key: &str, english: &str) {}
        fn b(key: &str) { say(key, "Key from elsewhere"); say("app.x", TEXT); say("", "None"); }
        fn c() { hearsay("app.y", "Other function"); say("app.one"); }
    "#;
    assert_eq!(in_source(source), []);
    assert_eq!(in_source("fn half( {"), []);
}

#[test]
fn a_text_that_has_a_name_is_found_by_it() {
    let source = r#"
        const TODAY: &str = "Today";
        mod texts { pub const DEEP: &str = "Deep"; }
        fn a(n: usize) {
            let line = "One line";
            say("app.today", TODAY);
            if n > 1 { let line = "Another"; say("app.inner", line); }
            say("app.line", line);
        }
        fn b(line: &str) { say("app.given", line); }
        fn c() { let t = "One"; let t = "Two"; say("app.twice", t); say("app.made", &format!("x")); }
        fn d() { let s = "Cut".len(); say("app.len", s); }
    "#;
    assert_eq!(
        pairs(&in_source(source)),
        [
            ("app.today", "Today"),
            ("app.inner", "Another"),
            ("app.line", "One line"),
        ]
    );
}

#[test]
fn a_project_is_read_without_its_generated_files_and_a_key_counts_once() {
    let root = std::env::temp_dir().join(format!("crawrad_code_texts_{}", std::process::id()));
    let src = root.join("src/form_main");
    std::fs::create_dir_all(&src).expect("folders");
    let write =
        |file: &str, text: &str| std::fs::write(root.join("src").join(file), text).expect(file);
    write(
        "form_main/view.rs",
        r#"fn a() { say("app.b", "B"); say("app.a", "A"); say("app.c", crate::z::TEXT); }"#,
    );
    write(
        "z.rs",
        r#"pub const TEXT: &str = "C"; fn a() { say("app.b", "Later B"); }"#,
    );
    write(
        "form_main.designer.rs",
        r#"fn a() { say("form_main.x.text", "X"); }"#,
    );
    write("locales.rs", r#"fn a() { say("app.none", "None"); }"#);
    let found = read(&root);
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(
        pairs(&found),
        [("app.a", "A"), ("app.b", "B"), ("app.c", "C")]
    );
}
