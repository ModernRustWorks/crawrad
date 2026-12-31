//! Diagnostics model tests.

use super::*;

const ERRORS: &str = include_str!("../../../testdata/cargo-erros.json");
const WARNINGS: &str = include_str!("../../../testdata/cargo-avisos.json");
const IN_GENERATED: &str = include_str!("../../../testdata/cargo-erro-no-gerado.json");
const EXTERNAL: &str = include_str!("../../../testdata/cargo-erro-externo.json");
const WITHOUT_SPAN: &str = include_str!("../../../testdata/cargo-erro-sem-span.json");

#[cfg(windows)]
fn workspace_group() -> PathBuf {
    PathBuf::from(r"C:\projetos\grupo")
}

#[cfg(not(windows))]
fn workspace_group() -> PathBuf {
    PathBuf::from("/projetos/grupo")
}

/// The fixture as this system's `cargo` would write it: with `/` outside Windows.
fn fx(fixture: &str) -> String {
    if cfg!(windows) {
        fixture.to_string()
    } else {
        fixture.replace("\\\\", "/").replace("\"C:/", "\"/")
    }
}

/// A path written with `/`, in this system's own spelling.
fn p(path: &str) -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(path.replace('/', "\\"))
    } else {
        PathBuf::from(path)
    }
}

/// The separator that this system's `cargo` writes.
const SEP: &str = if cfg!(windows) { "\\" } else { "/" };

fn member() -> PathBuf {
    workspace_group().join("meu_app")
}

fn form_pair() -> (PathBuf, PathBuf) {
    let src = member().join("src");
    (src.join("form_main.rs"), src.join("form_main.designer.rs"))
}

fn location_of(output: &str, file_name: &str) -> DiagnosticLocation {
    parse_diagnostics(output)
        .into_iter()
        .find_map(|d| d.location.filter(|l| l.file.ends_with(file_name)))
        .unwrap_or_else(|| panic!("no diagnostic points to {file_name}"))
}

// ------------------------------------------------------------------- parser

#[test]
fn error_with_span_becomes_line_pointing_to_location() {
    let d = parse_diagnostics(&fx(ERRORS));
    assert_eq!(d.len(), 2, "two E0308 expected: {d:#?}");

    let first = &d[0];
    assert_eq!(first.severity, Severity::Error);
    assert_eq!(first.message, "mismatched types");
    let l = first
        .location
        .as_ref()
        .expect("error with span has location");
    assert_eq!(l.file, p("src/outro.rs"));
    assert_eq!((l.line, l.column), (2, 21));
}

#[test]
fn primary_span_takes_precedence_over_secondary() {
    assert!(
        ERRORS.contains(r#""column_start":12"#),
        "secondary span missing from fixture"
    );
    let l = location_of(&fx(ERRORS), "outro.rs");
    assert_eq!(l.column, 21);
}

#[test]
fn warning_is_read_with_file_and_line() {
    let d = parse_diagnostics(&fx(WARNINGS));
    assert_eq!(d.len(), 2, "two unused variables expected: {d:#?}");
    assert!(d.iter().all(|x| x.severity == Severity::Warning));
    let l = d[0]
        .location
        .as_ref()
        .expect("warning with span has location");
    assert_eq!(l.file, p("meu_app/src/form_main.rs"));
    assert_eq!((l.line, l.column), (2, 9));
}

#[test]
fn error_comes_before_warning() {
    let inverted = fx(IN_GENERATED)
        .lines()
        .rev()
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        first_severity(&inverted) == Some("warning"),
        "inversion did not put warning first"
    );

    for entry in [&fx(IN_GENERATED), &inverted] {
        let d = parse_diagnostics(entry);
        assert_eq!(d.len(), 2, "{d:#?}");
        assert_eq!(d[0].severity, Severity::Error);
        assert_eq!(d[1].severity, Severity::Warning);
    }
}

fn first_severity(output: &str) -> Option<&'static str> {
    output.lines().find_map(|l| {
        [r#""level":"error""#, r#""level":"warning""#]
            .iter()
            .zip(["error", "warning"])
            .find(|(tag, _)| l.contains(**tag))
            .map(|(_, name)| name)
    })
}

