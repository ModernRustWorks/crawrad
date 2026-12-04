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

    let skill_md = crate::manual::generate_server_skill_markdown();
    for candidate in extract_tool_candidates(&skill_md) {
        assert!(
            known_tools.contains(candidate.as_str()),
            "Server SKILL.md mentions '{}', which is not an existing MCP tool",
            candidate
        );
    }
}

#[test]
fn briefing_size_is_locked_at_or_under_3500_characters() {
    let instructions = crate::protocol::server_instructions();
    let char_count = instructions.chars().count();
    let byte_count = instructions.len();
    println!("RENDERED_BRIEFING_CHAR_COUNT: {char_count}");
    println!("RENDERED_BRIEFING_BYTE_COUNT: {byte_count}");

    assert!(
        instructions.len() <= 3500,
        "Briefing length ({byte_count} bytes, {char_count} chars) exceeds the 3,500 character ceiling! \
         MCP clients truncate instructions at ~4 KB. The full catalogue must live in the manual, \
         not in server_instructions()."
    );
}

#[test]
fn briefing_carries_essential_rules_and_manual_path() {
    let instructions = crate::protocol::server_instructions();

    // 1. View rule and recovery
    assert!(
        instructions.contains("wrong-view-code") && instructions.contains("wrong-view-design"),
        "Briefing must explain the view error codes `wrong-view-code` and `wrong-view-design`"
    );
    assert!(
        instructions.contains("ide.run_action")
            && instructions.contains("view.toggle_code")
            && instructions.contains("F12"),
        "Briefing must explain recovery via `ide.run_action` with `id: \"view.toggle_code\"` (F12)"
    );

    // 2. project.run vs run.start distinction
    assert!(
        instructions.contains("project.run") && instructions.contains("run.start"),
        "Briefing must name both `project.run` and `run.start`"
    );
    assert!(
        instructions.contains("generator")
            || instructions.contains("form code")
            || instructions.contains("form definitions"),
        "Briefing must explain that `project.run` generates form code while `run.start` skips it"
    );

    // 3. Proposed edits and diff review
    assert!(
        instructions.contains("PROPOSED") && instructions.contains("review.accept"),
        "Briefing must state that an edit is PROPOSED and needs `review.accept` to land"
    );

    // 4. Pointing at manual with absolute path
    let manual_path = crate::manual::manual_file_path();
    let manual_path_str = manual_path.display().to_string();
    assert!(
        instructions.contains(&manual_path_str),
        "Briefing must contain the resolved absolute path of the manual ('{manual_path_str}')"
    );
}

#[test]
fn briefing_points_at_skills_catalogue_and_stays_under_4kb_ceiling() {
    let instructions = crate::protocol::server_instructions();
    let byte_count = instructions.len();

    assert!(
        byte_count < 4096,
        "server_instructions() is {byte_count} bytes, exceeding the 4 KB (4096-byte) client truncation ceiling!"
    );
    assert!(
        instructions.contains("skills.list") && instructions.contains("skills.read"),
        "server_instructions() must point at `skills.list` and `skills.read` so agents discover the skills catalogue"
    );
    assert!(
        !instructions.contains(".agents/skills") && !instructions.contains(".agents\\skills"),
        "server_instructions() must name the tools, never a hardcoded skill directory path"
    );
}

#[test]
fn briefing_directs_clients_to_call_both_skill_tools_first_with_manual_fallback() {
    let instructions = crate::protocol::server_instructions();
    let lower = instructions.to_ascii_lowercase();

    assert!(
        instructions.len() < 4096,
        "server_instructions() must stay strictly under 4 KB, got {} bytes",
        instructions.len()
    );
    assert!(instructions.contains("skills.list") && instructions.contains("skills.read"));
    assert!(instructions.contains(crate::manual::SERVER_SKILL_NAME));
    assert!(
        lower.contains("first") && lower.contains("fallback"),
        "briefing must instruct clients to call the skill tools first and keep the manual as fallback"
    );
    let skills_pos = instructions
        .find("skills.list")
        .expect("skills.list present");
    let manual_str = crate::manual::manual_file_path().display().to_string();
    let manual_pos = instructions.find(&manual_str).expect("manual path present");
    assert!(
        skills_pos < manual_pos,
        "skill tool guidance must appear before the on-disk manual fallback path"
    );
}

#[test]
fn generated_manual_contains_every_catalogue_tool() {
    let tools = crate::tools::build_tools_list();
    let manual_content = crate::manual::generate_manual_markdown(&tools);

    assert!(
        !manual_content.trim().is_empty(),
        "Generated manual markdown must not be empty"
    );

    for tool in &tools {
        assert!(
            manual_content.contains(&tool.name),
            "Manual must contain tool '{}', but it is missing",
            tool.name
        );
    }

    // Also verify that the written file exists on disk and contains all tools
    let path = crate::manual::ensure_manual_written();
    assert!(
        path.is_file(),
        "Manual file must exist on disk at {}",
        path.display()
    );
    let on_disk = std::fs::read_to_string(&path).expect("read manual file from disk");
    for tool in &tools {
        assert!(
            on_disk.contains(&tool.name),
            "On-disk manual at {} must contain tool '{}', but it is missing",
            path.display(),
            tool.name
        );
    }
}
