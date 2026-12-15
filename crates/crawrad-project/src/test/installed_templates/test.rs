use super::*;
use std::path::PathBuf;
use std::process::Command;

struct TempGuard(PathBuf);

impl TempGuard {
    fn new(prefix: &str) -> Self {
        Self(crate::fixture::folder(prefix))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write_valid_template(dir: &Path, config: Option<&str>) {
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src").join("main.rs"), "fn main() {}\n").unwrap();
    if let Some(toml_body) = config {
        std::fs::write(dir.join("cargo-generate.toml"), toml_body).unwrap();
    }
}

#[test]
fn install_folder_lists_sorted_and_counts_categories() {
    let guard = TempGuard::new("installed-tpl-list");
    let store = guard.path().join("store");

    let web_src = guard.path().join("web-app");
    write_valid_template(
        &web_src,
        Some("[crawrad]\ncategory = \"Web\"\ndescription = \"Web starter\"\n"),
    );

    let plain_src = guard.path().join("alpha-plain");
    write_valid_template(&plain_src, None);

    let web_installed = install_folder(&store, &web_src, None).unwrap();
    let plain_installed = install_folder(&store, &plain_src, None).unwrap();

    assert_eq!(web_installed.id, "web-app");
    assert_eq!(web_installed.name, "Web app");
    assert_eq!(web_installed.category, "Web");
    assert_eq!(web_installed.description, "Web starter");
    assert_eq!(
        web_installed.source,
        format!("folder {}", web_src.to_string_lossy())
    );
    assert!(
        web_installed
            .path
            .join("crawrad-template-source.toml")
            .is_file()
    );

    assert_eq!(plain_installed.id, "alpha-plain");
    assert_eq!(plain_installed.name, "Alpha plain");
    assert_eq!(plain_installed.category, "Other");
    assert_eq!(plain_installed.description, "");

    let listed = list(&store);
    assert_eq!(listed.len(), 2);
    // Sorted by category ("Other" < "Web"), then name.
    assert_eq!(listed[0].id, "alpha-plain");
    assert_eq!(listed[0].category, "Other");
    assert_eq!(listed[1].id, "web-app");
    assert_eq!(listed[1].category, "Web");

    let counts = categories(&listed);
    assert_eq!(
        counts,
        vec![("Other".to_string(), 1), ("Web".to_string(), 1)]
    );
}

#[test]
fn install_folder_refuses_duplicate_id() {
    let guard = TempGuard::new("installed-tpl-dup");
    let store = guard.path().join("store");
    let src = guard.path().join("my-tpl");
    write_valid_template(&src, None);

    install_folder(&store, &src, None).unwrap();
    let err = install_folder(&store, &src, None).unwrap_err();
    assert_eq!(
        err,
        "a template named my-tpl is already installed: remove it first"
    );
}

#[test]
fn install_folder_refuses_invalid_template_and_leaves_store_clean() {
    let guard = TempGuard::new("installed-tpl-invalid");
    let store = guard.path().join("store");
    let bad_src = guard.path().join("broken");
    std::fs::create_dir_all(&bad_src).unwrap();
    std::fs::write(bad_src.join("cargo-generate.toml"), "[broken\n= invalid").unwrap();

    let err = install_folder(&store, &bad_src, None).unwrap_err();
    assert!(
        err.contains("Invalid") || err.contains("cargo-generate.toml"),
        "unexpected error: {err}"
    );
    assert!(list(&store).is_empty());
    assert!(!store.join("broken").exists());
}

#[test]
fn install_folder_skips_git_and_target_directories() {
    let guard = TempGuard::new("installed-tpl-skip");
    let store = guard.path().join("store");
    let src = guard.path().join("repo-tpl");
    write_valid_template(&src, None);
    std::fs::create_dir_all(src.join(".git")).unwrap();
    std::fs::write(src.join(".git").join("HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::create_dir_all(src.join("target")).unwrap();
    std::fs::write(src.join("target").join("artifact.bin"), b"data").unwrap();

    let installed = install_folder(&store, &src, None).unwrap();
    assert!(!installed.path.join(".git").exists());
    assert!(!installed.path.join("target").exists());
    assert!(installed.path.join("src").join("main.rs").is_file());
}

#[test]
fn install_git_from_local_repo_and_cleans_incoming() {
    if Command::new("git").arg("--version").output().is_err() {
        eprintln!("skipping install_git_from_local_repo_and_cleans_incoming: git not on PATH");
        return;
    }

    let guard = TempGuard::new("installed-tpl-git");
    let store = guard.path().join("store");
    let repo_dir = guard.path().join("sample-git-tpl.git");
    std::fs::create_dir_all(&repo_dir).unwrap();
    write_valid_template(
        &repo_dir,
        Some("[crawrad]\ncategory = \"CLI\"\ndescription = \"From git\"\n"),
    );

    let init = Command::new("git")
        .arg("init")
        .current_dir(&repo_dir)
        .output()
        .unwrap();
    assert!(init.status.success(), "git init failed");

    let add = Command::new("git")
        .args(["add", "."])
        .current_dir(&repo_dir)
        .output()
        .unwrap();
    assert!(add.status.success(), "git add failed");

    let commit = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-m",
            "init",
        ])
        .current_dir(&repo_dir)
        .output()
        .unwrap();
    assert!(commit.status.success(), "git commit failed");

    let url = repo_dir.to_string_lossy().into_owned();
    let installed = install_git(&store, &url, None).unwrap();
    assert_eq!(installed.id, "sample-git-tpl");
    assert_eq!(installed.category, "CLI");
    assert_eq!(installed.description, "From git");
    assert_eq!(installed.source, format!("git {url}"));
    assert!(installed.path.join("src").join("main.rs").is_file());

    // Ensure no .incoming-* directory remains in store.
    for entry in std::fs::read_dir(&store).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        assert!(
            !name.starts_with(".incoming-"),
            "leftover incoming folder found: {name}"
        );
    }
}

#[test]
fn remove_deletes_installed_and_refuses_unsafe_or_unknown_ids() {
    let guard = TempGuard::new("installed-tpl-remove");
    let store = guard.path().join("store");
    let sibling = guard.path().join("sibling-keep");
    std::fs::create_dir_all(&sibling).unwrap();
    std::fs::write(sibling.join("keep.txt"), "important").unwrap();

    let src = guard.path().join("to-remove");
    write_valid_template(&src, None);
    install_folder(&store, &src, None).unwrap();

    assert!(remove(&store, "..").is_err());
    assert!(remove(&store, "a/b").is_err());
    // A drive letter is not inside the store: `store.join("C:")` on Windows
    // is the drive's current folder.
    for id in ["C:", "c:x", "a b", "a\\b", "\\\\server\\share"] {
        assert!(remove(&store, id).is_err(), "{id:?} must be refused");
    }
    assert!(remove(&store, "").is_err());
    assert!(remove(&store, "does-not-exist").is_err());

    assert!(sibling.join("keep.txt").is_file());
    assert!(store.join("to-remove").is_dir());

    remove(&store, "to-remove").unwrap();
    assert!(!store.join("to-remove").exists());
    assert!(sibling.join("keep.txt").is_file());
}

#[test]
fn id_sanitizing_normalizes_punctuation_and_spaces() {
    let guard = TempGuard::new("installed-tpl-sanitize");
    let store = guard.path().join("store");
    let src = guard.path().join("My Template!");
    write_valid_template(&src, None);

    let installed = install_folder(&store, &src, None).unwrap();
    assert_eq!(installed.id, "my-template-");
    assert!(store.join("my-template-").is_dir());
}
