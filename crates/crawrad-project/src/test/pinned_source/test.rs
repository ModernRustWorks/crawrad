//! A project names the public crates, and this machine builds its own copy.

use super::*;

/// A copy of CrawRAD and a project beside it, on this disk.
fn scene(name: &str) -> (PathBuf, Pin, PathBuf) {
    let dir = std::env::temp_dir().join(format!("crawrad-pin-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for krate in [
        "crawrad/crates/crawrad-runtime",
        "crawrad/crates/crawrad-runtime-makepad",
        "crawrad/components/datagrid",
        "crawrad/vendor/makepad-platform",
        "app/app",
        "app/shared",
    ] {
        std::fs::create_dir_all(dir.join(krate)).unwrap();
        std::fs::write(dir.join(krate).join("Cargo.toml"), "").unwrap();
    }
    let pin = Pin {
        key: "tag",
        version: "v9.9.9".into(),
        local: plain(&dir.join("crawrad")).unwrap(),
    };
    std::fs::write(
        dir.join("app/Cargo.toml"),
        "[workspace]\nmembers = [\"app\"]\n\n[patch.crates-io]\nmakepad-platform = { path = \"../crawrad/vendor/makepad-platform\" }\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("app/app/Cargo.toml"),
        "[package]\nname = \"app\"\n\n[dependencies]\n# mine\nserde = \"1\"\nshared = { path = \"../shared\" }\n\
         crawrad-runtime = { path = \"../../crawrad/crates/crawrad-runtime\" }\n\
         datagrid = { version = \"0.1.0\", path = \"../../crawrad/components/datagrid\", features = [\"x\"] }\n",
    )
    .unwrap();
    let member = dir.join("app/app");
    (dir, pin, member)
}

fn read(p: PathBuf) -> String {
    std::fs::read_to_string(p).unwrap()
}

#[test]
fn the_manifests_name_the_public_version_and_no_path_of_this_machine() {
    let (dir, pin_to, member) = scene("manifests");
    assert_eq!(pin(&member, &pin_to), Ok(true));
    let text = read(member.join("Cargo.toml"));
    let at = format!("git = \"{REPOSITORY}\", tag = \"v9.9.9\"");
    assert!(
        text.contains(&format!("crawrad-runtime = {{ {at} }}")),
        "{text}"
    );
    assert!(
        text.contains(&at) && text.contains("features = [\"x\"]"),
        "{text}"
    );
    // What is not CrawRAD's stays as it was, comments included.
    for kept in ["# mine\nserde = \"1\"", "shared = { path = \"../shared\" }"] {
        assert!(text.contains(kept), "{text}");
    }
    let root = read(dir.join("app/Cargo.toml"));
    assert!(
        root.contains(&format!("makepad-platform = {{ {at} }}")),
        "{root}"
    );
    assert!(!text.contains("../crawrad") && !root.contains("../crawrad"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn this_machine_builds_its_own_copy_and_git_never_sees_it() {
    let (dir, pin_to, member) = scene("local");
    pin(&member, &pin_to).unwrap();
    let config = read(dir.join("app/.cargo/config.toml"));
    let doc: DocumentMut = config.parse().unwrap();
    for (source, name, place) in [
        (REPOSITORY, "crawrad-runtime", "crates/crawrad-runtime"),
        (REPOSITORY, "datagrid", "components/datagrid"),
        ("crates-io", "makepad-platform", "vendor/makepad-platform"),
    ] {
        let path = doc["patch"][source][name]["path"].as_str().unwrap();
        assert_eq!(path, slashed(&pin_to.local.join(place)));
    }
    assert!(read(dir.join("app/.gitignore")).contains("/.cargo/config.toml"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn pinning_again_changes_nothing_and_a_newer_ide_moves_the_version() {
    let (dir, mut pin_to, member) = scene("again");
    pin(&member, &pin_to).unwrap();
    let first = read(member.join("Cargo.toml"));
    assert_eq!(pin(&member, &pin_to), Ok(false));
    assert_eq!(read(member.join("Cargo.toml")), first);
    (pin_to.key, pin_to.version) = ("rev", "abc123".into());
    assert_eq!(pin(&member, &pin_to), Ok(true));
    let moved = read(member.join("Cargo.toml"));
    assert!(
        moved.contains("rev = \"abc123\"") && !moved.contains("tag ="),
        "{moved}"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_component_of_the_project_gets_the_same_crawrad() {
    let (dir, pin_to, member) = scene("component");
    // One inside the project, one of the user's elsewhere on the disk.
    for (place, dep) in [
        (
            "app/components/gauge",
            format!("git = \"{REPOSITORY}\", tag = \"v1.0.0\""),
        ),
        (
            "mine/dial",
            format!("git = \"{REPOSITORY}\", tag = \"v1.0.0\""),
        ),
    ] {
        std::fs::create_dir_all(dir.join(place)).unwrap();
        let text = format!("[workspace]\n\n[dependencies]\ndatagrid = {{ {dep} }}\n");
        std::fs::write(dir.join(place).join("Cargo.toml"), text).unwrap();
    }
    std::fs::write(
        member.join("Cargo.toml"),
        "[dependencies]\ngauge = { path = \"../components/gauge\" }\ndial = { path = \"../../mine/dial\" }\n",
    )
    .unwrap();
    pin(&member, &pin_to).unwrap();
    assert!(read(dir.join("app/components/gauge/Cargo.toml")).contains("v9.9.9"));
    assert!(read(dir.join("mine/dial/Cargo.toml")).contains("v1.0.0"));
    // Both build with the app, so the app's own patch has to reach them.
    assert!(read(dir.join("app/.cargo/config.toml")).contains("components/datagrid"));
    // Alone, the component is its own workspace, with its own patch.
    pin(&dir.join("app/components/gauge"), &pin_to).unwrap();
    assert!(
        dir.join("app/components/gauge/.cargo/config.toml")
            .is_file()
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_config_of_the_users_keeps_its_own_lines() {
    let (dir, pin_to, member) = scene("config");
    std::fs::create_dir_all(dir.join("app/.cargo")).unwrap();
    let mine = "[build]\njobs = 2 # mine\n";
    std::fs::write(dir.join("app/.cargo/config.toml"), mine).unwrap();
    pin(&member, &pin_to).unwrap();
    let config = read(dir.join("app/.cargo/config.toml"));
    assert!(config.contains("jobs = 2 # mine") && config.contains("crawrad-runtime"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_project_inside_crawrads_own_folder_keeps_its_paths() {
    let (dir, mut pin_to, member) = scene("inside");
    pin_to.local = plain(&dir).unwrap();
    let before = read(member.join("Cargo.toml"));
    assert_eq!(pin(&member, &pin_to), Ok(false));
    assert_eq!(read(member.join("Cargo.toml")), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_dialog_says_where_the_crates_come_from() {
    let (dir, mut pin_to, _) = scene("said");
    assert!(said(Some(&pin_to)).contains("v9.9.9"));
    (pin_to.key, pin_to.version) = ("rev", "0123456789abcdef".into());
    assert!(said(Some(&pin_to)).ends_with("commit 01234567 on GitHub"));
    assert!(said(None).contains("by path"));
    std::fs::remove_dir_all(dir).unwrap();
}

/// The IDE went to another folder: Cargo read nothing of the project until a Generate (#562).
#[test]
fn a_project_whose_copy_is_gone_is_pointed_at_this_one() {
    let (dir, pin_to, member) = scene("moved");
    let (root, config) = (dir.join("app"), dir.join("app/.cargo/config.toml"));
    pin(&member, &pin_to).unwrap();
    let right = read(config.clone());
    assert!(!mend_to(&root, &pin_to.local), "nothing to repair");

    let old = right.replace("/crawrad/", "/crawrad-old/") + "\n[build]\njobs = 2 # mine\n";
    assert_ne!(old, right);
    std::fs::write(&config, old).unwrap();
    assert!(mend_to(&root, &pin_to.local));
    assert_eq!(
        read(config.clone()),
        right.clone() + "\n[build]\njobs = 2 # mine\n"
    );
    assert!(!mend_to(&dir, &pin_to.local), "no such file is no harm");
    std::fs::remove_dir_all(dir).unwrap();
}
