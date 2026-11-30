//! **The guard test that keeps widget visibility intact.**
//!
//! Makepad widgets have a default no-op for `set_visible` in `WidgetNode`.
//! Every widget in `crawrad-runtime-makepad` that implements `Widget` must honour
//! visibility by overriding `set_visible` and `is_visible`, and must honour that
//! visibility flag in `draw_walk` with an early return before rendering.
//!
//! # What this guard CAN catch:
//! - Widgets implementing `Widget` that fail to override `set_visible` or `is_visible`.
//! - Trivial or empty `set_visible` overrides (e.g. `{}` or bodies containing only comments).
//! - `set_visible` overrides that do not assign or propagate the visibility flag.
//! - `draw_walk` implementations that omit an early return governed by the visibility flag.
//! - Disguised comments (all comments and string literals are stripped prior to lexical analysis).
//! - Early return guards deleted by regression or mistake (e.g. deleting `if !self.visible { return; }`).
//!
//! # What this guard CANNOT catch (honest limitations):
//! - Dynamic runtime dataflow corruption (e.g. whether `self.visible` is overwritten by another
//!   thread or function immediately prior to `draw_walk`).
//! - Exotic control flow abstractions (e.g. hiding the return inside a foreign macro or
//!   unconventional function pointer that does not produce an AST/token-level `if` early return).
//! - Flawed boolean logic (e.g. inverted conditions like `if self.visible { return; }` that
//!   compile and have an early return but invert the intended visual outcome).

use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn collect_source_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let is_test = p
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|name| name == "test");
            if !is_test {
                collect_source_files(&p, out);
            }
        } else if p.is_file() && p.extension().is_some_and(|ext| ext == "rs") {
            out.push(p);
        }
    }
}

