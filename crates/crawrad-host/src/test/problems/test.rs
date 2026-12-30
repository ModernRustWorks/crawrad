//! Tests for the Problems panel model.

use super::{Diagnostic, DiagnosticLocation, Filter, Problems, Row, Severity};
use std::path::{Path, PathBuf};
use std::time::Duration;

const MISMATCH: &str = "error[E0308]: mismatched types
 --> src/main.rs:8:20
  |
8 |     let y = add(x, \"3\");
  |             ---    ^^^ expected `i32`, found `&str`
  |             |
  |             arguments to this function are incorrect";

const UNUSED: &str = "warning: unused variable: `sum`
 --> src/main.rs:2:9
  |
2 |     let sum = a + b;
  |         ^^^ help: if this is intentional, prefix it with an underscore: `_sum`
  |
  = note: `#[warn(unused_variables)]` on by default";

fn diagnostic(severity: Severity, message: &str, line: usize, rendered: &str) -> Diagnostic {
    Diagnostic {
        severity,
        message: message.into(),
        location: Some(DiagnosticLocation {
            file: PathBuf::from("src/main.rs"),
            line,
            column: if line == 8 { 20 } else { 9 },
        }),
        rendered: rendered.into(),
        lint: None,
        fixes: Vec::new(),
    }
}

/// The mockup's build: the warning arrives first, the error second.
fn sample() -> Problems {
    let mut problems = Problems::default();
    problems.populate(
        &[
            diagnostic(Severity::Warning, "unused variable: `sum`", 2, UNUSED),
            diagnostic(Severity::Error, "mismatched types", 8, MISMATCH),
        ],
        Some(Path::new("C:/work/dbg_console")),
    );
    problems
}

#[test]
fn rows_are_flat_with_the_error_first_as_the_mockup_draws_them() {
    let rows = sample().rows();
    assert_eq!(
        rows,
        vec![
            Row::Problem {
                index: 0,
                severity: Severity::Error,
                message: "mismatched types: expected i32, found &str".into(),
                place: "src/main.rs:8:20".into(),
                code: "E0308".into(),
                fix: String::new(),
            },
            Row::Problem {
                index: 1,
                severity: Severity::Warning,
                message: "unused variable: sum".into(),
                place: "src/main.rs:2:9".into(),
                code: "unused_variables".into(),
                fix: String::new(),
            },
        ]
    );
    assert_eq!(rows[0].template(), "ProblemError");
    assert_eq!(rows[1].template(), "ProblemWarning");
}

#[test]
fn summary_and_stop_text_count_both_kinds() {
    let problems = sample();
    assert_eq!(problems.summary(), "1 error, 1 warning");
    assert_eq!(
        problems.stop_text(true, Duration::from_millis(3400)),
        "Run stopped: the build failed \u{2014} 1 error, 1 warning \u{00b7} 3.4 s"
    );
    assert!(
        problems
            .stop_text(false, Duration::ZERO)
            .starts_with("Build failed")
    );
    assert_eq!(Problems::default().summary(), "No problems");
}

#[test]
fn chips_filter_and_toggle_back_to_all() {
    let mut problems = sample();
    assert_eq!(problems.chip(Filter::Errors), ("Errors 1".into(), false));
    problems.set_filter(Filter::Errors);
    assert!(problems.chip(Filter::Errors).1);
    let rows = problems.rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].template(), "ProblemError");
    problems.set_filter(Filter::Warnings);
    assert_eq!(problems.rows()[0].template(), "ProblemWarning");
    problems.set_filter(Filter::Warnings);
    assert_eq!(problems.filter, Filter::All);
    assert_eq!(problems.rows().len(), 2);
}

#[test]
fn full_output_shows_the_build_log() {
    let mut problems = sample();
    problems.log = vec!["> cargo build".into(), "error: could not compile".into()];
    problems.set_filter(Filter::Output);
    assert_eq!(problems.chip(Filter::Output), ("Full output".into(), true));
    assert_eq!(
        problems.rows(),
        vec![
            Row::Output {
                line: "> cargo build".into()
            },
            Row::Output {
                line: "error: could not compile".into()
            },
        ]
    );
    assert_eq!(problems.rows()[0].template(), "ProblemOutput");
}

#[test]
fn place_joins_the_root_and_counts_from_zero() {
    let place = sample().place(0).expect("the error has a place");
    assert_eq!(
        place.file,
        Path::new("C:/work/dbg_console").join("src/main.rs")
    );
    assert_eq!((place.line, place.byte), (7, 19));
    assert!(sample().place(9).is_none());
}

