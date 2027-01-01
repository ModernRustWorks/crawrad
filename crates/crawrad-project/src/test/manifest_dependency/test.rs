use super::{add, with_dependency};
use crate::fixture::folder;
use crawrad_codegen::Dependencia;
use std::path::Path;

const HEAD: &str = "[package]\nname = \"shop\"\nversion = \"0.1.0\"\n";
const MEMBER: &str = "C:/work/shop/shop";

fn with(text: &str, dep: &Dependencia) -> Option<String> {
    with_dependency(text, Path::new(MEMBER), dep).expect("a manifest")
}

fn part(path: &str) -> Dependencia {
    Dependencia::caminho("part", path)
}

#[test]
fn a_new_dependency_is_one_line_and_the_rest_stays() {
    let text = format!("{HEAD}\n# mine\n[dependencies]\nserde = \"1\" # mine too\n");
    let new = with(&text, &part("C:/work/parts/part")).expect("a line more");
    assert_eq!(
        new,
        format!("{text}part = {{ path = \"../../parts/part\" }}\n")
    );

    let new = with(&text, &Dependencia::registro("sys-locale", "0.3")).expect("a line more");
    assert_eq!(new, format!("{text}sys-locale = \"0.3\"\n"));

    let features = part("C:/work/parts/part").with_features(&["rusqlite", "pool"]);
    let new = with(HEAD, &features).expect("the table too");
    assert!(
        new.ends_with(
            "[dependencies]\npart = { path = \"../../parts/part\", features = [\"rusqlite\", \"pool\"] }\n"
        ),
        "{new}"
    );
}

/// Every generation asks for the same crates again.
#[test]
fn what_is_already_there_is_not_written_again() {
    let pinned = "part = { git = \"https://example.com/x\", tag = \"v1.0.0\" }";
    for line in [pinned, "part = \"1.0\"", "part = { workspace = true }"] {
        let text = format!("{HEAD}[dependencies]\n{line}\n");
        assert_eq!(with(&text, &part("C:/work/parts/part")), None, "{line}");
        assert_eq!(with(&text, &Dependencia::registro("part", "2")), None);
    }
    let table = format!("{HEAD}[dependencies.part]\npath = \"../../parts/part\"\n");
    assert_eq!(with(&table, &part("C:/work/parts/part")), None);
}

#[test]
fn only_the_feature_that_is_missing_is_added() {
    let wants = part("C:/work/parts/part").with_features(&["rusqlite", "mssql"]);
    let text = format!(
        "{HEAD}[dependencies]\npart = {{ git = \"https://example.com/x\", features = [\"mssql\"] }}\n"
    );
    let new = with(&text, &wants).expect("a feature more");
    assert!(
        new.contains("git = \"https://example.com/x\", features = [\"mssql\", \"rusqlite\"]"),
        "{new}"
    );
    assert_eq!(with(&new, &wants), None, "the second time changes nothing");

    let new = with(&format!("{HEAD}[dependencies]\npart = \"1.0\"\n"), &wants).expect("features");
    assert!(new.contains("version = \"1.0\", features = ["), "{new}");
}

#[test]
fn a_path_that_leads_nowhere_is_corrected() {
    let text = format!("{HEAD}[dependencies]\npart = {{ path = \"../../old/part\" }}\n");
    let new = with(&text, &part("C:/work/parts/part")).expect("another path");
    assert!(new.contains("path = \"../../parts/part\""), "{new}");
}

#[test]
fn a_manifest_that_cannot_be_read_says_why_and_is_left_alone() {
    let wrong = with_dependency("[package\n", Path::new(MEMBER), &part("C:/p"));
    let why = wrong.expect_err("not TOML");
    assert!(why.starts_with("Cargo.toml is not valid: "), "{why}");

    let why = with_dependency("dependencies = 3\n", Path::new(MEMBER), &part("C:/p"));
    assert!(why.is_err_and(|why| why.contains("is not a table")));

    let member = folder("manifest-dependency");
    assert!(add(&member, &part("C:/p")).is_err_and(|why| why.contains("Cargo.toml")));
    std::fs::write(member.join("Cargo.toml"), "[package\n").expect("a file");
    assert!(add(&member, &part("C:/p")).is_err());
    let left = std::fs::read_to_string(member.join("Cargo.toml")).expect("a file");
    assert_eq!(left, "[package\n");

    std::fs::write(member.join("Cargo.toml"), HEAD).expect("a file");
    add(&member, &Dependencia::registro("serde", "1")).expect("written");
    let left = std::fs::read_to_string(member.join("Cargo.toml")).expect("a file");
    assert!(left.ends_with("[dependencies]\nserde = \"1\"\n"), "{left}");
}
