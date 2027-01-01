//! Pull diagnostics against the REAL rust-analyzer: the server's own
//! `inactive_code` over an item a `#[cfg]` turns off arrives in the same
//! channel as `cargo check`'s, a Hint tagged Unnecessary, so the editor
//! fades it; and the hover over a `#[must_use]` call leads with its warning.
//!
//! Runs only with `CRAWRAD_RUST_ANALYZER=<path to rust-analyzer>`; without it
//! the test passes and proves NOTHING.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crawrad_lsp::LspClient;
use crawrad_lsp::protocol::DiagnosticSeverity;

/// A project of its own in the tests' folder, with these files in `src`.
fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"ra_pull\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[features]\nextra = []\n\n[workspace]\n",
    )
    .unwrap();
    for (file, text) in files {
        std::fs::write(dir.join("src").join(file), text).unwrap();
    }
    dir
}

const MAIN: &str = "#[cfg(feature = \"extra\")]\npub fn only_extra() {}\n\n#[must_use = \"the total is the point\"]\nfn total() -> i32 {\n    1\n}\n\nfn main() {\n    total();\n}\n";

#[test]
fn the_servers_own_diagnostics_arrive_with_cargo_checks() {
    let Ok(server) = std::env::var("CRAWRAD_RUST_ANALYZER") else {
        eprintln!("CRAWRAD_RUST_ANALYZER not set: this test proves NOTHING");
        return;
    };
    let dir = project("ra-pull", &[("main.rs", MAIN)]);
    let main = dir.join("src").join("main.rs");
    let client = Arc::new(LspClient::spawn(Some(PathBuf::from(server)), &dir).expect("spawn"));
    client.did_open(&main, "rust", 1, MAIN).unwrap();
    client.did_save(&main).unwrap();

    // Each list that arrives is the whole of the file: pushed plus pulled.
    let started = Instant::now();
    let (mut inactive, mut must_use) = (None, false);
    while started.elapsed() < Duration::from_secs(120) && (inactive.is_none() || !must_use) {
        for params in client.poll_diagnostics() {
            let code =
                |d: &crawrad_lsp::protocol::Diagnostic, c: &str| d.code.as_deref() == Some(c);
            // Some servers write it with a hyphen
            if let Some(d) = params
                .diagnostics
                .iter()
                .find(|d| code(d, "inactive_code") || code(d, "inactive-code"))
            {
                inactive = Some(d.clone());
            }
            must_use |= params
                .diagnostics
                .iter()
                .any(|d| code(d, "unused_must_use"));
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    let inactive = inactive.expect("rust-analyzer's inactive_code, pulled");
    eprintln!("{inactive:?}");
    assert_eq!(inactive.severity, Some(DiagnosticSeverity::Hint));
    assert_eq!(inactive.tags, vec![1], "Unnecessary: faded");
    assert_eq!(inactive.range.start.line, 0, "from the #[cfg] on");
    assert!(must_use, "cargo check's warning still comes");
    let mark = crawrad_lsp::marks(std::slice::from_ref(&inactive))[0];
    assert!(mark.faded && mark.level() == 0, "faded, no squiggle");
    client.shutdown();
}

const TAKE: &str = "pub struct Take {\n    pub length: u8,\n}\n";
const USES: &str = "mod take;\n\nfn main() {\n    let one = take::Take { length: 1, still: true };\n    let _ = one.length;\n}\n";

/// The editor counts the versions of a file from 1 again each time it is opened. An error
/// of before stayed in the Problems for good then: every later answer looked older.
#[test]
fn an_error_mended_in_another_file_goes_away_after_the_tab_was_left_and_opened_again() {
    let Ok(server) = std::env::var("CRAWRAD_RUST_ANALYZER") else {
        eprintln!("CRAWRAD_RUST_ANALYZER not set: this test proves NOTHING");
        return;
    };
    let dir = project("ra-reopened", &[("main.rs", USES), ("take.rs", TAKE)]);
    let (main, take) = (dir.join("src/main.rs"), dir.join("src/take.rs"));
    let client = Arc::new(LspClient::spawn(Some(PathBuf::from(server)), &dir).expect("spawn"));
    let wait = |there: bool| {
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(60) {
            for params in client.poll_diagnostics() {
                let native = |d: &crawrad_lsp::protocol::Diagnostic| {
                    d.code.as_deref() == Some("E0560")
                        && d.source.as_deref() == Some("rust-analyzer")
                };
                if params.uri.ends_with("main.rs") && params.diagnostics.iter().any(native) == there
                {
                    return true;
                }
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        false
    };
    client.did_open(&main, "rust", 1, USES).unwrap();
    let typed = format!("{USES}\n// typed\n");
    client.did_change(&main, 7, &typed).unwrap();
    assert!(wait(true), "the field is not there yet");

    // Another tab, this one again, and the field written in the other
    client.did_open(&take, "rust", 1, TAKE).unwrap();
    client.did_open(&main, "rust", 1, &typed).unwrap();
    let mended = TAKE.replace("}", "    pub still: bool,\n}");
    client.did_change(&take, 2, &mended).unwrap();
    client.did_save(&take).unwrap();
    assert!(wait(false), "the error of before is still in the list");
    client.shutdown();
}
