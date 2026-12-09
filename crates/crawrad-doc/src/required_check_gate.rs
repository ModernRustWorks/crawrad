//! The one required check must DEMAND success, never list what is wrong.
//!
//! On 08/12/2026 a CI run came back with `"unix": {"result": "abandoned"}`
//! after GitHub lost the macOS runner. The `ci ok` job decided greenness by
//! naming the bad states — `failure` and `cancelled` — and `abandoned` is in
//! neither list, so the ONE gate guarding `main` went green on a commit that
//! Linux and macOS had never reported on. The run itself showed `failure`;
//! the required check showed success. Only the required check decides a
//! merge.
//!
//! A gate that lists what is wrong can only ever know the states someone
//! thought of. This gate makes sure the required check asks for the state it
//! wants instead.

use std::path::{Path, PathBuf};

/// The repository root, from `crawrad-doc`.
///
/// Same reasoning as `target_command_gate`: reading file text creates no link
/// in the dependency graph, and this is the lowest crate that already had a
/// reason to read other sources.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The workflow that holds the required check.
fn ci_workflow() -> PathBuf {
    repo_root().join(".github/workflows/ci.yml")
}

/// The shapes that decide a verdict by naming the bad states.
///
/// Each one is a thing that was actually written here, or is the obvious next
/// way to write it. They are refused in the required check — a job that is
/// allowed to fail may say what it likes.
const BLAMING_SHAPES: &[&str] = &[
    "contains(needs.*.result, 'failure')",
    "contains(needs.*.result, 'cancelled')",
    "!= 'failure'",
    "!= \"failure\"",
];

/// The text of the `ok` job, from its name to the next job at the same depth.
fn required_check_block(workflow: &str) -> Option<&str> {
    let at = workflow.find("\n  ok:\n")?;
    let rest = &workflow[at + 1..];
    // The next line that starts a sibling job: two spaces, a name, a colon.
    let end = rest
        .char_indices()
        .skip(1)
        .filter(|(i, c)| *c == '\n' && rest[i + 1..].starts_with("  ") && !rest[i + 3..].is_empty())
        .find(|(i, _)| {
            let line = rest[i + 1..].lines().next().unwrap_or_default();
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':')
        })
        .map(|(i, _)| i);
    Some(end.map_or(rest, |e| &rest[..e]))
}

/// Whether the workflow lets a run on `main` be cancelled by the next one.
///
/// A cancelled run is a FAILED required check, so a `main` whose runs
/// supersede each other carries red that was never a broken build -- and
/// the commit in the middle is never verified at all. Every commit that
/// reaches `main` has to be answered for on its own.
pub fn main_can_be_superseded(workflow: &str) -> bool {
    let Some(at) = workflow.find("\nconcurrency:\n") else {
        // No concurrency block at all: nothing supersedes anything.
        return false;
    };
    let block: String = workflow[at + 1..]
        .lines()
        .take_while(|line| line.starts_with("concurrency:") || line.starts_with("  "))
        .collect::<Vec<_>>()
        .join("\n");
    let Some(line) = block
        .lines()
        .find(|line| line.trim_start().starts_with("cancel-in-progress:"))
    else {
        return false;
    };
    let value = line.split_once(':').map(|(_, v)| v.trim()).unwrap_or("");
    // Cancelling everything, or cancelling without saying main is spared.
    value == "true" || (value != "false" && !value.contains("refs/heads/main"))
}

#[cfg(test)]
#[path = "test/required_check_gate/test.rs"]
mod tests;
