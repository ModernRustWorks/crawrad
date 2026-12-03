//! The shape of the shell's `main.rs`: no console in release, and the panic
//! hook handing failures to `crawrad_os::crash_report`.

/// The shell's `main`, read as text: what these two proofs guard is the
/// **shape** of `main`, which cannot be called from a test without opening a
/// window.
const MAIN_RS: &str = include_str!("../../main.rs");

#[test]
fn no_build_has_a_console_of_its_own() {
    // This used to allow a console in debug (`cfg_attr(not(debug_assertions),
    // ..)`). That console was a visible top-level window of the process, and
    // the splash closes as soon as it sees one, taking it for the application
    // it covers -- so the splash never appeared in a debug build at all
    // (issue #107). It is unconditional now, and a terminal-started run gets
    // its output back through `crawrad_os::console::attach_to_parent`.
    let attribute = format!("#![{} = \"windows\"]", "windows_subsystem");
    assert_eq!(
        MAIN_RS.matches(&attribute).count(),
        1,
        "`main.rs` must declare the windows subsystem unconditionally, exactly once"
    );
    assert!(
        !MAIN_RS.contains("cfg_attr(not(debug_assertions)"),
        "the debug console must not come back: it is what hid the splash (#107)"
    );
    assert!(
        MAIN_RS.contains("console::attach_to_parent()"),
        "without a console of its own, a terminal-started run must attach to the          parent's console or its output goes nowhere"
    );
}

#[test]
fn the_panic_hook_sends_the_failure_to_the_reporter() {
    // Without a console, a panic that does not reach the reporter is silence.
    assert!(
        MAIN_RS.contains("std::panic::set_hook"),
        "`main` no longer installs the panic hook"
    );
    assert_eq!(
        MAIN_RS.matches("crash_report::report(").count(),
        1,
        "the panic hook stopped sending the failure to the crash reporter"
    );
}
