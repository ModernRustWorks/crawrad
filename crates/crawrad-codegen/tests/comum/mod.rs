//! The rule that BOTH gates share — which diverged while it was two copies.
//!
//! `gate_fase3` and `gate_sem_avisos` assemble a draft inside `target/`
//! and check, before invoking `cargo`, whether it is still intact. The
//! artifact set is DIFFERENT between the two — there it is three (the mock
//! repository, the group root, and the member), here it is two — and that difference is
//! legitimate, because each gate writes what it writes.
//!
//! What could **not** diverge was the criterion of "is this manifest mine?": it
//! is the exact same question in both places. And it diverged. `gate_fase3` replaced
//! `contains("[workspace]")` with byte-for-byte equality, proved the change via
//! mutation testing, and documented the rationale — while its twin retained `contains` in the same
//! commit. The adjacent comment even predicted this exact defect ("being
//! the same it is TWO copies — so each copy needs its own
//! gate, or one of them will drift on its own again") and it occurred anyway,
//! because **each copy's gate only looks at its own copy**. Two correct guards,
//! each verified in its own file, with neither able to notice that the other
//! changed.
//!
//! Hence this module: the rule that must not diverge stops being two copies and
//! becomes a single function, eliminating the problem instead of adding another watcher.
//! This follows project rule 4 — one implementation per concept.

use std::path::{Path, PathBuf};

/// Is the workspace manifest on disk, byte for byte, **the one** the gate writes?
///
/// Read and compare, not `.exists()`: a zero-byte file exists and cargo
/// cannot open it. And compare by EQUALITY, not `contains("[workspace]")`,
/// because the second question is the wrong one — it answers "is there A workspace
/// manifest here?" when the guard needs to know "is THE manifest here?".
///
/// **The state that only equality catches, measured:** with the manifest reduced to
/// `"[workspace]\nmembers = []"`, `contains` answers **intact**. Nothing
/// rewrites the file, `cargo new` tries to register the member in a `members` list
/// that does not list it, and the gate dies — on every subsequent run, identically,
/// because a guard that judges intact never fixes anything. That is the disease this function
/// exists to cure.
///
/// And this state does NOT come from cache pruning: it comes from someone editing the manifest
/// constant without changing the draft path — which is exactly what
/// `d67f027` did. The disk retains the manifest from the previous file version, and
/// only the equality check catches it.
///
/// **Costs no extra run**, and this was measured before switching: `cargo new`
/// and `cargo add` do not touch any workspace manifest (identical md5
/// before and after, 2026-09-07), so the newly assembled draft returns `true`
/// on the next run and the group's `target/` stays warm.
///
/// Both gates prove this function via mutation testing, each with its own table:
/// changing `==` to `contains` drops the `group root with DIFFERENT content`
/// line in both, and the `repository manifest with DIFFERENT content` line in
/// `gate_fase3`.
pub fn manifesto_intocado(pasta: &Path, esperado: &str) -> bool {
    std::fs::read_to_string(pasta.join("Cargo.toml")).is_ok_and(|m| m == esperado)
}

/// Where the project a gate generated under `target/gate-<name>/` is built:
/// `<CARGO_TARGET_DIR>/gate-<name>`, or `None` when the variable is not set and
/// the project keeps its own `target/`.
///
/// The gates used to drop the variable, so 24 to 29 GB per worktree landed in
/// the workspace no matter where the outer build was sent (#342). The project
/// itself stays: its `Cargo.toml` reaches the crates by relative path.
pub fn gate_target(project: &Path) -> Option<PathBuf> {
    build_folder(
        std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from),
        project,
    )
}

/// [`gate_target`] as the variable cargo reads, for `Command::envs`.
pub fn gate_target_env(project: &Path) -> Option<(&'static str, PathBuf)> {
    gate_target(project).map(|folder| ("CARGO_TARGET_DIR", folder))
}

fn build_folder(outer: Option<PathBuf>, project: &Path) -> Option<PathBuf> {
    // A relative one means the outer cargo's folder, which is not the gate's.
    let outer = outer.filter(|folder| folder.is_absolute())?;
    let gate = project
        .components()
        .map(|part| part.as_os_str())
        .find(|name| name.to_string_lossy().starts_with("gate-"))?;
    Some(outer.join(gate))
}

#[test]
fn a_gate_builds_in_the_outer_target_folder() {
    let outer = std::env::temp_dir().join("outer");
    let project = Path::new("repo/crates/x/../../target/gate-one/group/app");
    assert_eq!(
        build_folder(Some(outer.clone()), project),
        Some(outer.join("gate-one"))
    );
    assert_eq!(build_folder(None, project), None);
    assert_eq!(build_folder(Some("target".into()), project), None);
}
