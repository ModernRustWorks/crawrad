//! Unit tests for pure document and status bar helpers.

use super::{Counters, StatusBarInputs, active_node_name, status_bar_cells};

#[test]
fn active_node_name_none_is_dash() {
    assert_eq!(active_node_name(None), "—");
}

#[test]
fn status_bar_cells_structure() {
    let cells = status_bar_cells(StatusBarInputs {
        errors: "0".into(),
        warnings: "1".into(),
        lsp_name: "rust-analyzer".into(),
        lsp_progress: "".into(),
        target: "makepad".into(),
        project: "Project: my_app".into(),
        message: "ready".into(),
        counters: Counters {
            selection: "no selection".into(),
            nodes: "5".into(),
            revision: "2".into(),
        },
        zoom_cell: "100%".into(),
        framework: "Makepad",
    });
    assert_eq!(cells.len(), 12);
    assert_eq!(cells[0], "0");
    assert_eq!(cells[1], "1");
    assert_eq!(cells[2], "rust-analyzer");
    assert_eq!(cells[3], "");
    assert_eq!(cells[4], "makepad");
    assert_eq!(cells[5], "Project: my_app");
    assert_eq!(cells[6], "ready");
    assert_eq!(cells[7], "no selection");
    assert_eq!(cells[8], "5 nodes");
    assert_eq!(cells[9], "rev 2");
    assert_eq!(cells[10], "100%");
    assert_eq!(cells[11], "Makepad");
}

#[test]
fn save_all_says_what_was_written_or_every_failure() {
    use crate::document::save_all_status;
    assert_eq!(save_all_status(3, false, &[], true), "Saved 3 file(s)");
    assert_eq!(
        save_all_status(3, true, &[], true),
        "Saved 3 file(s) and the form"
    );
    assert_eq!(
        save_all_status(0, true, &[], false),
        "The form could not be saved"
    );
    let failed = ["a.rs: denied".to_string(), "b.rs: gone".to_string()];
    assert_eq!(
        save_all_status(1, true, &failed, true),
        "Save failed: a.rs: denied; b.rs: gone"
    );
}

/// A new file may live in a folder that does not exist yet (#411).
#[test]
fn a_save_creates_the_folders_the_file_goes_in() {
    use crate::document::write_creating_folders;
    let root = std::env::temp_dir().join(format!("crawrad-save-folders-{}", std::process::id()));
    let file = root
        .join("avs-media")
        .join("src")
        .join("test")
        .join("audio")
        .join("test.rs");
    write_creating_folders(&file, b"fn t() {}").unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "fn t() {}");
    // Over a file that is there, it just writes.
    write_creating_folders(&file, b"fn u() {}").unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "fn u() {}");
    std::fs::remove_dir_all(&root).unwrap();
}
