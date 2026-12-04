//! A form control's `read_only` must never reach `draw_walk`.
//!
//! #74 settled the distinction and #125 exists because two Makepad components
//! broke it: `readonly` refuses the edit WITHOUT changing appearance, while
//! `enabled` is what greys out and blocks selection. Someone browsing a record
//! is READING it, and must still be able to select and copy. Slint's upstream
//! primitive documents the same split independently
//! (`builtin_elements.rs:2474-2480`), so this is not a house preference.
//!
//! The assertion is INVERTED on purpose: the body of `draw_walk` must not
//! contain the identifier AT ALL. That is stronger than checking colours,
//! because read-only cannot be honoured by greying without the word appearing
//! there -- it closes the door structurally instead of by effect.
//!
//! #125 asserted exactly that, for the `ComboBox` alone, which left the other
//! read-only classes open to the same regression. This is #134.
//!
//! ## Why the set is DERIVED, and not a list of file names
//!
//! `canvas.rs` mentions `read_only` SEVEN times inside its own `draw_walk`, and
//! it is CORRECT there: the designer canvas's read-only means preview mode,
//! where it must stop drawing rulers and adornments. That is a homonym, not a
//! control's `ReadOnly` property -- and a naive "no file may mention it" guard
//! would send someone to "fix" the designer canvas.
//!
//! The honest discriminator is the setter's SHAPE. A form control's takes `cx`,
//! because codegen pushes the state into the widget tree:
//!
//! ```ignore
//! pub fn set_read_only(&self, cx: &mut Cx, read_only: bool)
//! ```
//!
//! while the canvas's is a plain field setter (`&mut self`, no `cx`). To be
//! driven by codegen a widget MUST have the first shape, so a new custom form
//! widget falls under this guard by existing. A hand-kept list of component
//! names is what #40 proved lies.

use std::path::{Path, PathBuf};

use crate::visibility_guard_test::{collect_source_files, strip_comments_and_strings};

/// The shape only a codegen-driven form control has.
const FORM_CONTROL_SETTER: &str = "pub fn set_read_only(&self, cx: &mut Cx, read_only: bool)";

fn widget_sources() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_source_files(&dir, &mut files);
    files
}

/// True when this source exposes a form control's read-only setter.
fn is_form_control(stripped: &str) -> bool {
    stripped.contains(FORM_CONTROL_SETTER)
}

/// The body of `fn draw_walk`, braces balanced, or `None` when there is none.
///
/// Panics when a `draw_walk` is found whose braces do not balance: a silent
/// `None` there would weaken the guard to nothing without saying so.
fn draw_walk_body(stripped: &str) -> Option<String> {
    let start = stripped.find("fn draw_walk(")?;
    let after = &stripped[start..];
    let brace = after
        .find('{')
        .expect("a `fn draw_walk(` with no opening brace");
    let mut depth = 0usize;
    for (i, c) in after[brace..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(after[brace..brace + i + 1].to_string());
                }
            }
            _ => {}
        }
    }
    panic!("`fn draw_walk(` body never closes; the guard cannot judge it");
}

#[test]
fn no_form_control_changes_appearance_for_read_only_in_draw_walk() {
    let mut checked: Vec<String> = Vec::new();
    let mut violations: Vec<String> = Vec::new();

    for path in widget_sources() {
        let src = std::fs::read_to_string(&path).expect("read a crate source");
        let stripped = strip_comments_and_strings(&src);
        if !is_form_control(&stripped) {
            continue;
        }
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        // A form control with no `draw_walk` of its own paints through a
        // makepad built-in; there is nothing here to judge. The codegen-level
        // guard covers its refusal
        // (`every_makepad_readonly_class_refuses_input_without_conflating_with_enabled`).
        // Nothing runs after the inner block, so the chain is safe (#103).
        if let Some(body) = draw_walk_body(&stripped)
            && body.contains("read_only")
        {
            violations.push(name.clone());
        }
        checked.push(name);
    }

    // A rename of the setter would leave this guard scanning nothing and
    // passing for that reason alone. Refuse to be vacuous.
    assert!(
        checked.len() >= 2,
        "the guard found only {} form control(s) ({checked:?}) via `{FORM_CONTROL_SETTER}` -- \
         the setter was probably renamed, which makes this guard vacuous rather than green",
        checked.len()
    );

    assert!(
        violations.is_empty(),
        "`draw_walk` must never change appearance for `read_only` (#74/#125/#134), \
         but it is mentioned in: {violations:?}. `readonly` refuses the edit; \
         `enabled` is what greys out. Refuse the input at the action seam instead."
    );
}

#[test]
fn the_guard_bites_on_a_draw_walk_that_dims_for_read_only() {
    // A form control (setter takes `cx`) that dims in `draw_walk`: the exact
    // regression #125 fixed. The detector must see it, or the test above is
    // decoration.
    let offender = format!(
        "{FORM_CONTROL_SETTER} {{ self.read_only = read_only; }}\n\
         fn draw_walk(&mut self, cx: &mut Cx2d) -> DrawStep {{\n\
         \x20   if self.read_only {{ self.draw_bg.opacity = 0.5; }}\n\
         }}\n"
    );
    assert!(
        is_form_control(&offender),
        "the detector must see a form control"
    );
    let body = draw_walk_body(&offender).expect("the detector must find draw_walk");
    assert!(
        body.contains("read_only"),
        "the detector must flag a draw_walk that reads read_only"
    );

    // And the canvas's shape must NOT be picked up: a plain field setter.
    let canvas_like = "pub fn set_read_only(&mut self, read_only: bool) { self.read_only = read_only; }\n\
         fn draw_walk(&mut self, cx: &mut Cx2d) -> DrawStep { if self.read_only { } }\n";
    assert!(
        !is_form_control(canvas_like),
        "a plain field setter is the designer canvas, not a form control"
    );
}
