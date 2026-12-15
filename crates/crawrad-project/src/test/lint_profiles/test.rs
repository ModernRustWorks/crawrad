//! Lint profiles (#274): names, summaries, lint identifiers, and group priorities.

use std::collections::HashSet;

use super::*;

#[test]
fn profiles_have_unique_names_valid_summaries_and_lints() {
    let mut seen_names = HashSet::new();
    for profile in PROFILES {
        assert!(!profile.name.is_empty(), "profile name must not be empty");
        assert!(
            seen_names.insert(profile.name),
            "duplicate profile name: {}",
            profile.name
        );
        assert!(
            profile.summary.ends_with('.'),
            "profile `{}` summary must end with `.`: {}",
            profile.name,
            profile.summary
        );
        assert!(
            !profile.lints.is_empty(),
            "profile `{}` must set at least one lint",
            profile.name
        );
        for &(tool, name, _level, priority) in profile.lints {
            assert!(!tool.is_empty(), "tool must not be empty");
            assert!(
                !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
                "lint `{tool}::{name}` must be lowercase ASCII with `_` only"
            );
            if priority < 0 {
                assert_eq!(
                    (tool, name),
                    ("clippy", "pedantic"),
                    "only lint groups may have negative priority, got `{tool}::{name}` with {priority}"
                );
            }
        }
    }
}
