//! Every widget in this crate must answer `disabled` truthfully AND act on it.
//!
//! Makepad's `Widget::set_disabled` is an empty body and `Widget::disabled` a
//! bare `false` (`makepad-widgets-1.0.0/src/widget.rs:138` and `:141`), so a
//! widget that does not override the pair ACCEPTS every call and discards it,
//! with no error anywhere. That is how `visible` shipped broken on eleven
//! components, and `disabled` was in the same state: 26 widgets, zero
//! overrides.
//!
//! So requiring the methods to EXIST proves nothing -- the defaults exist.
//! These tests require the BEHAVIOUR: the pair plugged in, and input actually
//! refused.

use std::path::{Path, PathBuf};

use crate::visibility_guard_test::{
    collect_source_files, find_widget_names, strip_comments_and_strings,
};

fn widget_sources() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_source_files(&dir, &mut files);
    files
}

/// The `impl Widget for <name>` block, with comments and strings stripped.
fn widget_impl_block(stripped: &str, widget_name: &str) -> Option<String> {
    let needle = format!("impl Widget for {widget_name}");
    let impl_pos = stripped.find(&needle)?;
    let after = &stripped[impl_pos + needle.len()..];
    let brace = after.find('{')?;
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
    None
}

/// True when `fn handle_event(..) { }` has nothing in it -- the widget listens
/// to no event, so there is nothing to refuse.
fn handler_body_is_empty(handler: &str) -> bool {
    let Some(open) = handler.find('{') else {
        return false;
    };
    let mut depth = 0usize;
    for (i, c) in handler[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return handler[open + 1..open + i].trim().is_empty();
                }
            }
            _ => {}
        }
    }
    false
}

#[test]
fn every_widget_plugs_in_the_disabled_pair() {
    let mut missing = Vec::new();
    for file in widget_sources() {
        let content = std::fs::read_to_string(&file)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", file.display()));
        let stripped = strip_comments_and_strings(&content);
        for name in find_widget_names(&stripped) {
            let Some(block) = widget_impl_block(&stripped, &name) else {
                continue;
            };
            // Either the shared macro, or a hand-written pair that stores the
            // state. A bare `fn disabled` returning a literal does not count.
            // Two shapes are correct. Most widgets store a `disabled` field;
            // the palette widgets (`chips`, `breadcrumb`, `multi_select`,
            // `pagination`, `check_list`) already carry their own `enabled`
            // and plug the pair in over it, inverted. A second field there
            // would be two truths about one state. A hand-written pair is
            // accepted too, as long as it reads a field: a bare `fn disabled`
            // returning a literal is what the Makepad default already does.
            let plugged = block.contains("crawrad_disabled!(")
                || (block.contains("fn set_disabled")
                    && (block.contains("self.disabled") || block.contains("self.enabled")));
            if !plugged {
                missing.push(format!("{} ({})", name, file.display()));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "these widgets never override the disabled pair, so Makepad's empty default \
         accepts and discards every call -- the IDE sets them disabled and nothing happens:\n  {}",
        missing.join("\n  ")
    );
}

#[test]
fn every_widget_refuses_input_while_disabled() {
    let mut missing = Vec::new();
    for file in widget_sources() {
        let content = std::fs::read_to_string(&file)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", file.display()));
        let stripped = strip_comments_and_strings(&content);
        for name in find_widget_names(&stripped) {
            let Some(block) = widget_impl_block(&stripped, &name) else {
                continue;
            };
            let Some(handler_at) = block.find("fn handle_event") else {
                continue;
            };
            let handler = &block[handler_at..];
            // A widget whose handler is empty takes no input at all, so it
            // already refuses everything; asking it for a guard would add a
            // `return` as the only statement, which clippy rejects outright.
            // `paint` and `scheme_preview` are display surfaces of that kind.
            if handler_body_is_empty(handler) {
                continue;
            }
            // The guard must come early: a disabled control that still routes
            // the event to its children is not disabled, it is only dimmed.
            let guard_at = handler
                .find("if self.disabled")
                .or_else(|| handler.find("!self.enabled"));
            let refuses = guard_at.is_some_and(|at| at < 400);
            if !refuses {
                missing.push(format!("{} ({})", name, file.display()));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "these widgets keep taking clicks and keystrokes while disabled -- a control \
         the user cannot see is off is worse than one that was never disabled:\n  {}",
        missing.join("\n  ")
    );
}
