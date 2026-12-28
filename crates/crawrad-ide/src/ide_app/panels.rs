//! The dock panels, in DSL: one submodule under `panels/` for each kind.

use makepad_widgets::*;

#[path = "panels/chat.rs"]
pub mod chat;
#[path = "panels/design.rs"]
pub mod design;
#[path = "panels/side_panels.rs"]
pub mod side_panels;
#[path = "panels/terminal.rs"]
pub mod terminal;

pub fn live_design(cx: &mut Cx) {
    side_panels::live_design(cx);
    design::live_design(cx);
    chat::live_design(cx);
    terminal::live_design(cx);
}
