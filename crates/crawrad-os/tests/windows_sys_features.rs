//! Another crate of the graph can turn a part of `windows-sys` on, and then this crate
//! compiles without asking for it, until the graph changes.

use std::path::Path;

/// Whether the manifest asks for a part of `windows-sys`, by itself or inside a longer name.
fn asked(manifest: &str, part: &str) -> bool {
    manifest
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .flat_map(|line| line.split(['"', '/']))
        .any(|word| word == part || word.starts_with(&format!("{part}_")))
}

#[test]
fn every_part_in_use_is_asked_for() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).expect("the manifest");
    let mut uses = 0;
    for entry in std::fs::read_dir(root.join("src")).expect("the sources") {
        let path = entry.expect("a file").path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).expect("a source");
        for line in source.lines().filter(|line| !line.contains("//")) {
            let Some((_, used)) = line.split_once("windows_sys::Win32::") else {
                continue;
            };
            let ends = |c: char| !(c.is_alphanumeric() || c == '_' || c == ':');
            let used = used.split(ends).next().unwrap_or_default();
            let (module, _) = used.rsplit_once("::").unwrap_or((used, ""));
            // `SYSTEMTIME::default()`: a type is no part. `UI` and `IO` are.
            let is_type = |word: &str| word.len() > 2 && word == word.to_uppercase();
            let words: Vec<_> = module.split("::").take_while(|w| !is_type(w)).collect();
            let part = format!("Win32_{}", words.join("_"));
            uses += 1;
            assert!(
                asked(&manifest, &part),
                "{}: {part} is not asked for",
                path.display()
            );
        }
    }
    assert!(uses > 20, "only {uses} uses were read");
}

#[test]
fn a_part_nobody_asks_for_is_told_apart() {
    let manifest = "# \"windows-sys/Win32_System_Console\"\n\"windows-sys/Win32_UI_Shell\"";
    assert!(asked(manifest, "Win32_UI_Shell"));
    assert!(!asked(manifest, "Win32_UI_Sh"));
    assert!(!asked(manifest, "Win32_System_Console"));
}