/// Strips comments (`//...` and `/*...*/`) and string/char literals from Rust source.
/// Preserves whitespace and newlines so line structures and token separations remain intact.
pub(crate) fn strip_comments_and_strings(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let chars: Vec<char> = src.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        // Line comment
        if i + 1 < len && chars[i] == '/' && chars[i + 1] == '/' {
            i += 2;
            while i < len && chars[i] != '\n' {
                i += 1;
            }
            if i < len {
                out.push('\n');
                i += 1;
            }
        }
        // Block comment (handles nesting)
        else if i + 1 < len && chars[i] == '/' && chars[i + 1] == '*' {
            i += 2;
            let mut depth = 1;
            while i < len && depth > 0 {
                if i + 1 < len && chars[i] == '/' && chars[i + 1] == '*' {
                    depth += 1;
                    i += 2;
                } else if i + 1 < len && chars[i] == '*' && chars[i + 1] == '/' {
                    depth -= 1;
                    i += 2;
                } else {
                    if chars[i] == '\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
            }
        }
        // Raw string literal r#"...#"
        else if chars[i] == 'r' && (i + 1 < len && (chars[i + 1] == '"' || chars[i + 1] == '#')) {
            let mut hashes = 0;
            let mut j = i + 1;
            while j < len && chars[j] == '#' {
                hashes += 1;
                j += 1;
            }
            if j < len && chars[j] == '"' {
                i = j + 1;
                'raw_search: while i < len {
                    if chars[i] == '"' {
                        let mut match_hashes = 0;
                        while i + 1 + match_hashes < len
                            && chars[i + 1 + match_hashes] == '#'
                            && match_hashes < hashes
                        {
                            match_hashes += 1;
                        }
                        if match_hashes == hashes {
                            i += 1 + hashes;
                            break 'raw_search;
                        }
                    }
                    i += 1;
                }
                out.push_str("\"\"");
            } else {
                out.push(chars[i]);
                i += 1;
            }
        }
        // Normal string literal "..."
        else if chars[i] == '"' {
            i += 1;
            while i < len {
                if chars[i] == '\\' {
                    i += 2;
                } else if chars[i] == '"' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            out.push_str("\"\"");
        }
        // Char literal '...'
        else if chars[i] == '\'' {
            if i + 2 < len && chars[i + 2] == '\'' && chars[i + 1] != '\\' {
                i += 3;
                out.push_str("''");
            } else if i + 3 < len && chars[i + 1] == '\\' && chars[i + 3] == '\'' {
                i += 4;
                out.push_str("''");
            } else {
                out.push(chars[i]);
                i += 1;
            }
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

pub(crate) fn find_widget_names(stripped_content: &str) -> Vec<String> {
    let mut widgets = Vec::new();
    for line in stripped_content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("impl Widget for ") {
            let name = rest
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_end_matches('{');
            if !name.is_empty() {
                widgets.push(name.to_string());
            }
        }
    }
    widgets
}

fn extract_brace_block(s: &str) -> Option<&str> {
    let mut depth = 0;
    let mut start = None;
    for (i, c) in s.char_indices() {
        if c == '{' {
            if depth == 0 {
                start = Some(i);
            }
            depth += 1;
        } else if c == '}' {
            depth -= 1;
            if depth == 0
                && let Some(s_idx) = start
            {
                return Some(&s[s_idx..=i]);
            }
        }
    }
    None
}

/// Checks that a method override exists and has a non-empty body that references the given identifier.
fn has_method_override(stripped: &str, widget_name: &str, method_name: &str) -> bool {
    let ref_name = format!("{widget_name}Ref");
    let targets = [&ref_name, widget_name];
    let method_signature = format!("fn {method_name}");

    for target in targets {
        let needle = format!("impl {target}");
        let mut search_from = 0;
        while let Some(pos) = stripped[search_from..].find(&needle) {
            let abs_pos = search_from + pos;
            let after_target = &stripped[abs_pos + needle.len()..];
            if after_target.starts_with(char::is_alphanumeric) || after_target.starts_with('_') {
                search_from = abs_pos + needle.len();
                continue;
            }
            if let Some(brace_offset) = after_target.find('{') {
                let block_start = abs_pos + needle.len() + brace_offset;
                if let Some(block) = extract_brace_block(&stripped[block_start..])
                    && let Some(fn_pos) = block.find(&method_signature)
                {
                    let after_fn = &block[fn_pos + method_signature.len()..];
                    if let Some(body_brace) = after_fn.find('{')
                        && let Some(body) = extract_brace_block(&after_fn[body_brace..])
                    {
                        let inner_body =
                            body.trim_matches(|c| c == '{' || c == '}' || char::is_whitespace(c));
                        // Method cannot be empty and must read/store visibility
                        if !inner_body.is_empty() && inner_body.contains("visible") {
                            return true;
                        }
                    }
                }
            }
            search_from = abs_pos + needle.len();
        }
    }
    false
}

/// Verifies that `draw_walk` inside `impl Widget for <widget_name>` contains an early return
/// governed by the visibility flag (e.g. `if !self.visible { return DrawStep::done(); }`).
fn draw_walk_honours_visibility(stripped: &str, widget_name: &str) -> bool {
    let needle = format!("impl Widget for {widget_name}");
    let Some(impl_pos) = stripped.find(&needle) else {
        return false;
    };
    let after_impl = &stripped[impl_pos + needle.len()..];
    let Some(brace_offset) = after_impl.find('{') else {
        return false;
    };
    let Some(impl_block) = extract_brace_block(&after_impl[brace_offset..]) else {
        return false;
    };

    let Some(draw_walk_pos) = impl_block.find("fn draw_walk") else {
        return false;
    };
    let after_draw_walk = &impl_block[draw_walk_pos..];
    let Some(fn_brace_offset) = after_draw_walk.find('{') else {
        return false;
    };
    let Some(draw_walk_body) = extract_brace_block(&after_draw_walk[fn_brace_offset..]) else {
        return false;
    };

    // Scan for conditional statements checking visibility with an early return
    let mut search_idx = 0;
    while let Some(if_offset) = draw_walk_body[search_idx..].find("if ") {
        let abs_if = search_idx + if_offset;
        let after_if = &draw_walk_body[abs_if + 3..];
        if let Some(cond_brace) = after_if.find('{') {
            let cond = &after_if[..cond_brace];
            if let Some(if_body) = extract_brace_block(&after_if[cond_brace..]) {
                let checks_invisibility = cond.contains("visible")
                    && (cond.contains('!')
                        || cond.contains("== false")
                        || cond.contains("!= true"));
                let has_early_return = if_body.contains("return");

                if checks_invisibility && has_early_return {
                    return true;
                }
            }
        }
        search_idx = abs_if + 3;
    }

    false
}

#[test]
fn every_widget_overrides_set_visible() {
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_source_files(&src_dir, &mut files);

    let mut missing_set_visible = Vec::new();
    let mut total_widgets = 0;

    for file in &files {
        let raw_content = fs::read_to_string(file)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", file.display()));
        let stripped = strip_comments_and_strings(&raw_content);
        let widgets = find_widget_names(&stripped);

        for widget in widgets {
            total_widgets += 1;
            if !has_method_override(&stripped, &widget, "set_visible") {
                let rel_path = file.strip_prefix(&src_dir).unwrap_or(file);
                missing_set_visible.push(format!("  - {} ({})", widget, rel_path.display()));
            }
        }
    }

    assert!(
        total_widgets > 0,
        "No widgets found in {}! Source scanner may be misconfigured.",
        src_dir.display()
    );

    assert!(
        missing_set_visible.is_empty(),
        "\n\n[VISIBILITY GUARD] The following widgets implement Widget but do not properly override set_visible:\n{}\n\n\
         In makepad-widgets, the default WidgetNode::set_visible is a silent no-op.\n\
         Every widget must override set_visible with a non-empty body that sets or delegates visibility.\n",
        missing_set_visible.join("\n")
    );
}

#[test]
fn every_widget_overrides_is_visible() {
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_source_files(&src_dir, &mut files);

    let mut missing_is_visible = Vec::new();
    let mut total_widgets = 0;

    for file in &files {
        let raw_content = fs::read_to_string(file)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", file.display()));
        let stripped = strip_comments_and_strings(&raw_content);
        let widgets = find_widget_names(&stripped);

        for widget in widgets {
            total_widgets += 1;
            if !has_method_override(&stripped, &widget, "is_visible") {
                let rel_path = file.strip_prefix(&src_dir).unwrap_or(file);
                missing_is_visible.push(format!("  - {} ({})", widget, rel_path.display()));
            }
        }
    }

    assert!(
        total_widgets > 0,
        "No widgets found in {}! Source scanner may be misconfigured.",
        src_dir.display()
    );

    assert!(
        missing_is_visible.is_empty(),
        "\n\n[VISIBILITY GUARD] The following widgets implement Widget but do not properly override is_visible:\n{}\n\n\
         Every widget must provide is_visible with a non-empty body querying the visibility flag.\n",
        missing_is_visible.join("\n")
    );
}

#[test]
fn every_widget_draw_walk_honours_visibility() {
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_source_files(&src_dir, &mut files);

    let mut missing_draw_guard = Vec::new();
    let mut total_widgets = 0;

    for file in &files {
        let raw_content = fs::read_to_string(file)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", file.display()));
        let stripped = strip_comments_and_strings(&raw_content);
        let widgets = find_widget_names(&stripped);

        for widget in widgets {
            total_widgets += 1;
            if !draw_walk_honours_visibility(&stripped, &widget) {
                let rel_path = file.strip_prefix(&src_dir).unwrap_or(file);
                missing_draw_guard.push(format!("  - {} ({})", widget, rel_path.display()));
            }
        }
    }

    assert!(
        total_widgets > 0,
        "No widgets found in {}! Source scanner may be misconfigured.",
        src_dir.display()
    );

    assert!(
        missing_draw_guard.is_empty(),
        "\n\n[VISIBILITY GUARD] The following widgets implement Widget but do not guard draw_walk with an early return on visibility:\n{}\n\n\
         Every widget's draw_walk must contain an early return governed by the visibility flag.\n",
        missing_draw_guard.join("\n")
    );
}