#[test]
fn a_diagnostic_without_location_has_no_place_and_an_empty_place_text() {
    let mut problems = Problems::default();
    let mut d = diagnostic(
        Severity::Error,
        "linking failed",
        1,
        "error: linking failed",
    );
    d.location = None;
    problems.populate(&[d], None);
    assert!(problems.place(0).is_none());
    match &problems.rows()[0] {
        Row::Problem { place, code, .. } => {
            assert!(place.is_empty());
            assert!(code.is_empty());
        }
        other => panic!("expected a problem row, got {other:?}"),
    }
}

const PANIC: &str = "thread 'main' panicked at src/form_main.rs:42:9:
attempt to divide by zero
stack backtrace:
   2: calc::form_main::FormMain::divide
             at ./src/form_main.rs:42:9
   3: std::rt::lang_start
             at /rustc/abc/library/std/src/rt.rs:1:1
   4: calc::form_main::FormMain::on_click
             at ./src/form_main.rs:30:13
";

fn panicked() -> Problems {
    let mut problems = sample();
    let root = std::env::temp_dir().join(format!("crawrad-problems-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src").join("form_main.rs"), "").unwrap();
    let sites = crawrad_project::panic_report::find_panics(PANIC, &root);
    problems.show_panics(sites, PANIC, &root);
    problems
}

