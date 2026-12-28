//! The **Makepad** shell theme — the single place deciding its appearance.
//!
//! This file is the entry point for the Makepad theme, partitioned into thematic
//! submodules under `theme/` according to ADR 0043 to respect the strict ceiling of
//! 1,500 lines per file.
//!
//! # Submodules
//!
//! - `tokens`: Palette colors, spacing metrics, typography, and icons.
//! - `widgets`: Visual primitives, buttons, labels, status bars, and menus.
//! - `class_icons`: Makepad shader drawing component icons (Toolbox/Structure).
//! - `workspace`: Rows with icons, tabs, text inputs, scrollbars, and chat cards.
//! - `inspector_widgets`: Object Inspector property rows and editors, pad, and alignment.
//! - `dialog_templates`: Modal dialog templates and tokens, ImageList, Options, and New Project.
//! - `explorer_dock`: Explorer rows, status badges, Package Manager, and Dock.

use makepad_widgets::*;

#[path = "theme/class_icons.rs"]
pub mod class_icons;
#[path = "theme/dialog_templates.rs"]
pub mod dialog_templates;
#[path = "theme/explorer_dock.rs"]
pub mod explorer_dock;
#[path = "theme/inspector_widgets.rs"]
pub mod inspector_widgets;
#[path = "theme/tokens.rs"]
pub mod tokens;
#[path = "theme/widgets.rs"]
pub mod widgets;
#[path = "theme/workspace.rs"]
pub mod workspace;

pub fn live_design(cx: &mut Cx) {
    tokens::live_design(cx);
    widgets::live_design(cx);
    class_icons::live_design(cx);
    workspace::live_design(cx);
    inspector_widgets::live_design(cx);
    dialog_templates::live_design(cx);
    explorer_dock::live_design(cx);
}

pub use crawrad_runtime_makepad::rgba_to_vec4;
