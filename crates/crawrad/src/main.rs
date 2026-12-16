//! # `crawrad`: the notes behind `#[note]`, from the command line
//!
//! - `crawrad note new <ID> [--internal] [--title TITLE] [PATH]`: writes a new note with its front matter.
//! - `crawrad note [--check] [--missing] [--links] [PATH]`: reports every note, orphan notes, dangling
//!   anchors, kind mismatches and stale signatures, or lists undocumented public items with `--missing`.
//!   With `--links`, also runs cargo doc and reports broken intra-doc links mapped to their notes.
//! - `crawrad note inline [--check] [PATH]`: inlines doc notes back into the source as `///` lines.
//! - `crawrad note extract [--dry-run] [--all] [PATH]`: turns `///` doc comments into notes and anchors.

// No `unsafe`, and the compiler guarantees it, as in every crate of this house.
#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use crawrad::{
    broken_links, create_note, extract_notes, inline_notes, lint_baseline,
    lint_with_rules_reporting, missing_docs, resign_notes, scan_notes,
};
use crawrad_note_format::NoteKind;

const USAGE: &str = "\
crawrad — the notes behind #[crawrad_note::note], from the command line

USAGE:
    crawrad note new <ID> [--internal] [--title TITLE] [PATH]
    crawrad note [--check] [--missing] [--links] [--resign] [PATH]
    crawrad note inline [--check] [PATH]
    crawrad note extract [--dry-run] [--all] [PATH]
    crawrad lint [--check] [--update-baseline] [PATH]

PATH is the crate folder, the one with Cargo.toml (default: .).

