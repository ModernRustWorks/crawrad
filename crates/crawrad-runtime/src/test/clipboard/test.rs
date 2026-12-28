//! The clipboard of the machine, for real.

use super::*;

/// **What is copied is what is read**, accents and lines included.
///
/// It replaces what the clipboard holds, so it runs where nobody is working:
/// in CI (`CI` is set there), or when asked for with `CRAWRAD_TEST_CLIPBOARD`.
#[test]
fn what_is_copied_is_read_back() {
    let asked = ["CI", "CRAWRAD_TEST_CLIPBOARD"];
    if !asked.iter().any(|v| std::env::var_os(v).is_some()) {
        eprintln!("SKIPPED: it would replace what you have on the clipboard");
        return;
    }
    let text = "Ação: 12,50 €\nsecond line";
    if !copy_text(text) {
        assert!(
            cfg!(all(unix, not(target_os = "macos"))),
            "this system always has a clipboard"
        );
        eprintln!("SKIPPED: this Linux has no desktop");
        return;
    }
    assert_eq!(read_text().as_deref(), Some(text));
    assert!(copy_text("another"));
    assert_eq!(read_text().as_deref(), Some("another"));
}