#[test]
fn message_without_span_appears_without_location() {
    let d = parse_diagnostics(&fx(WITHOUT_SPAN));
    assert_eq!(d.len(), 1, "{d:#?}");
    assert_eq!(d[0].severity, Severity::Error);
    assert!(d[0].message.starts_with("linking with"), "{}", d[0].message);
    assert_eq!(d[0].location, None);
}

#[test]
fn top_level_notes_and_help_are_excluded() {
    assert!(&fx(ERRORS).contains(r#""level":"failure-note""#));
    assert!(
        !parse_diagnostics(&fx(ERRORS))
            .iter()
            .any(|d| d.message.starts_with("For more information"))
    );
}

#[test]
fn only_compiler_message_line_is_included() {
    assert!(&fx(WARNINGS).contains(r#""reason":"compiler-artifact""#));
    assert!(&fx(WARNINGS).contains(r#""reason":"build-finished""#));
    assert_eq!(parse_diagnostics(&fx(WARNINGS)).len(), 2);

    let disguised = fx(WARNINGS).replace(
        r#""reason":"compiler-message""#,
        r#""reason":"build-script-executed""#,
    );
    assert!(
        parse_diagnostics(&disguised).is_empty(),
        "reason is ignored"
    );
}

#[test]
fn non_json_line_does_not_break_the_rest() {
    let dirty = format!(
        "   Compiling meu_app v0.1.0\n{}\nerror: could not compile\n",
        fx(WARNINGS)
    );
    assert_eq!(parse_diagnostics(&dirty).len(), 2);
}

#[test]
fn multiline_rendered_arrives_intact() {
    let d = parse_diagnostics(&fx(ERRORS));
    let r = &d[0].rendered;
    assert!(r.lines().count() > 4, "single line rendered: {r:?}");
    assert!(r.contains(&format!(" --> src{SEP}outro.rs:2:21")), "{r:?}");
    assert!(r.contains("^^"), "caret accent missing: {r:?}");
    assert!(
        r.contains("let s: String = 42;"),
        "code line missing: {r:?}"
    );
}

#[test]
fn summary_counts_existing_severities() {
    assert_eq!(
        summary(&parse_diagnostics(&fx(IN_GENERATED))),
        "1 error  ·  1 warning"
    );
    assert_eq!(summary(&parse_diagnostics(&fx(WARNINGS))), "2 warnings");
    assert_eq!(summary(&parse_diagnostics(&fx(WITHOUT_SPAN))), "1 error");
    assert_eq!(summary(&[]), "");
}

// ------------------------------------------------------------------ destination

#[test]
fn error_in_user_file_points_to_code_tab() {
    let (unit, designer) = form_pair();
    let l = location_of(&fx(IN_GENERATED), "form_main.rs");
    assert_eq!(
        destination(
            &l,
            &workspace_group(),
            &member(),
            Some(&unit),
            Some(&designer)
        ),
        Destination::Unit { line: 2, column: 9 }
    );
}

#[test]
fn error_in_generated_file_points_to_form_source() {
    let (unit, designer) = form_pair();
    let l = location_of(&fx(IN_GENERATED), "form_main.designer.rs");
    assert_eq!(
        destination(
            &l,
            &workspace_group(),
            &member(),
            Some(&unit),
            Some(&designer)
        ),
        Destination::FormSource {
            line: 3,
            column: 24
        }
    );
}

#[test]
fn other_member_file_is_relative_to_member() {
    let (unit, designer) = form_pair();
    let l = location_of(&fx(WARNINGS), "main.rs");
    assert_eq!(l.file, p("meu_app/src/main.rs"));
    assert_eq!(
        destination(
            &l,
            &workspace_group(),
            &member(),
            Some(&unit),
            Some(&designer)
        ),
        Destination::InMember {
            relative: p("src/main.rs"),
            line: 4,
        }
    );
}

#[test]
fn absolute_path_is_not_joined_with_root() {
    let l = location_of(&fx(EXTERNAL), "lib.rs");
    assert!(l.file.is_absolute(), "{:?}", l.file);
    let (unit, designer) = form_pair();
    assert_eq!(
        destination(
            &l,
            &workspace_group(),
            &member(),
            Some(&unit),
            Some(&designer)
        ),
        Destination::Outside {
            path: l.file.clone()
        }
    );
}

#[test]
fn without_open_form_no_file_is_paired() {
    let l = location_of(&fx(IN_GENERATED), "form_main.rs");
    assert_eq!(
        destination(&l, &workspace_group(), &member(), None, None),
        Destination::InMember {
            relative: p("src/form_main.rs"),
            line: 2,
        }
    );
}

#[test]
#[cfg(windows)]
fn different_casing_and_slashes_match_same_file() {
    let l = location_of(&fx(IN_GENERATED), "form_main.rs");
    let group_path = PathBuf::from(r"c:/PROJETOS/grupo");
    let member_path = PathBuf::from(r"C:\projetos\GRUPO\meu_app");
    let unit = PathBuf::from(r"c:\Projetos\grupo\meu_app/src/form_main.rs");
    let designer = PathBuf::from(r"C:\projetos\grupo\meu_app\src\form_main.designer.rs");
    assert_eq!(
        destination(&l, &group_path, &member_path, Some(&unit), Some(&designer)),
        Destination::Unit { line: 2, column: 9 }
    );
}

#[test]
fn extract_artifacts_from_real_cargo_fixture() {
    let arts = extract_artifacts(&fx(WARNINGS));
    assert!(
        !arts.is_empty(),
        "expected at least one artifact in WARNINGS"
    );
    let art = &arts[0];
    assert_eq!(art.package_name, "meu_app");
    assert!(art.executable.is_some() || !art.filenames.is_empty());
}

#[test]
fn format_file_size_formats_units_correctly() {
    assert_eq!(format_file_size(500), "500 B");
    assert_eq!(format_file_size(1024), "1.0 KB");
    assert_eq!(format_file_size(1024 * 1024 * 2 + 512 * 1024), "2.50 MB");
    assert_eq!(format_file_size(1024 * 1024 * 1024 * 3), "3.00 GB");
}

/// Without a server the build's diagnostics mark the open file only, from
/// their place, 0-based, errors told apart (moved this out of the shell).
#[test]
fn the_build_marks_only_the_named_file() {
    use super::{Diagnostic, DiagnosticLocation, Severity, marks_in};
    let d = |file: &str, line, column, severity| Diagnostic {
        severity,
        message: String::new(),
        location: Some(DiagnosticLocation {
            file: file.into(),
            line,
            column,
        }),
        rendered: String::new(),
        lint: None,
        fixes: Vec::new(),
    };
    let diags = [
        d("src/a.rs", 3, 5, Severity::Error),
        d("src/b.rs", 1, 1, Severity::Warning),
        d("src/a.rs", 1, 1, Severity::Warning),
    ];
    let root = Path::new("/ws");
    assert_eq!(
        marks_in(&diags, root, Path::new("/ws/src/a.rs")),
        vec![(2, 4, true), (0, 0, false)]
    );
    assert!(marks_in(&diags, root, Path::new("/ws/src/c.rs")).is_empty());
}

#[test]
#[cfg(windows)]
fn same_file_normalizes_drive_letter_and_separators() {
    use super::same_file;
    assert!(same_file(Path::new(r"E:\a\b.rs"), Path::new("e:/a/b.rs")));
    assert!(!same_file(Path::new(r"E:\a\b.rs"), Path::new(r"E:\a\c.rs")));
}

#[test]
fn marks_in_distinguishes_same_filename_across_crates() {
    use super::{Diagnostic, DiagnosticLocation, Severity, marks_in};
    let d = |file: &str, line, column, severity| Diagnostic {
        severity,
        message: String::new(),
        location: Some(DiagnosticLocation {
            file: file.into(),
            line,
            column,
        }),
        rendered: String::new(),
        lint: None,
        fixes: Vec::new(),
    };
    let diags = [
        d("crate1/src/lib.rs", 3, 5, Severity::Error),
        d("crate2/src/lib.rs", 7, 2, Severity::Warning),
    ];
    // cargo names files relative to the workspace root; the editor holds
    // them absolute: the two must still meet, and only for the same crate.
    let root = Path::new("/ws");
    assert_eq!(
        marks_in(&diags, root, Path::new("/ws/crate1/src/lib.rs")),
        vec![(2, 4, true)]
    );
    assert_eq!(
        marks_in(&diags, root, Path::new("/ws/crate2/src/lib.rs")),
        vec![(6, 1, false)]
    );
    assert!(marks_in(&diags, root, Path::new("/elsewhere/crate1/src/lib.rs")).is_empty());
}

#[test]
fn count_problems_or_diagnostics_lsp_and_fallback() {
    use super::count_problems_or_diagnostics;
    assert_eq!(
        count_problems_or_diagnostics(Some((3, 5)), None, "—"),
        ("3".to_string(), "5".to_string())
    );
    assert_eq!(
        count_problems_or_diagnostics(None, None, "—"),
        ("—".to_string(), "—".to_string())
    );
}

#[test]
fn note_marker_warnings_read_plainly() {
    let raw = |msg: &str| {
        format!(
            r#"{{"reason":"compiler-message","message":{{"message":{},"level":"warning","spans":[],"rendered":""}}}}"#,
            serde_json::to_string(msg).expect("json string")
        )
    };
    let style = raw("use of deprecated constant `f::NOTE_NOT_RUSTDOC_STYLE`: missing # Errors");
    let stale = raw("use of deprecated constant `f::NOTE_SIGNATURE_CHANGED`: signature changed");
    let other = raw("unused variable: `x`");
    let got: Vec<String> = [style, stale, other]
        .iter()
        .flat_map(|l| parse_diagnostics(l))
        .map(|d| d.message)
        .collect();
    assert_eq!(
        got,
        [
            "Doc note is not in rustdoc style: missing # Errors",
            "Note is out of date: signature changed",
            "unused variable: `x`",
        ]
    );
}

#[test]
fn plain_cargo_error_with_caused_by_yields_error_diagnostic() {
    let raw = "error: failed to remove file `E:\\prova-grid1c\\pg2\\target\\debug\\pg2.exe`\nCaused by:\n  Access is denied. (os error 5)\n";
    let diags = parse_diagnostics(raw);
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].severity, Severity::Error);
    assert!(diags[0].message.contains("failed to remove file"));
    assert!(diags[0].message.contains("Access is denied. (os error 5)"));
    assert_eq!(diags[0].location, None);
    assert!(diags[0].rendered.contains("Access is denied. (os error 5)"));
}

// --- which lint a finding came from (#167) --------------------------------

/// Cargo's own shape, one JSON object per line.
fn warning_line(code: &str, message: &str) -> String {
    format!(
        r#"{{"reason":"compiler-message","message":{{"level":"warning","message":"{message}","code":{{"code":"{code}"}},"spans":[]}}}}"#
    )
}

#[test]
fn a_finding_carries_the_lint_cargo_named() {
    let found = parse_diagnostics(&warning_line("clippy::needless_borrow", "this is a borrow"));

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].lint.as_deref(), Some("clippy::needless_borrow"));
}

#[test]
fn an_error_code_is_not_a_lint_and_is_not_offered_as_one() {
    // `E0308` has no level to set. Offering one would write a manifest cargo
    // refuses to parse, which breaks every other command in the IDE.
    let line = r#"{"reason":"compiler-message","message":{"level":"error","message":"mismatched types","code":{"code":"E0308"},"spans":[]}}"#;

    let found = parse_diagnostics(line);

    assert_eq!(found.len(), 1, "the error itself is still reported");
    assert_eq!(found[0].lint, None, "it was offered as a lint");
}

#[test]
fn a_message_with_no_code_at_all_has_no_lint() {
    let line = r#"{"reason":"compiler-message","message":{"level":"warning","message":"unused manifest key","spans":[]}}"#;

    let found = parse_diagnostics(line);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].lint, None);
}

