//! **Lint profiles** (#274): named sets of lint levels applied to `[lints]`
//! in one click.
//!
//! A group such as `clippy::pedantic` gets `priority = -1`, because cargo
//! applies lints by priority and a single lint set beside its group must win
//! over it; applying a profile MERGES -- it sets only its own lints and leaves
//! every other lint of the table as the person left it.

use crate::lints::Level;

/// One lint a profile sets: `(tool, name, level, priority)`.
pub type ProfileLint = (&'static str, &'static str, Level, i64);

/// A named set of lint levels.
pub struct Profile {
    /// Shown on the page's button.
    pub name: &'static str,
    /// One sentence: who it is for.
    pub summary: &'static str,
    /// The lints this profile sets.
    pub lints: &'static [ProfileLint],
}

/// The lint profiles offered on the Lints page.
pub const PROFILES: [Profile; 3] = [
    Profile {
        name: "Strict",
        summary: "Everything clippy's pedantic group catches, no unwrap, no unsafe: for code that must not surprise.",
        lints: &[
            ("clippy", "pedantic", Level::Warn, -1),
            ("clippy", "unwrap_used", Level::Deny, 0),
            ("clippy", "expect_used", Level::Warn, 0),
            ("clippy", "panic", Level::Warn, 0),
            ("clippy", "todo", Level::Deny, 0),
            ("clippy", "dbg_macro", Level::Deny, 0),
            ("rust", "unsafe_code", Level::Forbid, 0),
            ("rust", "missing_docs", Level::Warn, 0),
        ],
    },
    Profile {
        name: "Library",
        summary: "What a crate published for others is asked: documented, no unwrap, nothing public by accident.",
        lints: &[
            ("rust", "missing_docs", Level::Warn, 0),
            ("clippy", "missing_errors_doc", Level::Warn, 0),
            ("clippy", "missing_panics_doc", Level::Warn, 0),
            ("clippy", "must_use_candidate", Level::Warn, 0),
            ("rust", "unreachable_pub", Level::Warn, 0),
            ("clippy", "unwrap_used", Level::Warn, 0),
        ],
    },
    Profile {
        name: "Prototype",
        summary: "Quiet while sketching: unused code and unwrap allowed. Switch profile before it ships.",
        lints: &[
            ("rust", "dead_code", Level::Allow, 0),
            ("rust", "unused_variables", Level::Allow, 0),
            ("rust", "unused_imports", Level::Allow, 0),
            ("clippy", "todo", Level::Allow, 0),
            ("clippy", "unwrap_used", Level::Allow, 0),
        ],
    },
];

#[cfg(test)]
#[path = "test/lint_profiles/test.rs"]
mod tests;
