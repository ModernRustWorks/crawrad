//! **The guard test that keeps widget visibility intact.**
//!
//! Makepad widgets have a default no-op for `set_visible` in `WidgetNode`.
//! Every widget in `crawrad-runtime-makepad` that implements `Widget` must honour
//! visibility by overriding `set_visible` and `is_visible`.
//!
//! This test scans the crate's own `.rs` sources, finds every `impl Widget for`
//! block, and fails naming any widget that does not override `set_visible`.

use std::fs;
use std::path::{Path, PathBuf};

fn collect_source_files(dir: &Path, out: &mut Vec<PathBuf>) {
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

fn find_widget_names(content: &str) -> Vec<String> {
    let mut widgets = Vec::new();
    for line in content.lines() {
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

fn extract_brace_block(s: &str) -> &str {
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
            if depth == 0 {
                if let Some(s_idx) = start {
                    return &s[s_idx..=i];
                }
            }
        }
    }
    s
}

fn has_method_override(content: &str, widget_name: &str, method_name: &str) -> bool {
    let ref_name = format!("{widget_name}Ref");
    let targets = [&ref_name, widget_name];
    let method_signature = format!("fn {method_name}");

    for target in targets {
        let needle = format!("impl {target}");
        let mut search_from = 0;
        while let Some(pos) = content[search_from..].find(&needle) {
            let abs_pos = search_from + pos;
            let after_target = &content[abs_pos + needle.len()..];
            if after_target.starts_with(char::is_alphanumeric) || after_target.starts_with('_') {
                search_from = abs_pos + needle.len();
                continue;
            }
            if let Some(brace_offset) = after_target.find('{') {
                let block_start = abs_pos + needle.len() + brace_offset;
                let block = extract_brace_block(&content[block_start..]);
                if block.contains(&method_signature) {
                    return true;
                }
            }
            search_from = abs_pos + needle.len();
        }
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
        let content = fs::read_to_string(file)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", file.display()));
        let widgets = find_widget_names(&content);

        for widget in widgets {
            total_widgets += 1;
            if !has_method_override(&content, &widget, "set_visible") {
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
        "\n\n[VISIBILITY GUARD] The following widgets implement Widget but do not override set_visible:\n{}\n\n\
         In makepad-widgets, the default WidgetNode::set_visible is a silent no-op.\n\
         Every widget must override set_visible (typically in its Ref type).\n",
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
        let content = fs::read_to_string(file)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", file.display()));
        let widgets = find_widget_names(&content);

        for widget in widgets {
            total_widgets += 1;
            if !has_method_override(&content, &widget, "is_visible") {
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
        "\n\n[VISIBILITY GUARD] The following widgets implement Widget but do not override is_visible:\n{}\n\n\
         Every widget must provide is_visible (typically in its Ref type).\n",
        missing_is_visible.join("\n")
    );
}
