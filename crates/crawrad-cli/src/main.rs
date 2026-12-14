//! # `crawrad-manifest`: a component package's `manifest.json`, without compiling
//!
//! `crawrad-manifest [--check] [PATH]` reads the Rust source of the component
//! package at `PATH` and writes, or checks, its `manifest.json`.
//!
//! The note commands live in the public `crawrad` crate (#263). This one stays
//! in the repository because the crates it reads components with are not on
//! crates.io.

// No `unsafe`, and the compiler guarantees it, as in every crate of this house.
#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use crawrad_cli::{MANIFEST_FILE, assemble, first_difference, same_file};

const USAGE: &str = "\
crawrad-manifest — a component package's manifest.json, without compiling

USAGE:
    crawrad-manifest [--check] [PATH]

    Writes PATH/manifest.json from the Rust source of the component package
    at PATH (default: the current directory). Nothing is compiled.

OPTIONS:
    --check     Do not write; exit 1 when the file does not match the source.

The note commands are in the `crawrad` command: cargo install crawrad
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();

    match refs.as_slice() {
        ["-h"] | ["--help"] | ["help"] => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        rest => manifest(rest),
    }
}

fn manifest(args: &[&str]) -> ExitCode {
    let mut check = false;
    let mut path: Option<&str> = None;
    for a in args {
        match *a {
            "--check" => check = true,
            other if other.starts_with('-') => {
                eprintln!("crawrad-manifest: unknown option `{other}`\n\n{USAGE}");
                return ExitCode::FAILURE;
            }
            other => path = Some(other),
        }
    }
    let root = PathBuf::from(path.unwrap_or("."));

    let written = match assemble(&root) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("crawrad-manifest: {e}");
            return ExitCode::FAILURE;
        }
    };

    let target = root.join(MANIFEST_FILE);
    if !check {
        return match std::fs::write(&target, &written) {
            Ok(()) => {
                println!("crawrad-manifest: wrote {}", target.display());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("crawrad-manifest: cannot write {}: {e}", target.display());
                ExitCode::FAILURE
            }
        };
    }

    match std::fs::read_to_string(&target) {
        Err(e) => {
            eprintln!("crawrad-manifest: cannot read {}: {e}", target.display());
            ExitCode::FAILURE
        }
        Ok(found) if same_file(&found, &written) => {
            println!("crawrad-manifest: {} is up to date", target.display());
            ExitCode::SUCCESS
        }
        Ok(found) => {
            eprintln!(
                "crawrad-manifest: {} does not match the Rust source.",
                target.display()
            );
            if let Some(line) = first_difference(&found, &written) {
                eprintln!("{line}");
            }
            eprintln!("Run `crawrad-manifest` to rewrite it.");
            ExitCode::FAILURE
        }
    }
}
