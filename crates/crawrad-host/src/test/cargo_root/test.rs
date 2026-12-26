//! `cargo_root`: cargo runs where the active project applies.

use crate::HostModel;

#[test]
fn cargo_runs_in_the_workspace_not_in_the_open_files_member() {
    let ws = std::env::temp_dir().join(format!("crawrad_cargo_root_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&ws);
    for m in ["app", "lib_a"] {
        std::fs::create_dir_all(ws.join(m).join("src")).unwrap();
        let manifest =
            format!("[package]\nname = \"{m}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n");
        std::fs::write(ws.join(m).join("Cargo.toml"), manifest).unwrap();
        std::fs::write(ws.join(m).join("src").join("lib.rs"), "").unwrap();
    }
    let root = "[workspace]\nmembers = [\"app\", \"lib_a\"]\ndefault-members = [\"lib_a\"]\n";
    std::fs::write(ws.join("Cargo.toml"), root).unwrap();

    let mut host = HostModel::new();
    host.set_active_file(Some(ws.join("app").join("src").join("lib.rs")));
    assert_eq!(
        host.workspace_root(),
        Some(ws.join("app")),
        "the member, as before"
    );
    assert_eq!(
        host.cargo_root(),
        Some(ws.clone()),
        "cargo runs at the workspace"
    );

    host.set_active_file(None);
    assert_eq!(host.cargo_root(), None);
    let _ = std::fs::remove_dir_all(&ws);

    let gone = ws.join("app").join("src");
    host.set_active_file(Some(gone.join("form_main.crawform")));
    assert_eq!(host.workspace_root(), Some(gone), "never the form's file");
}
