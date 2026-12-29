//! The gate itself, plus the proof it can go red and that it still sees.

use super::{DRAW_PATCHES, PATCHES, STAMP, WIDGETS_PATCHES, scan};
use std::path::{Path, PathBuf};

fn vendor_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vendor/makepad-platform")
}

/// **Every patch the vendored tree is supposed to carry is still in it.**
///
/// This is the whole point of the gate. The tree is materialized from the fork
/// (`ModernRustWorks/makepad`, branch `crawrad/1.0.0`), and a materialization
/// that drops a patch still compiles, still passes every other test, and shows
/// up months later as an app dying on Alt+Enter or a customer's machine never
/// opening a window.
#[test]
fn the_vendored_makepad_still_carries_every_patch() {
    let found = scan(&vendor_dir(), PATCHES);
    assert!(
        found.lost.is_empty(),
        "the vendored makepad lost {} patch(es):\n  {}\n\n\
         They are not optional, and nothing else will fail if they stay gone. \
         Restore them from the fork: `ModernRustWorks/makepad`, branch \
         `crawrad/1.0.0`, then copy its `platform/src/` over `src/` here \
         (CRLF -> LF, `src/` only — the manifest stays as published) and \
         update `commit` in {STAMP}.",
        found.lost.len(),
        found.lost.join("\n  ")
    );
}

/// **The tree says which fork commit it came from.** Without the stamp, the
/// only way to answer "is this current?" is to diff 174 files by hand, which
/// is the state this gate was written to end.
#[test]
fn the_vendored_tree_names_the_fork_commit_it_came_from() {
    let found = scan(&vendor_dir(), PATCHES);
    assert!(
        found.stamp.is_none(),
        "{}\n\nWrite it: see {STAMP} in `vendor/makepad-platform`.",
        found.stamp.unwrap_or_default()
    );
}

/// **The gate goes red when a patch leaves.** A guard that cannot fail is
/// decoration; this removes one marker from a copy of the real file and
/// requires the gate to name it.
#[test]
fn the_gate_notices_a_patch_that_was_dropped() {
    let real = vendor_dir();
    let temp = std::env::temp_dir().join("crawrad-vendored-makepad-gate-red");
    let _ = std::fs::remove_dir_all(&temp);

    // A tree carrying everything except the WARP fallback, which is exactly
    // what a careless rebase onto a newer upstream tag would produce.
    let dropped = &PATCHES[1];
    assert_eq!(dropped.marker, "D3D_DRIVER_TYPE_WARP");

    for patch in PATCHES {
        let source = std::fs::read_to_string(real.join(patch.file))
            .unwrap_or_else(|e| panic!("reading {}: {e}", patch.file));
        let written = if patch.file == dropped.file {
            source.replace(dropped.marker, "D3D_DRIVER_TYPE_UNKNOWN")
        } else {
            source
        };
        let at = temp.join(patch.file);
        std::fs::create_dir_all(at.parent().expect("a parent")).expect("creating the temp tree");
        std::fs::write(&at, written).expect("writing the temp tree");
    }
    std::fs::copy(real.join(STAMP), temp.join(STAMP)).expect("copying the stamp");

    let found = scan(&temp, PATCHES);
    let _ = std::fs::remove_dir_all(&temp);

    assert!(
        found.lost.iter().any(|l| l.contains(dropped.marker)),
        "the WARP fallback was removed and the gate stayed green. It cannot \
         protect what it cannot see. Saw: {:?}",
        found.lost
    );
}

/// **The gate is reading the real files, not an empty path.** A scan whose
/// walk lost its way finds nothing missing and passes, which looks exactly
/// like success. Every file a patch names must exist and be readable.
#[test]
fn the_gate_is_looking_at_a_tree_that_is_really_there() {
    let dir = vendor_dir();
    assert!(
        dir.join(STAMP).is_file(),
        "{STAMP} is not at {}, so the gate is pointed somewhere else and every \
         other test here is meaningless",
        dir.display()
    );
    for patch in PATCHES {
        let at = dir.join(patch.file);
        let source = std::fs::read_to_string(&at)
            .unwrap_or_else(|e| panic!("{} is not readable at {}: {e}", patch.file, at.display()));
        assert!(
            source.len() > 200,
            "{} is suspiciously small ({} bytes) — the gate may be reading a \
             stub rather than the vendored source",
            patch.file,
            source.len()
        );
    }
}

/// The other crates carried with fixes: their patch, their stamp, and a gate that sees.
#[test]
fn the_other_vendored_crates_carry_their_patch() {
    for (name, patches) in [
        ("makepad-draw", DRAW_PATCHES),
        ("makepad-widgets", WIDGETS_PATCHES),
    ] {
        let found = scan(&vendor_dir().with_file_name(name), patches);
        assert!(found.lost.is_empty(), "{name}: {:?}", found.lost);
        assert!(found.stamp.is_none(), "{name}: {:?}", found.stamp);
        // The platform's tree has none of it.
        assert_eq!(scan(&vendor_dir(), patches).lost.len(), patches.len());
    }
}
