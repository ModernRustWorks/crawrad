use super::*;
use std::time::{Duration, Instant};

#[test]
fn with_no_project_there_is_nothing_to_publish() {
    let mut publishing = Publishing::default();
    assert_eq!(publishing.start_program(None, None), NO_PROJECT);
    assert_eq!(publishing.start_page(None, None), NO_PROJECT);
    assert_eq!(publishing.start_phone(None, None), NO_PROJECT);
    assert!(publishing.card().is_none() && publishing.pump().is_none());
}

/// **One at a time, and the person may stop it**: it ends as stopped, not as failed.
#[test]
fn a_publish_may_be_stopped() {
    let mut publishing = Publishing::default();
    let said = publishing.begin("notes", "cargo build", |card| {
        while !card.stopped() {
            std::thread::sleep(Duration::from_millis(2));
        }
        Err(crate::background_card::STOPPED.into())
    });
    assert_eq!(said, "publishing notes…");
    let again = publishing.begin("notes", "cargo build", |_| Ok(String::new()));
    assert_eq!(again, "already publishing");
    assert!(publishing.card().is_some_and(|card| card.is_running()));
    publishing.cancel();
    let since = Instant::now();
    let said = loop {
        if let Some(said) = publishing.pump() {
            break said;
        }
        assert!(since.elapsed() < Duration::from_secs(20), "it never ended");
        std::thread::sleep(Duration::from_millis(2));
    };
    assert_eq!(said, "cancelled");
    let last = publishing.card().expect("how it ended");
    assert!(last.finished().is_some_and(|end| end.cancelled));
}

/// **A program of the desktop and of the browser is published for either**, whatever it ran
/// for last.
#[test]
fn a_page_needs_the_browser_among_the_platforms() {
    let base = std::env::temp_dir().join(format!("crawrad-page-{}", std::process::id()));
    let start = |platforms: &str| {
        std::fs::create_dir_all(&base).unwrap();
        let about = format!("[package.metadata.crawrad]\nplatforms = [{platforms}]\n");
        std::fs::write(base.join("Cargo.toml"), about).unwrap();
        let mut publishing = Publishing::default();
        let said = publishing.start_page(Some(&base), Some(&base));
        publishing.cancel();
        said
    };
    assert_eq!(start(r#""desktop""#), NOT_A_PAGE);
    let said = start(r#""desktop", "web""#);
    assert!(said.starts_with("publishing "), "{said}");
    let _ = std::fs::remove_dir_all(&base);
}
