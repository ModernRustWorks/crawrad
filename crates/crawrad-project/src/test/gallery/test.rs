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

fn file_url(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    if s.starts_with('/') {
        format!("file://{s}")
    } else {
        format!("file:///{s}")
    }
}

#[test]
fn parse_index_accepts_example_and_git_entries() {
    let toml = r#"
version = 1

[[template]]
id = "console-hello"
name = "Console hello"
category = "Console"
description = "A one-file console app that greets: the smallest cargo-generate template, to start from."
path = "templates/console-hello"

[[template]]
id = "web-starter"
name = "Web starter"
category = "Web"
description = "Starter web service"
git = "https://github.com/someone/their-template"
subfolder = "x/y"
"#;

    let entries = parse_index(toml).unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].id, "console-hello");
    assert_eq!(entries[0].name, "Console hello");
    assert_eq!(entries[0].category, "Console");
    assert_eq!(
        entries[0].source,
        GallerySource::Path("templates/console-hello".to_string())
    );
    assert_eq!(entries[1].id, "web-starter");
    assert_eq!(
        entries[1].source,
        GallerySource::Git {
            url: "https://github.com/someone/their-template".to_string(),
            subfolder: Some("x/y".to_string()),
        }
    );
}

#[test]
fn parse_index_refuses_bad_versions_and_entries() {
    // Missing version
    assert!(parse_index("[[template]]\nid = \"a\"\nname = \"A\"\npath = \"t\"\n").is_err());
    // Wrong version
    assert!(
        parse_index("version = 2\n[[template]]\nid = \"a\"\nname = \"A\"\npath = \"t\"\n").is_err()
    );
    // Missing id
    assert!(parse_index("version = 1\n[[template]]\nname = \"A\"\npath = \"t\"\n").is_err());
    // Missing name
    assert!(parse_index("version = 1\n[[template]]\nid = \"a\"\npath = \"t\"\n").is_err());
    // Missing both path and git
    assert!(parse_index("version = 1\n[[template]]\nid = \"a\"\nname = \"A\"\n").is_err());
    // Both path and git
    assert!(
        parse_index(
            "version = 1\n[[template]]\nid = \"a\"\nname = \"A\"\npath = \"t\"\ngit = \"https://example.com/r\"\n"
        )
        .is_err()
    );

    // Unsafe ids
    for bad_id in ["", "Bad", "a_b", "a b", "a/b", "../a", "C:"] {
        let toml =
            format!("version = 1\n[[template]]\nid = \"{bad_id}\"\nname = \"A\"\npath = \"t\"\n");
        assert!(parse_index(&toml).is_err(), "id {bad_id:?} must be refused");
    }

    // Unsafe paths
    for bad_path in [
        "/abs/path",
        "\\\\server\\share",
        "C:\\abs",
        "../out",
        "a/../../b",
        "",
    ] {
        let escaped = bad_path.replace('\\', "\\\\");
        let toml =
            format!("version = 1\n[[template]]\nid = \"a\"\nname = \"A\"\npath = \"{escaped}\"\n");
        assert!(
            parse_index(&toml).is_err(),
            "path {bad_path:?} must be refused"
        );
    }

    // Unsafe subfolder
    assert!(
        parse_index(
            "version = 1\n[[template]]\nid = \"a\"\nname = \"A\"\ngit = \"https://example.com/r\"\nsubfolder = \"../x\"\n"
        )
        .is_err()
    );
}

#[test]
fn refresh_read_cached_and_install_from_local_git_repo() {
    if Command::new("git").arg("--version").output().is_err() {
        eprintln!("skipping refresh_read_cached_and_install_from_local_git_repo: git not on PATH");
        return;
    }

    let guard = TempGuard::new("gallery-local");
    let repo = guard.path().join("gallery-repo");
    let tpl_dir = repo.join("templates").join("t1");
    std::fs::create_dir_all(tpl_dir.join("src")).unwrap();
    std::fs::write(
        tpl_dir.join("cargo-generate.toml"),
        "[crawrad]\ncategory = \"Console\"\ndescription = \"Hello from gallery\"\n",
    )
    .unwrap();
    std::fs::write(
        tpl_dir.join("Cargo.toml.liquid"),
        "[package]\nname = \"{{project-name}}\"\n",
    )
    .unwrap();
    std::fs::write(tpl_dir.join("src").join("main.rs"), "fn main() {}\n").unwrap();

    let repo_url = file_url(&repo);
    let index_toml = format!(
        r#"version = 1

[[template]]
id = "t1"
name = "Template One"
category = "Console"
description = "From path"
path = "templates/t1"

[[template]]
id = "t1-git"
name = "Template One Git"
category = "Console"
description = "From git subfolder"
git = "{repo_url}"
subfolder = "templates/t1"
"#
    );
    std::fs::write(repo.join("index.toml"), index_toml).unwrap();

    assert!(
        Command::new("git")
            .arg("init")
            .current_dir(&repo)
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(
        Command::new("git")
            .args(["add", "."])
            .current_dir(&repo)
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(
        Command::new("git")
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-m",
                "init",
            ])
            .current_dir(&repo)
            .output()
            .unwrap()
            .status
            .success()
    );

    let cache = guard.path().join("cache");
    let store = guard.path().join("store");

    let entries = refresh(&cache, &repo_url).unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].id, "t1");
    assert_eq!(entries[1].id, "t1-git");

    // With no network, or with a list that cannot be read, the one of before stays
    let gone = file_url(&guard.path().join("no-such-repo"));
    assert!(refresh(&cache, &gone).is_err());
    assert_eq!(read_cached(&cache).as_ref(), Ok(&entries));
    std::fs::write(repo.join("index.toml"), "version = 9\n").unwrap();
    let broken = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-am",
        "x",
    ];
    let git = Command::new("git").args(broken).current_dir(&repo).output();
    assert!(git.unwrap().status.success());
    let why = refresh(&cache, &repo_url).unwrap_err();
    assert!(why.contains("Unsupported gallery index version"), "{why}");
    assert_eq!(read_cached(&cache).as_ref(), Ok(&entries));
    let left = std::fs::read_dir(guard.path()).unwrap().flatten();
    let names: Vec<_> = left.map(|e| e.file_name()).collect();
    assert!(
        names
            .iter()
            .all(|n| !n.to_string_lossy().contains("incoming")),
        "{names:?}"
    );
    // The rest installs from the repository as it was
    let back = Command::new("git")
        .args(["reset", "--hard", "HEAD~1"])
        .current_dir(&repo)
        .output();
    assert!(back.unwrap().status.success());
    assert_eq!(
        refresh(&cache, &repo_url).as_ref(),
        Ok(&entries),
        "replaced again"
    );

    let cached = read_cached(&cache).unwrap();
    assert_eq!(cached, entries);

    // Install path entry
    let inst_path = install(&store, &cache, &entries[0]).unwrap();
    assert_eq!(inst_path.id, "t1");
    assert!(inst_path.path.join("src").join("main.rs").is_file());

    // Install git+subfolder entry
    let inst_git = install(&store, &cache, &entries[1]).unwrap();
    assert_eq!(inst_git.id, "t1-git");
    assert!(inst_git.path.join("src").join("main.rs").is_file());

    // Ensure no .incoming-gallery-* directory remains in store.
    for entry in std::fs::read_dir(&store).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        assert!(
            !name.starts_with(".incoming-gallery-"),
            "leftover incoming gallery folder found: {name}"
        );
    }
}
