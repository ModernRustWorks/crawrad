//! What is proved here, and what is not (#158).
//!
//! The two pure halves are proved against text measured from the real
//! tools, not from memory: a `rustup target list` listing, and the help
//! line `rustc` printed on this machine for a target it did not have.
//!
//! `install` is not proved: it downloads. What stands in for it is that the
//! triple it would be given comes from one of the two halves below, so a
//! wrong triple cannot reach it without failing a test here first.

use super::{asked_for, has, needs_install};

/// `rustc --target aarch64-linux-android main.rs`, 08/12/2026, on a machine
/// that did not have the target. Copied, not written from memory.
const REAL_RUSTC_REFUSAL: &str = "error[E0463]: can't find crate for `std`\n  \
     |\n  \
     = note: the `aarch64-linux-android` target may not be installed\n  \
     = help: consider downloading the target with `rustup target add aarch64-linux-android`\n\
     \n\
     error: aborting due to 1 previous error\n";

/// `rustup target list --installed`, same machine, same day.
const REAL_INSTALLED: &str = "aarch64-apple-darwin\n\
     wasm32-unknown-unknown\n\
     x86_64-pc-windows-msvc\n\
     x86_64-unknown-linux-gnu\n";

#[test]
fn the_listing_answers_for_a_target_it_names() {
    assert!(has(REAL_INSTALLED, "wasm32-unknown-unknown"));
    assert!(has(REAL_INSTALLED, "x86_64-pc-windows-msvc"));
    assert!(!has(REAL_INSTALLED, "aarch64-linux-android"));
}

#[test]
fn the_plain_listing_marks_the_installed_ones_and_is_read_too() {
    // `rustup target list` without `--installed` prints every target rustup
    // knows and marks the ones that are there. Reading only the first word
    // is what makes both shapes answerable -- and what stops the marker
    // from being mistaken for part of the name.
    let plain = "aarch64-linux-android\n\
         wasm32-unknown-unknown (installed)\n\
         wasm32-wasip1\n";
    assert!(has(plain, "wasm32-unknown-unknown"));
    assert!(has(plain, "aarch64-linux-android"));
    assert!(!has(plain, "wasm32-unknown-unknown (installed)"));
}

#[test]
fn a_triple_that_is_only_a_prefix_of_another_is_not_installed() {
    // The trap a `contains` would walk into: `wasm32-wasip1` is in the
    // listing and `wasm32` is not, and building for `wasm32` would then
    // fail with the error this whole module exists to prevent.
    let listing = "wasm32-wasip1\nx86_64-pc-windows-msvc\n";
    assert!(!has(listing, "wasm32"));
    assert!(!has(listing, "x86_64-pc-windows"));
    assert!(has(listing, "wasm32-wasip1"));
}

#[test]
fn the_compilers_own_help_line_names_the_target() {
    assert_eq!(
        asked_for(REAL_RUSTC_REFUSAL).as_deref(),
        Some("aarch64-linux-android")
    );
}

#[test]
fn the_triple_stops_where_the_help_line_stops() {
    // The help line ends in a backtick and a newline; neither belongs to
    // the triple, and `rustup target add wasm32-unknown-unknown`` would
    // fail with a message about a target nobody typed.
    let text = "= help: consider downloading the target with `rustup target add wasm32-wasip1`\n";
    assert_eq!(asked_for(text).as_deref(), Some("wasm32-wasip1"));
}

#[test]
fn an_ordinary_build_failure_offers_nothing() {
    // The failure every day looks like this. An offer to install something
    // here would be noise at the exact moment the person needs to read a
    // compiler error -- and it is what a looser match would produce.
    let ordinary = "error[E0308]: mismatched types\n \
         --> src/main.rs:4:20\n  \
         |\n4 |     let n: i32 = \"wasm32-unknown-unknown\";\n";
    assert_eq!(asked_for(ordinary), None);
    assert_eq!(asked_for(""), None);
}

#[test]
fn the_host_target_is_never_offered_for_install() {
    // The one machine-independent truth available: whatever host this test
    // is running on, its own target is installed, or nothing would have
    // compiled. A parser that read the listing wrongly would claim the host
    // is missing, and this fails.
    //
    // On a machine with no rustup at all the answer is false as well -- for
    // the other reason, which is the deliberate one: not knowing must not
    // become an offer. So this test cannot fail wrongly, and it cannot
    // prove that second branch either. That branch is held by the comment
    // at the function and by `installed_listing` returning `None`.
    assert!(!needs_install(host_triple()));
}

/// This test binary's own target, spelled the way rustup spells it.
fn host_triple() -> &'static str {
    if cfg!(all(target_arch = "x86_64", target_os = "windows")) {
        "x86_64-pc-windows-msvc"
    } else if cfg!(all(target_arch = "aarch64", target_os = "windows")) {
        "aarch64-pc-windows-msvc"
    } else if cfg!(all(target_arch = "x86_64", target_os = "linux")) {
        "x86_64-unknown-linux-gnu"
    } else if cfg!(all(target_arch = "aarch64", target_os = "linux")) {
        "aarch64-unknown-linux-gnu"
    } else if cfg!(all(target_arch = "x86_64", target_os = "macos")) {
        "x86_64-apple-darwin"
    } else {
        "aarch64-apple-darwin"
    }
}