COMMANDS:
    note new     Writes PATH/.crawrad/notes/<ID>.md with its front matter filled
                 in, and prints the #[crawrad_note::note(\"<ID>\")] anchor to put
                 on the item. A doc note by default; --internal for one that
                 never becomes rustdoc. Never overwrites a note.

    note         Scans PATH/.crawrad/notes/*.md and the .rs files under PATH/src,
                 tests, examples and benches, reporting anchors, orphan notes,
                 dangling anchors, kind mismatches and stale signatures without
                 compiling anything. --resign writes each stale note's
                 signature line again from the item as it is now.

    note inline  Inlines doc notes back into the Rust source as `///` doc
                 comments and removes their #[note] anchors.

    note extract Turns /// doc comments under PATH/src into doc notes under
                 .crawrad/notes/ and leaves #[note] anchors in the source.
                 Private items need a one-sentence summary; public items also
                 the rustdoc sections. Run `cargo fmt` afterwards: the added
                 `use crawrad_note::note;` follows the file's last `use`.

    lint         Runs cargo clippy, which obeys the package's [lints] table,
                 lists each finding and counts them by lint. A crawrad-rules.toml
                 next to Cargo.toml adds the team's own rules (macro, call,
                 method, type, use), checked on the syntax tree. [[analyzer]]
                 entries in the same file run external tools that report SARIF.
                 With --check, exits 1 when anything was found: the step for CI.
                 With a lint-baseline.json in PATH, only findings not in it are
                 listed and count for --check; --update-baseline writes the
                 file from today's findings.

OPTIONS:
    --all       Extract docs even when they fail rustdoc style conventions.
    --check     Do not write or modify files. Exit 1 on discrepancy or error.
                With --links, broken links in notes fail; links in /// do not.
    --dry-run   Do not write or modify files; report what would be done.
    --internal  (note new) An internal note: context for readers of the code.
    --links     Also run cargo doc and report broken intra-doc links.
    --missing   List public items without documentation under PATH/src.
    --title     (note new) The note's title (default: the ID).
    --update-baseline
                (lint) Write lint-baseline.json from today's findings.
    --version   Print the version.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();

    match refs.as_slice() {
        [] | ["-h"] | ["--help"] | ["help"] => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        ["-V"] | ["--version"] => {
            println!("crawrad {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        ["note", rest @ ..] => note(rest),
        ["lint", rest @ ..] => run_lint(rest),
        [other, ..] => {
            eprintln!("crawrad: `{other}` is not a command\n\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn note(args: &[&str]) -> ExitCode {
    match args.first() {
        Some(&"new") => return note_new(&args[1..]),
        Some(&"inline") => return note_inline(&args[1..]),
        Some(&"extract") => return note_extract(&args[1..]),
        _ => {}
    }

    let mut check = false;
    let mut missing = false;
    let mut links = false;
    let mut resign = false;
    let mut path: Option<&str> = None;
    for a in args {
        match *a {
            "--check" => check = true,
            "--missing" => missing = true,
            "--links" => links = true,
            "--resign" => resign = true,
            other if other.starts_with('-') => {
                eprintln!("crawrad note: unknown option `{other}`\n\n{USAGE}");
                return ExitCode::FAILURE;
            }
            other => path = Some(other),
        }
    }

    if missing && links {
        eprintln!("crawrad note: --links cannot be used with --missing\n\n{USAGE}");
        return ExitCode::FAILURE;
    }

    let root = PathBuf::from(path.unwrap_or("."));

    if missing {
        let items = match missing_docs(&root) {
            Ok(items) => items,
            Err(e) => {
                eprintln!("crawrad note: {e}");
                return ExitCode::FAILURE;
            }
        };

        for item in &items {
            let rel = item.file.to_string_lossy().replace('\\', "/");
            println!(
                "{rel}:{}: missing docs for {} {}",
                item.line, item.kind, item.name
            );
        }

        if items.is_empty() {
            println!("All public items are documented.");
        } else {
            println!("{} public items without documentation", items.len());
        }

        if check && !items.is_empty() {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        }
    } else {
        let report = match scan_notes(&root) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("crawrad note: {e}");
                return ExitCode::FAILURE;
            }
        };

        print!("{report}");
        if resign {
            match resign_notes(&root, &report.stale) {
                Ok(n) => println!("\nre-signed {n} note(s)"),
                Err(e) => {
                    eprintln!("crawrad note: {e}");
                    return ExitCode::FAILURE;
                }
            }
        }

        let note_links_failed = if links {
            let broken = match broken_links(&root) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("crawrad note: {e}");
                    return ExitCode::FAILURE;
                }
            };

            if !broken.is_empty() {
                println!("\nbroken intra-doc links:");
                for b in &broken {
                    if let Some(id) = &b.note {
                        println!("  {}:{}: {} (note {id})", b.file, b.line, b.message);
                    } else {
                        println!("  {}:{}: {}", b.file, b.line, b.message);
                    }
                }
            }

            broken.iter().any(|b| b.note.is_some())
        } else {
            false
        };

        if check && (report.has_problems() || note_links_failed) {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        }
    }
}

fn run_lint(args: &[&str]) -> ExitCode {
    let mut check = false;
    let mut update_baseline = false;
    let mut path: Option<&str> = None;
    for a in args {
        match *a {
            "--check" => check = true,
            "--update-baseline" => update_baseline = true,
            other if other.starts_with('-') => {
                eprintln!("crawrad lint: unknown option `{other}`\n\n{USAGE}");
                return ExitCode::FAILURE;
            }
            other => path = Some(other),
        }
    }

    if check && update_baseline {
        eprintln!("crawrad lint: --check cannot be used with --update-baseline\n\n{USAGE}");
        return ExitCode::FAILURE;
    }

    let root = PathBuf::from(path.unwrap_or("."));

    if update_baseline {
        let (report, ran) = match lint_with_rules_reporting(&root) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("crawrad lint: {e}");
                return ExitCode::FAILURE;
            }
        };
        for line in ran {
            eprintln!("{line}");
        }
        let baseline = lint_baseline::Baseline::from_report(&report, lint_baseline::code_in(&root));
        let written = match lint_baseline::write(&root, &baseline) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("crawrad lint: {e}");
                return ExitCode::FAILURE;
            }
        };
        let shown = match path {
            None | Some(".") => lint_baseline::BASELINE_FILE.to_string(),
            Some(_) => written.display().to_string(),
        };
        println!("wrote {shown}: {} findings", baseline.len());
        return ExitCode::SUCCESS;
    }

    let baseline = match lint_baseline::read(&root) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("crawrad lint: {e}");
            return ExitCode::FAILURE;
        }
    };

    let (report, ran) = match lint_with_rules_reporting(&root) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("crawrad lint: {e}");
            return ExitCode::FAILURE;
        }
    };
    for line in ran {
        eprintln!("{line}");
    }

    if let Some(baseline) = baseline {
        let comparison = baseline.compare(&report, lint_baseline::code_in(&root));
        print!("{}", lint_baseline::format_comparison(&comparison));
        if check && !comparison.new.is_empty() {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        }
    } else {
        print!("{report}");
        if check && !report.findings.is_empty() {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        }
    }
}

fn note_new(args: &[&str]) -> ExitCode {
    let mut kind = NoteKind::Doc;
    let mut title: Option<&str> = None;
    let mut positional: Vec<&str> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match *a {
            "--internal" => kind = NoteKind::Internal,
            "--title" => match it.next() {
                Some(t) => title = Some(t),
                None => {
                    eprintln!("crawrad note new: --title needs a value\n\n{USAGE}");
                    return ExitCode::FAILURE;
                }
            },
            other if other.starts_with('-') => {
                eprintln!("crawrad note new: unknown option `{other}`\n\n{USAGE}");
                return ExitCode::FAILURE;
            }
            other => positional.push(other),
        }
    }
    let (id, path) = match positional.as_slice() {
        [id] => (*id, "."),
        [id, path] => (*id, *path),
        [] => {
            eprintln!("crawrad note new: which note? give its id\n\n{USAGE}");
            return ExitCode::FAILURE;
        }
        _ => {
            eprintln!("crawrad note new: expected <ID> [PATH]\n\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };

    let created = match create_note(&PathBuf::from(path), id, kind, title) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("crawrad note new: {e}");
            return ExitCode::FAILURE;
        }
    };

    println!("crawrad: wrote {}", created.path.display());
    println!(
        "Put the anchor on the item it documents:\n\n    {}\n",
        created.anchor
    );
    if !created.has_dependency {
        println!("The crate does not depend on crawrad-note yet: cargo add crawrad-note");
    }
    ExitCode::SUCCESS
}

fn note_inline(args: &[&str]) -> ExitCode {
    let mut check = false;
    let mut path: Option<&str> = None;
    for a in args {
        match *a {
            "--check" => check = true,
            other if other.starts_with('-') => {
                eprintln!("crawrad note inline: unknown option `{other}`\n\n{USAGE}");
                return ExitCode::FAILURE;
            }
            other => path = Some(other),
        }
    }
    let root = PathBuf::from(path.unwrap_or("."));

    let report = match inline_notes(&root, !check) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("crawrad note inline: {e}");
            return ExitCode::FAILURE;
        }
    };

    for i in &report.inlined {
        println!("{}:{}: inlined {}", i.file, i.line, i.id);
    }
    for s in &report.skipped {
        println!("{}:{}: skipped {}: {}", s.file, s.line, s.id, s.reason);
    }

    let n = report.inlined.len();
    let m = report.skipped.len();
    if check {
        println!("{n} notes would be inlined, {m} skipped");
    } else {
        println!("{n} notes inlined, {m} skipped");
        if n > 0 {
            println!("The crate may now drop its crawrad-note dependency if no #[note] remains.");
        }
    }

    ExitCode::SUCCESS
}

fn note_extract(args: &[&str]) -> ExitCode {
    let mut dry_run = false;
    let mut all = false;
    let mut path: Option<&str> = None;
    for a in args {
        match *a {
            "--dry-run" => dry_run = true,
            "--all" => all = true,
            other if other.starts_with('-') => {
                eprintln!("crawrad note extract: unknown option `{other}`\n\n{USAGE}");
                return ExitCode::FAILURE;
            }
            other => path = Some(other),
        }
    }
    let root = PathBuf::from(path.unwrap_or("."));

    let report = match extract_notes(&root, !dry_run, all) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("crawrad note extract: {e}");
            return ExitCode::FAILURE;
        }
    };

    for e in &report.extracted {
        println!(
            "{}:{}: extracted {} -> .crawrad/notes/{}.md",
            e.file, e.line, e.item, e.id
        );
    }
    for s in &report.skipped {
        println!(
            "{}:{}: kept /// on {}: {}",
            s.file, s.line, s.item, s.reason
        );
    }

    let n = report.extracted.len();
    let m = report.skipped.len();
    if dry_run {
        println!("would have {n} extracted, {m} kept");
    } else {
        println!("{n} extracted, {m} kept");
    }
    if report.cargo_toml_changed && !dry_run {
        println!("Cargo.toml: added crawrad-note");
    }

    ExitCode::SUCCESS
}
