use super::*;
use crate::workspace::{CargoDependency, CargoTarget};

/// An empty folder for the test called `name`.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("crawrad-dist-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// A package whose folder is `<base>/<name>` and has `files`.
fn package(base: &Path, name: &str, files: &[(&str, &str)]) -> CargoPackage {
    for (file, text) in files {
        let path = base.join(name).join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    CargoPackage {
        name: name.into(),
        targets: Vec::new(),
        manifest_path: base.join(name).join("Cargo.toml"),
        version: "1.2.0".into(),
        license: Some("MIT".into()),
        authors: Vec::new(),
        dependencies: Vec::new(),
    }
}

/// **Each package's files go where Makepad looks for them**, and the font that may not be
/// handed on is changed for the runtime's.
#[test]
fn what_is_read_goes_beside_the_program() {
    let base = folder("resources");
    let font = "resources/LiberationMono-Regular.ttf";
    let packages = [
        package(
            &base,
            "makepad-widgets",
            &[(font, "old"), ("resources/a.ttf", "a")],
        ),
        package(&base, "crawrad-runtime-makepad", &[(font, "ours")]),
        package(&base, "plain", &[("src/lib.rs", "")]),
    ];
    let into = base.join("out");
    resources(&packages, &into).unwrap();
    let said = |path: &str| std::fs::read_to_string(into.join(path)).unwrap();
    assert_eq!(said("makepad_widgets/resources/a.ttf"), "a");
    assert_eq!(
        said("makepad_widgets/resources/LiberationMono-Regular.ttf"),
        "ours"
    );
    assert!(!into.join("plain").exists());
    std::fs::remove_dir_all(&base).unwrap();
}

/// **Every package says its terms, and a text that two share is written once.**
#[test]
fn the_licences_go_with_the_program() {
    let base = folder("notices");
    let packages = [
        package(&base, "one", &[("LICENSE-MIT", "Be kind.\r\n")]),
        package(&base, "two", &[("license.txt", "Be kind.")]),
        package(&base, "three", &[]),
        package(&base.join("mine"), "app", &[]),
    ];
    let said = notices(&packages, &base.join("mine"));
    assert!(!said.contains("app 1.2.0"), "{said}");
    for name in ["one 1.2.0: MIT", "two 1.2.0: MIT", "three 1.2.0: MIT"] {
        assert!(said.contains(name), "{said}");
    }
    assert_eq!(said.matches("Be kind.").count(), 1);
    assert!(said.contains("one 1.2.0, two 1.2.0"));
    std::fs::remove_dir_all(&base).unwrap();
}

/// **The setup is of this program and no other**: the same name is the same program at
/// any version, and no letter of a title is taken for a command.
#[test]
fn the_setup_is_told_what_the_program_is() {
    let of = |name, title, version| {
        script_of(&Program {
            name,
            title,
            version,
            author: "Ana",
            icon: None,
        })
    };
    let first = of("notes", "My {best} \"notes\"", "1.0.0");
    assert!(first.contains("AppName=My {{best} 'notes'\n"), "{first}");
    assert!(first.contains("DefaultDirName={autopf}\\My {{best} 'notes'\n"));
    assert!(first.contains("OutputBaseFilename=notes-1.0.0-setup\n"));
    assert!(first.contains("Source: \"notes\\*\"; DestDir: \"{app}\""));
    let id = |script: &str| {
        let line = script.lines().find(|line| line.starts_with("AppId="));
        line.unwrap().to_string()
    };
    assert_eq!(id(&first), id(&of("notes", "Notes", "2.0.0")));
    assert_ne!(id(&first), id(&of("other", "Notes", "2.0.0")));
    let whole = id(&first);
    assert!(
        whole.starts_with("AppId={{") && whole.ends_with('}'),
        "{whole}"
    );
    assert_eq!(whole.len(), "AppId={{".len() + 36 + 1);
}

/// **A program of the same project that this one needs goes with it**; one that it does not
/// need stays, and so does one that came from elsewhere.
#[test]
fn a_program_that_is_needed_goes_too() {
    let base = PathBuf::from("w");
    let mut all: Vec<_> = ["app", "helper", "tool", "lib"]
        .map(|name| package(&base, name, &[]))
        .into();
    all.push(package(Path::new("registry"), "far", &[]));
    for one in &mut all {
        let kind = if one.name == "lib" { "lib" } else { "bin" };
        one.targets.push(CargoTarget {
            name: format!("{}-run", one.name),
            kind: vec![kind.into()],
        });
    }
    let needs = ["helper", "lib", "far"].map(|name| CargoDependency { name: name.into() });
    all[0].dependencies.extend(needs);
    let found = companions(&all, &all[0], &base);
    let programs: Vec<_> = found.iter().flat_map(|one| one.programs()).collect();
    assert_eq!(programs, ["helper-run"]);
}

/// **What someone else put in `dist` stays there**, and nothing is built.
#[test]
fn a_folder_that_is_not_ours_is_left_alone() {
    let member = folder("theirs");
    let kept = member.join("dist").join("mine.txt");
    std::fs::create_dir_all(kept.parent().unwrap()).unwrap();
    std::fs::write(&kept, "work").unwrap();
    let why = publish(
        &member,
        &member,
        "none",
        &mut |_| panic!("it began"),
        &|| false,
    )
    .unwrap_err();
    assert!(why.contains("did not publish"), "{why}");
    assert!(kept.is_file());
    std::fs::remove_dir_all(&member).unwrap();
}

/// **A publish that fails leaves the last good one where it was (#540).** It was taken
/// away before the build, and a program that did not compile left nothing at all.
#[test]
fn a_program_that_does_not_build_leaves_the_last_publish() {
    let base = folder("fails");
    let write = |file: &str, text: &str| {
        let file = base.join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    };
    write(
        "Cargo.toml",
        "[package]\nname = \"broken\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    );
    write("src/main.rs", "fn main() { missing(); }\n");
    write("dist/.crawrad-web-publish", "crawrad desktop publish\n");
    write("dist/broken/broken.exe", "the last good one");
    let done = super::publish(&base, &base, "broken", &mut |_| {}, &|| false);
    assert!(done.is_err());
    let kept = std::fs::read_to_string(base.join("dist/broken/broken.exe"));
    assert_eq!(kept.unwrap(), "the last good one");
    std::fs::remove_dir_all(base).unwrap();
}