#[test]
fn the_tool_is_split_out_of_the_code_the_way_the_lints_table_is_keyed() {
    // A bare name is rustc's, and the table calls that `rust`. The word
    // `rustc` is NOT a tool name the manifest takes.
    assert_eq!(
        crate::diagnostics_model::lint_of("clippy::enum_glob_use"),
        Some(("clippy", "enum_glob_use"))
    );
    assert_eq!(
        crate::diagnostics_model::lint_of("unused_imports"),
        Some(("rust", "unused_imports"))
    );
    assert_eq!(
        crate::diagnostics_model::lint_of("rustdoc::broken_intra_doc_links"),
        Some(("rustdoc", "broken_intra_doc_links"))
    );
    assert_eq!(crate::diagnostics_model::lint_of("E0308"), None);
    assert_eq!(crate::diagnostics_model::lint_of("E0600"), None);
    assert_eq!(crate::diagnostics_model::lint_of(""), None);
    assert_eq!(
        crate::diagnostics_model::lint_of("Easy"),
        Some(("rust", "Easy")),
        "a letter E and then letters is not an error code"
    );
}

#[test]
fn the_page_counts_places_per_lint_with_the_busiest_first() {
    // One row per lint, not one per place. A thousand findings of one lint is
    // ONE decision, and a list of a thousand rows hides it.
    let output = [
        warning_line("unused_imports", "a"),
        warning_line("clippy::needless_borrow", "b"),
        warning_line("clippy::needless_borrow", "c"),
        warning_line("clippy::needless_borrow", "d"),
        warning_line("unused_imports", "e"),
    ]
    .join("\n");

    let counted = crate::diagnostics_model::by_lint(&parse_diagnostics(&output));

    assert_eq!(
        counted,
        vec![
            ("clippy".to_string(), "needless_borrow".to_string(), 3),
            ("rust".to_string(), "unused_imports".to_string(), 2),
        ]
    );
}

