//! What the hint of each icon says.

use crate::toolbar::Command;
use crawrad_actions::{KeymapScheme, Panel};

/// A widget and what its icon is called.
pub type Named = (&'static str, &'static str);

/// The name of a toolbar command, and its shortcut in `scheme`.
pub fn of_command(command: Command, scheme: KeymapScheme) -> Option<String> {
    let action = crawrad_actions::by_id_with_scheme(command.action(), scheme)?;
    let name = action.label.trim_end_matches(['.', '\u{2026}']);
    Some(match action.shortcut {
        Some(keys) => format!("{name} ({keys})"),
        None => name.to_string(),
    })
}

/// The icons of the window itself.
pub const WINDOW: &[Named] = &[
    ("rail_settings", "Settings"),
    ("btn_play_menu", "Other ways to run"),
    ("btn_preview_menu", "Preview in a language"),
    ("btn_min", "Minimize"),
    ("btn_max", "Maximize"),
    ("btn_restore", "Restore"),
    ("btn_close", "Close"),
];

/// The icons on the lines of the Explorer.
pub const EXPLORER_ROW: &[Named] = &[
    ("btn_exp_new_file", "New file"),
    ("btn_exp_new_form", "New form"),
    ("btn_exp_new_folder", "New folder"),
    ("btn_exp_refresh", "Refresh"),
    ("btn_exp_collapse", "Collapse all"),
    ("btn_ws_more", "More"),
];

/// The icons at the top of `panel`.
pub fn of_panel(panel: Panel) -> &'static [Named] {
    match panel {
        Panel::Design => &[
            ("btn_editor_tabs", "Open files"),
            ("btn_editor_ai", "Ask the assistant"),
            ("btn_editor_split", "Split the editor"),
            ("btn_editor_more", "More"),
            ("btn_grid_out", "Smaller grid"),
            ("btn_grid_in", "Larger grid"),
            ("btn_zoom_out", "Zoom out"),
            ("btn_zoom_val", "Zoom 100%"),
            ("btn_zoom_in", "Zoom in"),
            ("btn_zoom_fit", "Zoom to fit"),
        ],
        Panel::Chat => &[
            ("btn_panel_close", "Close this panel"),
            ("btn_ai_new", "New session"),
            ("btn_ai_clear", "Clear the conversation"),
            ("btn_ai_history", "Earlier sessions"),
            ("btn_ai_settings", "Assistant settings"),
            ("btn_ai_attach", "Add context"),
            ("btn_ai_mic", "Dictate"),
        ],
        _ => &[("btn_panel_close", "Close this panel")],
    }
}

#[cfg(test)]
#[path = "test/hints/test.rs"]
mod tests;
