//! `workspace_root`: the folder of the project the open file belongs to.

use crate::HostModel;

#[test]
fn the_root_is_the_member_of_the_open_file() {
    let ws = std::env::temp_dir().join(format!("crawrad_workspace_root_{}", std::process::id()));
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
    assert_eq!(host.workspace_root(), Some(ws.join("app")));
    let _ = std::fs::remove_dir_all(&ws);

    let gone = ws.join("app").join("src");
    host.set_active_file(Some(gone.join("form_main.crawform")));
    assert_eq!(host.workspace_root(), Some(gone), "never the form's file");
}
