use crate::components::base::{ICON_SIZE, non_visual_props};
use crate::{ComponentDesc, Props, component};

/// `FolderDialog`: asks the person for a folder, with the system's own window.
pub fn folder_dialog() -> ComponentDesc {
    component!(
        "FolderDialog",
        display: "FolderDialog",
        base_name: "folder_dialog",
        palette: "Dialogs",
        prefix: "dlg_folder",
        size: (ICON_SIZE.0, ICON_SIZE.1),
        platforms: [Desktop],
        platform_reasons: [
            (Mobile, "a phone app has no native folder dialog"),
            (Web, "a web page has no native folder dialog"),
        ],
        visual: false,
        base: non_visual_props(),
        props: [
            Props::title("Select a folder"),
            Props::initial_dir(""),
            Props::folder(""),
        ],
    )
}