#[test]
fn a_panic_leads_with_its_message_spot_and_the_projects_frames() {
    let p = panicked();
    assert_eq!(p.chip(Filter::Panics), ("Panics 1".to_string(), true));
    assert_eq!(p.reason, "The app panicked \u{2014} Run stopped");
    let rows = p.rows();
    let templates: Vec<&str> = rows.iter().map(Row::template).collect();
    // Theirs under the first heading, the library frame under the second.
    // Before #152 the second heading said the library frames were hidden,
    // and the frame that explains the panic was not in the list at all.
    assert_eq!(
        templates,
        [
            "ProblemPanic",
            "ProblemHeading",
            "ProblemFrame",
            "ProblemFrame",
            "ProblemHeading",
            "ProblemFrame",
        ]
    );
    assert_eq!(
        rows.iter()
            .filter_map(|r| match r {
                Row::Heading { text } => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>(),
        [
            "CALLED FROM (YOUR CODE)",
            "IN DEPENDENCIES AND THE TOOLCHAIN"
        ]
    );
    assert_eq!(
        rows[0],
        Row::Panic {
            site: 0,
            message: "attempt to divide by zero".into(),
            place: "src/form_main.rs:42:9".into(),
            meta: "thread 'main' \u{00b7} FormMain::divide".into(),
        }
    );
    // The index is into the panic's frames and not into the list: the second
    // frame of THEIRS is the third frame of the trace.
    assert!(
        matches!(&rows[3], Row::Frame { frame: 2, place, .. } if place == "src/form_main.rs:30:13")
    );
}

#[test]
fn all_shows_panics_then_diagnostics_and_a_new_build_forgets_them() {
    let mut p = panicked();
    p.set_filter(Filter::Panics);
    assert_eq!(p.rows().len(), 8);
    assert!(matches!(p.rows()[6], Row::Problem { .. }));
    p.populate(&[], None);
    assert!(p.panics.is_empty());
    assert_eq!(p.filter, Filter::All);
}

#[test]
fn a_click_on_a_panic_or_a_frame_goes_to_its_line() {
    let p = panicked();
    let at = p.panic_place(0, None).unwrap();
    assert!(at.file.ends_with(Path::new("src").join("form_main.rs")));
    assert_eq!((at.line, at.byte), (41, 8));
    assert_eq!(p.panic_place(0, Some(2)).unwrap().line, 29);
    // Frame 1 is `std::rt::lang_start`, in a toolchain file that is not on
    // this machine: the row is shown, and the click goes nowhere rather
    // than somewhere wrong.
    assert!(p.panic_place(0, Some(1)).is_none());
    assert!(p.panic_place(0, Some(9)).is_none());
    assert!(p.panic_place(3, None).is_none());
}

/// A release Run: the frames are named and the optimised build placed
/// none of them. The shape is the one measured in
/// `crawrad-project`'s `real_release.txt`.
const RELEASE_PANIC: &str = "thread 'main' (19844) panicked at /rustc/abc/library/core/src/panicking.rs:271:5:\n\
index out of bounds: the len is 2 but the index is 2\n\
stack backtrace:\n\
   0: core::panicking::panic_bounds_check\n\
             at /rustc/abc/library/core/src/panicking.rs:271\n\
   1: calc::main\n\
   2: __ImageBase\n";

#[test]
fn a_release_run_says_what_it_has_instead_of_showing_an_empty_panic() {
    let mut problems = Problems::default();
    let root = std::env::temp_dir();
    let sites = crawrad_project::panic_report::find_panics(RELEASE_PANIC, &root);
    problems.show_panics(sites, RELEASE_PANIC, &root);
    let rows = problems.rows();
    let headings: Vec<&str> = rows
        .iter()
        .filter_map(|r| match r {
            Row::Heading { text } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    // Nothing of theirs is placed, so there is no first heading -- and
    // what there is says why, instead of a lone panic row with nothing
    // under it, which is what this used to show.
    assert_eq!(
        headings,
        [
            "IN DEPENDENCIES AND THE TOOLCHAIN",
            "NAMED BUT NOT PLACED \u{2014} a Debug Run gives these a line",
        ]
    );
    // Their own function is in the list, which is the only sight of it
    // an optimised build gives.
    assert!(
        rows.iter()
            .any(|r| matches!(r, Row::Frame { function, .. } if function == "calc::main")),
        "{rows:#?}"
    );
}

#[test]
fn a_panic_marks_its_own_file_only() {
    let p = panicked();
    let file = p.panic_place(0, None).unwrap().file;
    assert_eq!(
        p.panic_marks(&file),
        [(41, 8, "panicked: attempt to divide by zero".to_string())]
    );
    assert!(p.panic_marks(Path::new("src/other.rs")).is_empty());
}

#[test]
fn plain_cargo_error_with_caused_by_populates_problems_and_updates_summary() {
    let raw = "error: failed to remove file `E:\\prova-grid1c\\pg2\\target\\debug\\pg2.exe`\nCaused by:\n  Access is denied. (os error 5)\n";
    let diags = crawrad_project::diagnostics_model::parse_diagnostics(raw);
    assert_eq!(diags.len(), 1);
    assert!(diags[0].message.contains("failed to remove file"));
    assert!(diags[0].message.contains("Access is denied. (os error 5)"));

    let mut problems = Problems::default();
    problems.populate(&diags, None);
    assert_eq!(problems.error_count(), 1);
    assert_ne!(problems.summary(), "No problems");
}

/// **A fix cargo is sure of is offered on its row and made on the text**
/// (#167); one it is not sure of is never offered.
#[test]
fn a_sure_fix_is_offered_and_made_and_an_unsure_one_is_not() {
    use crawrad_project::diagnostics_model::{Edit, Fix};
    let text = "use std::fmt;\nfn main() {}\n";
    let edit = Edit {
        file: PathBuf::from("src/main.rs"),
        from: 0,
        to: 14,
        replacement: String::new(),
    };
    let mut sure = diagnostic(Severity::Warning, "unused import: `std::fmt`", 1, "");
    sure.fixes = vec![Fix {
        what: "remove the whole `use` item".into(),
        edits: vec![edit.clone()],
        sure: true,
    }];
    let mut unsure = diagnostic(Severity::Warning, "maybe", 2, "");
    unsure.fixes = vec![Fix {
        what: "a guess".into(),
        edits: vec![edit],
        sure: false,
    }];

    let mut problems = Problems::default();
    problems.populate(&[sure, unsure], Some(Path::new("/proj")));
    let fixes: Vec<String> = problems
        .rows()
        .into_iter()
        .filter_map(|r| match r {
            Row::Problem { fix, .. } => Some(fix),
            _ => None,
        })
        .collect();
    assert_eq!(
        fixes,
        vec![
            "Fix: remove the whole `use` item".to_string(),
            String::new()
        ]
    );

    let (file, fixed, what) = problems
        .fixed(0, |f| {
            (f == Path::new("/proj/src/main.rs")).then(|| text.to_string())
        })
        .expect("made");
    assert_eq!(file, Path::new("/proj/src/main.rs"));
    assert_eq!(fixed, "fn main() {}\n");
    assert_eq!(what, "remove the whole `use` item");

    let why = problems
        .fixed(1, |_| Some(text.to_string()))
        .expect_err("not sure");
    assert!(why.contains("sure"), "{why}");
}

/// Where the fix lands: the editor's buffer for the file in front, the disk
/// otherwise, and nowhere over unsaved work in another tab.
#[test]
fn the_fix_lands_in_the_editor_or_on_the_disk_never_over_unsaved_work() {
    use crawrad_project::diagnostics_model::{Edit, Fix};
    let dir = std::env::temp_dir().join(format!("crawrad-problems-fix-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("folder");
    let file = dir.join("src").join("main.rs");
    std::fs::write(&file, "use std::fmt;\nfn main() {}\n").expect("write");
    let edit = Edit {
        file: PathBuf::from("src/main.rs"),
        from: 0,
        to: 14,
        replacement: String::new(),
    };
    let mut d = diagnostic(Severity::Warning, "unused import", 1, "");
    d.fixes = vec![Fix {
        what: "remove it".into(),
        edits: vec![edit],
        sure: true,
    }];
    let mut problems = Problems::default();
    problems.populate(&[d], Some(&dir));
    let read = |f: &Path| std::fs::read_to_string(f).ok();

    let (text, said) = problems.fix(0, read, Some(&file), |_| false);
    assert_eq!(text.as_deref(), Some("fn main() {}\n"), "{said}");
    assert!(
        std::fs::read_to_string(&file)
            .expect("read")
            .starts_with("use"),
        "the disk waits for Save"
    );

    let (text, said) = problems.fix(0, read, None, |_| true);
    assert!(text.is_none() && said.contains("unsaved"), "{said}");

    let (text, said) = problems.fix(0, read, None, |_| false);
    assert!(text.is_none() && said.starts_with("Fixed"), "{said}");
    assert_eq!(
        std::fs::read_to_string(&file).expect("read"),
        "fn main() {}\n"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

fn said(
    line: u32,
    severity: crawrad_lsp::DiagnosticSeverity,
    message: &str,
) -> crawrad_lsp::Diagnostic {
    let at = crawrad_lsp::Position { line, character: 4 };
    crawrad_lsp::Diagnostic {
        range: crawrad_lsp::Range { start: at, end: at },
        severity: Some(severity),
        code: Some("E0425".into()),
        source: Some("rust-analyzer".into()),
        message: message.into(),
        tags: Vec::new(),
    }
}

/// The status bar counted the server's errors and the panel did not show them.
#[test]
fn what_the_language_server_says_is_in_the_list_once() {
    use crawrad_lsp::DiagnosticSeverity::Error;
    let mut problems = sample();
    let root = Path::new("C:/work/dbg_console");
    let file = |name: &str| PathBuf::from(format!("C:/work/dbg_console/src/{name}"));
    let all = vec![
        (
            file("main.rs"),
            said(7, Error, "mismatched types\nexpected `i32`"),
        ),
        (file("Other.rs"), said(2, Error, "cannot find value `x`")),
    ];
    assert!(problems.hear(all.clone(), Some(root)));
    assert!(!problems.hear(all, Some(root)), "nothing new");
    assert_eq!((problems.error_count(), problems.warning_count()), (2, 1));
    let told = problems.json();
    let row = told["rows"].as_array().unwrap().iter().find(|row| {
        row["words"][0] == "cannot find value x" && row["words"][1] == "src/Other.rs:3:5"
    });
    assert!(row.is_some_and(|row| row["words"][2] == "E0425"), "{told}");
    // The server takes back what is right again; the build alone knows of the rest
    assert!(problems.hear(Vec::new(), Some(root)));
    assert_eq!(problems.totals(), (0, 1));
}

/// The server of the first project was asked about every project opened after it.
#[test]
fn a_server_is_of_the_project_it_was_started_for() {
    use super::another_project;
    let server = || Some(Path::new("C:/Work/One"));
    assert!(!another_project(server(), Path::new("C:/Work/One/")));
    assert!(another_project(server(), Path::new("C:/Work/Two")));
    assert!(another_project(None, Path::new("C:/Work/One")));
}

/// rustc and rust-analyzer both tell the type error, each in its own words.
#[test]
fn one_error_told_in_two_ways_is_one_row() {
    use crawrad_lsp::DiagnosticSeverity::Error;
    let mut problems = Problems::default();
    let file = || PathBuf::from("C:/p/src/main.rs");
    let two = vec![
        (
            file(),
            said(4, Error, "mismatched types\nexpected `i32`, found `&str`"),
        ),
        (file(), said(4, Error, "expected i32, found &'static str")),
    ];
    assert!(problems.hear(two, Some(Path::new("C:/p"))));
    assert_eq!(problems.totals(), (1, 0));
    let words = problems.json()["rows"][0]["words"][0].clone();
    assert_eq!(words, "mismatched types: expected i32, found &str");
    // The Explorer counts the same, on the file's own row
    let key = crawrad_lsp::client::file_key(&file());
    assert_eq!(problems.by_file(), [(key, 1, 0)]);
}
