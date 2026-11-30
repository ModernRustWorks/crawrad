//! Description contract tests: ensuring every tool name mentioned inside any tool description exists.

use std::collections::HashSet;

/// Determines whether a token is shaped like an MCP tool name (`word.word`).
///
/// Filters out common false positives such as file names (`Cargo.toml`), crate/web domains
/// (`docs.rs`), abbreviations (`e.g.`), file extensions, or nested JSON field paths.
pub fn is_tool_candidate(token: &str) -> bool {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 2 {
        return false;
    }
    let (prefix, suffix) = (parts[0], parts[1]);

    if prefix.is_empty() || suffix.is_empty() {
        return false;
    }

    // Ignore file extensions
    if matches!(
        suffix,
        "toml" | "json" | "rs" | "crawform" | "txt" | "md" | "png" | "lock"
    ) {
        return false;
    }

    // Ignore domain names / abbreviations / special tokens
    if prefix == "e" && suffix == "g" {
        return false;
    }
    if suffix == "rs" || prefix == "docs" {
        return false;
    }

    // Must be valid lowercase identifier characters: [a-z][a-z0-9_]*
    let valid_ident = |s: &str| {
        s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            && s.starts_with(|c: char| c.is_ascii_lowercase())
    };

    valid_ident(prefix) && valid_ident(suffix)
}

/// Scans text for candidate tool references formatted like `word.word`.
///
/// Ignores action IDs passed as parameters (e.g., `id: "view.toggle_code"`).
pub fn extract_tool_candidates(text: &str) -> Vec<String> {
    let mut candidates = Vec::new();
    let words: Vec<&str> = text.split_whitespace().collect();

    for (i, &word) in words.iter().enumerate() {
        // If this token is an action ID argument passed via `id: "..."`, ignore it
        if i > 0 && (words[i - 1] == "id:" || words[i - 1].ends_with("id:")) {
            continue;
        }

        let trimmed = word.trim_matches(|c: char| {
            c == '\''
                || c == '"'
                || c == '`'
                || c == '('
                || c == ')'
                || c == '['
                || c == ']'
                || c == '{'
                || c == '}'
                || c == '<'
                || c == '>'
                || c == ','
                || c == ';'
                || c == ':'
                || c == '.'
        });

        if trimmed.starts_with("id:")
            || trimmed.contains('/')
            || trimmed.contains('\\')
            || trimmed.contains('*')
        {
            continue;
        }

        if is_tool_candidate(trimmed) {
            candidates.push(trimmed.to_string());
        }
    }
    candidates
}

#[test]
fn every_tool_name_mentioned_in_descriptions_exists() {
    let tools = crate::tools::build_tools_list();
    let known_tools: HashSet<_> = tools.iter().map(|t| t.name.as_str()).collect();

    for tool in &tools {
        let candidates = extract_tool_candidates(&tool.description);
        for candidate in candidates {
            assert!(
                known_tools.contains(candidate.as_str()),
                "Tool '{}' mentions '{}' in its description, which is not an existing MCP tool",
                tool.name,
                candidate
            );
        }
    }

    let init = crate::protocol::initialize_result();
    let instructions = init["instructions"]
        .as_str()
        .expect("instructions field is string");
    for candidate in extract_tool_candidates(instructions) {
        assert!(
            known_tools.contains(candidate.as_str()),
            "Instructions mention '{}', which is not an existing MCP tool",
            candidate
        );
    }
}

#[test]
fn briefing_is_generated_and_covers_every_catalogue_tool() {
    let init = crate::protocol::initialize_result();
    let instructions = init["instructions"]
        .as_str()
        .expect("instructions field is string");

    assert!(
        !instructions.trim().is_empty(),
        "initialize instructions must not be empty"
    );

    let tools = crate::tools::build_tools_list();
    let known_tools: HashSet<_> = tools.iter().map(|t| t.name.as_str()).collect();

    let count_str = format!("{} tools", tools.len());
    assert!(
        instructions.contains(&count_str),
        "instructions must contain dynamic tool count '{}', but got: '{}'",
        count_str,
        instructions
    );

    // Every tool in build_tools_list() must appear in the briefing
    for tool in &tools {
        assert!(
            instructions.contains(&tool.name),
            "Briefing in instructions must contain tool '{}', but it is missing from instructions:\n{}",
            tool.name,
            instructions
        );
    }

    let candidates = extract_tool_candidates(instructions);
    assert!(!candidates.is_empty(), "instructions should mention tools");

    for candidate in candidates {
        assert!(
            known_tools.contains(candidate.as_str()),
            "Instructions mention '{}', which is not an existing MCP tool",
            candidate
        );
    }
}

#[test]
fn measure_rendered_briefing_size() {
    let init = crate::protocol::initialize_result();
    let instructions = init["instructions"]
        .as_str()
        .expect("instructions field is string");
    let char_count = instructions.chars().count();
    let byte_count = instructions.len();
    println!("RENDERED_BRIEFING_CHAR_COUNT: {char_count}");
    println!("RENDERED_BRIEFING_BYTE_COUNT: {byte_count}");
}
