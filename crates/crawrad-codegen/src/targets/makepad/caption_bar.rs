//! The title bar of a generated window, the same for a form and for a game.
//!
//! Makepad draws the bar itself and starts it with its own name, a label
//! pushed 100 px to the right and buttons that never show the restore glyph
//! nor a red Close. What a program needs to look like the others is here.

/// The bar in the DSL of a window, with `title` already a quoted literal.
pub fn dsl(title: &str) -> String {
    format!(
        "caption_bar = {{ caption_label = {{ label = {{ text: {title}, margin: {{left: 0}} }} }}, windows_buttons = {{ max = <CrawradCaptionMax> {{}}, close = <CrawradCaptionClose> {{}} }} }},"
    )
}

/// In `handle_event`: at the start, `call` of the runtime's `caption` opens the
/// window for a content of `width` by `height`, with a bar or without one.
pub fn opening_rs(call: &str, width: f32, height: f32) -> String {
    format!(
        "        if let Event::Startup = event {{\n\
         \x20           crawrad_runtime_makepad::caption::{call}(cx, &self.ui, dvec2({width:.1}, {height:.1}));\n\
         \x20       }}\n"
    )
}

/// In `handle_event`: the maximize button follows the window, which stays
/// within the work area when it is maximized.
pub const FOLLOW_WINDOW_RS: &str = "        crawrad_runtime_makepad::window::keep_off_taskbar();\n\
     \x20       if let Event::WindowGeomChange(e) = event {\n\
     \x20           crawrad_runtime_makepad::caption::show_maximized(cx, &self.ui, e.new_geom.is_fullscreen);\n\
     \x20       }\n";
