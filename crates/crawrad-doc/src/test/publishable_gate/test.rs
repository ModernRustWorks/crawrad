use super::*;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn the_scan_reads_the_whole_workspace() {
    let found = packages(&root());
    assert!(
        found.len() > 30,
        "the scan found the workspace, not a corner of it: {}",
        found.len()
    );
    for name in PUBLIC {
        assert!(found.contains_key(name), "{name} is in the workspace");
    }
}

#[test]
fn every_crate_carries_a_publish_decision() {
    let bad = violations(&packages(&root()));
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn a_private_crate_without_the_key_is_caught() {
    let mut found = BTreeMap::new();
    found.insert("crawrad-ide".to_string(), Package::default());
    let bad = violations(&found);
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].contains("publish = false"), "{}", bad[0]);
}

#[test]
fn a_public_crate_missing_its_fields_is_caught() {
    let mut found = BTreeMap::new();
    found.insert(
        "crawrad-note".to_string(),
        Package {
            missing_fields: vec!["readme".to_string()],
            ..Package::default()
        },
    );
    let bad = violations(&found);
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].contains("without readme"), "{}", bad[0]);
}

#[test]
fn a_public_crate_depending_on_a_private_one_is_caught() {
    let mut found = BTreeMap::new();
    found.insert(
        "crawrad-note".to_string(),
        Package {
            path_deps: vec![("crawrad-ir".to_string(), true)],
            ..Package::default()
        },
    );
    let bad = violations(&found);
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].contains("no matching package"), "{}", bad[0]);
}

#[test]
fn a_path_dependency_without_a_version_is_caught() {
    let mut found = BTreeMap::new();
    found.insert(
        "crawrad-note".to_string(),
        Package {
            path_deps: vec![("crawrad-note-format".to_string(), false)],
            ..Package::default()
        },
    );
    let bad = violations(&found);
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].contains("no version"), "{}", bad[0]);
}

#[test]
fn a_public_crate_must_not_declare_publish() {
    let mut found = BTreeMap::new();
    found.insert(
        "crawrad-note".to_string(),
        Package {
            has_publish_key: true,
            ..Package::default()
        },
    );
    let bad = violations(&found);
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].contains("must NOT carry"), "{}", bad[0]);
}

#[test]
fn the_two_public_crates_name_a_readme_that_exists() {
    let found = packages(&root());
    for name in PUBLIC {
        let package = &found[name];
        assert!(
            !package.readme_missing,
            "{name} names a readme file that is not there"
        );
        assert!(
            !package.missing_fields.contains(&"readme".to_string()),
            "{name} carries a readme key"
        );
    }
}