#[test]
fn a_tie_keeps_the_order_the_findings_came_in() {
    // Five, all tied. The obvious implementation of a count is a hash map,
    // and a hash map hands them back in an order that is nobody's -- the
    // page would reshuffle between two runs over the same findings. Five
    // names make that failure near-certain rather than a coin toss.
    //
    // It does NOT prove the sort is the stable one: an unstable sort keeps
    // the order of a slice this small anyway. That guarantee comes from
    // `sort_by_key`'s own contract, not from this test.
    let output = ["epsilon", "delta", "gamma", "beta", "alpha"]
        .map(|name| warning_line(&format!("clippy::{name}"), "x"))
        .join("\n");
    let diags = parse_diagnostics(&output);

    let counted = crate::diagnostics_model::by_lint(&diags);

    let order: Vec<&str> = counted.iter().map(|(_, name, _)| name.as_str()).collect();
    assert_eq!(
        order,
        vec!["epsilon", "delta", "gamma", "beta", "alpha"],
        "the order is not the one the findings came in"
    );
    assert_eq!(counted, crate::diagnostics_model::by_lint(&diags));
}

/// A scratch crate with one unused import, outside the repository.
///
/// `[workspace]` of its own, so this workspace does not adopt it.
fn crate_with_an_unused_import(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("crawrad-finding-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("the scratch folder");
    std::fs::write(
        dir.join("src/lib.rs"),
        "use std::collections::HashMap;\n\npub fn two() -> i32 {\n    2\n}\n",
    )
    .expect("the source");
    std::fs::write(
        dir.join("Cargo.toml"),
        "[workspace]\n\n[package]\nname = \"scratch\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    )
    .expect("the manifest");
    dir
}

/// Runs `cargo check` over the crate and gives (built, stdout, everything).
fn cargo_checks(dir: &std::path::Path) -> (bool, String, String) {
    let said = std::process::Command::new("cargo")
        .args(["check", "--message-format=json", "--offline"])
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .output()
        .expect("cargo runs");
    (
        said.status.success(),
        String::from_utf8_lossy(&said.stdout).to_string(),
        String::from_utf8_lossy(&said.stderr).to_string(),
    )
}

#[test]
fn a_finding_becomes_a_setting_that_cargo_then_obeys() {
    // The whole point of #167's first two bullets, end to end. Each half
    // passes its own tests in isolation and the loop is what the person
    // actually does: see a warning, decide it is an error, and have the
    // build agree from then on -- in CI too, because it is in the manifest.
    let dir = crate_with_an_unused_import("loop");
    let manifest = dir.join("Cargo.toml");

    let (built, out, err) = cargo_checks(&dir);
    assert!(
        built,
        "the scratch crate has to build to begin with:\n{err}"
    );

    // 1. The finding says which lint it is.
    let found = parse_diagnostics(&out);
    let counted = crate::diagnostics_model::by_lint(&found);
    assert!(
        counted
            .iter()
            .any(|(tool, name, _)| tool == "rust" && name == "unused_imports"),
        "cargo did not report the unused import as a lint. Counted {counted:?}"
    );

    // 2. That name goes straight into the table.
    let text = std::fs::read_to_string(&manifest).expect("read");
    let mut lints = crate::lints::Lints::of_manifest(&text).expect("the manifest parses");
    lints
        .set("rust", "unused_imports", crate::lints::Level::Deny, None)
        .expect("set");
    std::fs::write(&manifest, lints.written()).expect("write");

    // 3. And cargo obeys it, with nothing else told to.
    let (still_built, out, err) = cargo_checks(&dir);
    assert!(
        !still_built,
        "cargo built a crate whose manifest denies the lint it had just reported:\n{err}"
    );
    // The same finding, now an ERROR. Stronger than reading the summary:
    // the loop changed what cargo says about that one lint, and the stderr
    // summary would be the same whatever had failed.
    let now = parse_diagnostics(&out);
    let same = now
        .iter()
        .find(|diag| diag.lint.as_deref() == Some("unused_imports"))
        .expect("the same lint, in the same place");
    assert_eq!(
        same.severity,
        Severity::Error,
        "it still comes back as a warning:\n{}",
        same.rendered
    );

    let _ = std::fs::remove_dir_all(&dir);
}

// --- the quick fix (#167) -------------------------------------------------

use crate::diagnostics_model::{Edit, applied};

/// A finding with one child that offers a fix, in cargo's own shape.
fn with_fix(spans: &str, offer: &str) -> String {
    format!(
        r#"{{"reason":"compiler-message","message":{{"level":"warning","message":"m","code":{{"code":"clippy::x"}},"spans":[],"children":[{{"level":"help","message":"{offer}","spans":[{spans}]}}]}}}}"#
    )
}

/// One span of a suggestion.
fn span(from: usize, to: usize, replacement: &str, how: &str) -> String {
    format!(
        r#"{{"file_name":"src/lib.rs","line_start":1,"column_start":1,"is_primary":true,"byte_start":{from},"byte_end":{to},"suggested_replacement":"{replacement}","suggestion_applicability":"{how}"}}"#
    )
}

#[test]
fn a_fix_carries_every_edit_of_it_because_half_of_one_does_not_compile() {
    // `clippy::needless_return` moves the expression AND deletes the
    // semicolon. One without the other is code that will not build.
    let line = with_fix(
        &[
            span(77, 97, "t.to_string()", "MachineApplicable"),
            span(97, 98, "", "MachineApplicable"),
        ]
        .join(","),
        "remove `return`",
    );

    let found = parse_diagnostics(&line);

    assert_eq!(found[0].fixes.len(), 1, "two edits, one offer");
    assert_eq!(found[0].fixes[0].edits.len(), 2);
    assert!(found[0].fixes[0].sure);
    assert_eq!(found[0].fixes[0].what, "remove `return`");
}

#[test]
fn a_child_with_no_replacement_is_a_note_and_not_an_offer() {
    // Cargo explains which lint fired and where it was switched on through
    // the same list of children. Offering those as fixes would put two
    // buttons on every finding that do nothing.
    let line = concat!(
        r#"{"reason":"compiler-message","message":{"level":"warning","message":"m","#,
        r#""code":{"code":"unused_imports"},"spans":[],"children":[{"level":"note","#,
        r#""message":"`#[warn(unused_imports)]` on by default","spans":[]}]}}"#
    );

    let found = parse_diagnostics(line);

    assert!(found[0].fixes.is_empty(), "{:?}", found[0].fixes);
}

#[test]
fn a_fix_cargo_is_not_sure_of_is_read_but_not_marked_sure() {
    // `HasPlaceholders` writes `todo!()` into their code. It is an offer to
    // READ, and the flag is what lets the panel tell the two apart.
    let line = with_fix(&span(0, 4, "todo!()", "HasPlaceholders"), "write it");

    let found = parse_diagnostics(&line);

    assert_eq!(found[0].fixes.len(), 1, "it is still shown");
    assert!(!found[0].fixes[0].sure);
}

#[test]
fn one_sure_edit_beside_an_unsure_one_is_not_a_sure_fix() {
    let line = with_fix(
        &[
            span(0, 4, "a", "MachineApplicable"),
            span(5, 9, "b", "MaybeIncorrect"),
        ]
        .join(","),
        "half of this is a guess",
    );

    let found = parse_diagnostics(&line);

    assert!(
        !found[0].fixes[0].sure,
        "a fix is only sure when every part of it is"
    );
}

fn edit(from: usize, to: usize, replacement: &str) -> Edit {
    Edit {
        file: std::path::PathBuf::from("src/lib.rs"),
        from,
        to,
        replacement: replacement.to_string(),
    }
}

#[test]
fn two_edits_are_made_back_to_front_so_the_second_lands_where_it_should() {
    // THE one. An edit earlier in the file moves every byte after it, so
    // applying them in the order cargo lists them puts the second cut in the
    // wrong place -- and the longer the first replacement, the further off.
    let text = "alpha and omega";

    let out =
        applied(text, &[edit(0, 5, "FIRSTWORD"), edit(10, 15, "LASTWORD")]).expect("both apply");

    assert_eq!(out, "FIRSTWORD and LASTWORD");
}

#[test]
fn an_edit_after_an_accent_lands_on_the_right_bytes() {
    // What byte offsets are FOR. A column is counted in characters, so
    // taking the column would cut two bytes early in this very string.
    let text = "café — olá and omega";
    let at = text.find("omega").expect("it is in there");

    let out = applied(text, &[edit(at, at + 5, "OMEGA")]).expect("it applies");

    assert_eq!(out, "café — olá and OMEGA");
}

#[test]
fn an_edit_that_falls_inside_a_character_is_refused_rather_than_panicking() {
    // Slicing a string off a character boundary PANICS. A stale build that
    // offered bytes from an older version of the file must not take the IDE
    // down with it.
    let text = "café";
    let inside = 4; // the second byte of `é`

    let said = applied(text, &[edit(inside, 5, "e")]).expect_err("it has to refuse");

    assert!(said.contains("inside a character"), "said {said:?}");
}

#[test]
fn an_edit_past_the_end_of_the_file_is_refused_and_says_to_build_again() {
    let said = applied("short", &[edit(0, 500, "x")]).expect_err("it has to refuse");

    assert!(said.contains("Build again"), "said {said:?}");
}

#[test]
fn two_edits_over_the_same_text_are_refused_instead_of_corrupting_it() {
    let said = applied("alpha and omega", &[edit(0, 9, "x"), edit(6, 15, "y")])
        .expect_err("it has to refuse");

    assert!(said.contains("same text"), "said {said:?}");
}

#[test]
fn edits_that_merely_touch_are_both_made() {
    // `0..5` and `5..9` do not overlap: the first is up to byte 5, the
    // second from byte 5. Refusing these would refuse `needless_return`,
    // whose two spans touch exactly like this.
    let out = applied("alpha and", &[edit(0, 5, "A"), edit(5, 9, "B")]).expect("both apply");

    assert_eq!(out, "AB");
}

#[test]
fn no_edits_leaves_the_text_alone() {
    assert_eq!(applied("untouched", &[]).expect("fine"), "untouched");
}

#[test]
fn a_fix_cargo_offered_really_does_remove_the_warning() {
    // The loop, again, and for the fix this time: read the offer, make it
    // with our own code, and ask cargo whether the finding is gone. A model
    // that computed plausible edits would pass every test above.
    let dir = crate_with_an_unused_import("fix");
    let source = dir.join("src/lib.rs");

    let (_, out, err) = cargo_checks(&dir);
    let found = parse_diagnostics(&out);
    let fix = found
        .iter()
        .filter(|diag| diag.lint.as_deref() == Some("unused_imports"))
        .flat_map(|diag| diag.fixes.iter())
        .find(|fix| fix.sure)
        .cloned();
    let fix = match fix {
        Some(fix) => fix,
        None => panic!("cargo offered no sure fix for the unused import:\n{err}"),
    };

    let text = std::fs::read_to_string(&source).expect("read");
    let fixed = applied(&text, &fix.edits).expect("the edits apply");
    assert!(
        !fixed.contains("HashMap"),
        "the import is still there after the fix:\n{fixed}"
    );
    std::fs::write(&source, &fixed).expect("write");

    let (built, out, err) = cargo_checks(&dir);
    assert!(
        built,
        "the crate stopped building after its own fix:\n{err}"
    );
    let still = parse_diagnostics(&out);
    assert!(
        !still
            .iter()
            .any(|diag| diag.lint.as_deref() == Some("unused_imports")),
        "cargo still reports the import it offered to remove"
    );

    let _ = std::fs::remove_dir_all(&dir);
}
