//! Tests for `crawrad lint` structural rules (`crawrad-rules.toml`).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use super::*;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempCrate {
    root: PathBuf,
}

impl TempCrate {
    fn new(label: &str) -> Self {
        let n = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let root = std::env::temp_dir().join(format!("crawrad_lint_rules_{label}_{pid}_{n}"));
        std::fs::create_dir_all(root.join("src")).expect("create temp crate dir");
        std::fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"fake\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )
        .expect("write Cargo.toml");
        Self { root }
    }

    fn write(&self, rel: &str, content: &str) {
        let path = self.root.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create parent dir");
        }
        std::fs::write(path, content).expect("write test file");
    }
}

impl Drop for TempCrate {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
fn macro_rule_ignores_comments_and_string_literals() {
    let krate = TempCrate::new("macro");
    krate.write(
        "src/lib.rs",
        r#"pub fn demo() {
    // println!("in line comment");
    /* println!("in block comment"); */
    let _s = "println!(\"x\")";
    println!("x");
}
"#,
    );
    let rules = parse_rules(
        r#"
[[rule]]
id = "team::no_println"
level = "warn"
message = "use the logger, not println!"
macro = "println"
"#,
    )
    .expect("valid rules");

    let findings = check(&krate.root, &rules).expect("check");
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].file, "src/lib.rs");
    assert_eq!(findings[0].line, 5);
    assert_eq!(findings[0].level, "warning");
    assert_eq!(findings[0].lint, "team::no_println");
    assert_eq!(findings[0].message, "use the logger, not println!");
}

#[test]
fn call_rule_matches_written_path_suffix() {
    let krate = TempCrate::new("call");
    krate.write(
        "src/lib.rs",
        r#"use std::process::exit;

pub fn demo(flag: bool) {
    if flag {
        std::process::exit(1);
    }
    process::exit(1);
    exit(1);
}
"#,
    );

    let qualified_rules = parse_rules(
        r#"
[[rule]]
id = "team::no_exit"
level = "deny"
message = "do not exit the process"
call = "process::exit"
"#,
    )
    .expect("valid rules");

    let qualified = check(&krate.root, &qualified_rules).expect("check");
    let lines: Vec<usize> = qualified.iter().map(|f| f.line).collect();
    assert_eq!(lines, vec![5, 7], "{qualified:?}");
    assert_eq!(qualified[0].level, "error");

    let bare_rules = parse_rules(
        r#"
[[rule]]
id = "team::no_bare_exit"
level = "warn"
message = "do not call exit"
call = "exit"
"#,
    )
    .expect("valid rules");

    let bare = check(&krate.root, &bare_rules).expect("check");
    let bare_lines: Vec<usize> = bare.iter().map(|f| f.line).collect();
    assert_eq!(bare_lines, vec![5, 7, 8], "{bare:?}");
}

#[test]
fn method_rule_finds_direct_and_std_macro_calls_but_not_free_functions() {
    let krate = TempCrate::new("method");
    krate.write(
        "src/lib.rs",
        r#"fn unwrap(v: i32) -> i32 {
    v
}

pub fn demo(x: Option<i32>, a: Option<i32>) -> Vec<i32> {
    let _y = unwrap(1);
    let _z = x.unwrap();
    vec![a.unwrap()]
}
"#,
    );

    let rules = parse_rules(
        r#"
[[rule]]
id = "team::no_unwrap"
level = "warn"
message = "handle errors instead of unwrap"
method = "unwrap"
"#,
    )
    .expect("valid rules");

    let findings = check(&krate.root, &rules).expect("check");
    let lines: Vec<usize> = findings.iter().map(|f| f.line).collect();
    assert_eq!(lines, vec![7, 8], "{findings:?}");
}

#[test]
fn type_rule_matches_written_type_paths() {
    let krate = TempCrate::new("type");
    krate.write(
        "src/lib.rs",
        r#"use std::collections::HashMap;

pub fn demo() {
    let _m: HashMap<u8, u8> = HashMap::new();
}

pub fn accept(_m: std::collections::HashMap<u8, u8>) {}
"#,
    );

    let rules = parse_rules(
        r#"
[[rule]]
id = "team::no_hashmap"
level = "warn"
message = "use BTreeMap instead"
type = "HashMap"
"#,
    )
    .expect("valid rules");

    let findings = check(&krate.root, &rules).expect("check");
    let lines: Vec<usize> = findings.iter().map(|f| f.line).collect();
    assert_eq!(lines, vec![4, 7], "{findings:?}");
}

#[test]
fn use_rule_walks_simple_grouped_and_glob_imports() {
    let krate = TempCrate::new("use");
    krate.write(
        "src/lib.rs",
        r#"use std::sync::Mutex;
use std::sync::{Arc, Mutex as StdMutex};
use std::sync::*;
use std::sync::Arc as OnlyArc;
"#,
    );

    let rules = parse_rules(
        r#"
[[rule]]
id = "team::no_mutex"
level = "warn"
message = "avoid std::sync::Mutex"
use = "std::sync::Mutex"
"#,
    )
    .expect("valid rules");

    let findings = check(&krate.root, &rules).expect("check");
    let lines: Vec<usize> = findings.iter().map(|f| f.line).collect();
    assert_eq!(lines, vec![1, 2, 3], "{findings:?}");
}

#[test]
fn paths_and_except_filter_files() {
    let krate = TempCrate::new("globs");
    krate.write("src/lib.rs", "pub fn a() { println!(\"a\"); }\n");
    krate.write("src/bin/cli.rs", "fn main() { println!(\"b\"); }\n");
    krate.write("tests/it.rs", "#[test] fn t() { println!(\"c\"); }\n");

    let rules = parse_rules(
        r#"
[[rule]]
id = "team::no_println"
level = "warn"
message = "use the logger"
macro = "println"
paths = ["src/**"]
except = ["src/bin/**"]
"#,
    )
    .expect("valid rules");

    let findings = check(&krate.root, &rules).expect("check");
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].file, "src/lib.rs");
}

#[test]
fn parse_rules_refuses_invalid_definitions_and_drops_allow() {
    let missing_id = parse_rules(
        r#"
[[rule]]
level = "warn"
message = "msg"
macro = "println"
"#,
    )
    .unwrap_err();
    assert!(missing_id.contains("#0"), "{missing_id}");

    let bad_id = parse_rules(
        r#"
[[rule]]
id = "no_namespace"
level = "warn"
message = "msg"
macro = "println"
"#,
    )
    .unwrap_err();
    assert!(bad_id.contains("no_namespace"), "{bad_id}");

    let missing_message = parse_rules(
        r#"
[[rule]]
id = "team::no_msg"
level = "warn"
macro = "println"
"#,
    )
    .unwrap_err();
    assert!(
        missing_message.contains("team::no_msg"),
        "{missing_message}"
    );

    let bad_level = parse_rules(
        r#"
[[rule]]
id = "team::bad_lvl"
level = "forbid"
message = "msg"
macro = "println"
"#,
    )
    .unwrap_err();
    assert!(bad_level.contains("team::bad_lvl"), "{bad_level}");

    let zero_patterns = parse_rules(
        r#"
[[rule]]
id = "team::no_pat"
level = "warn"
message = "msg"
"#,
    )
    .unwrap_err();
    assert!(zero_patterns.contains("team::no_pat"), "{zero_patterns}");

    let two_patterns = parse_rules(
        r#"
[[rule]]
id = "team::two_pats"
level = "warn"
message = "msg"
macro = "println"
method = "unwrap"
"#,
    )
    .unwrap_err();
    assert!(two_patterns.contains("team::two_pats"), "{two_patterns}");

    let empty_pattern = parse_rules(
        r#"
[[rule]]
id = "team::empty_pat"
level = "warn"
message = "msg"
call = "   "
"#,
    )
    .unwrap_err();
    assert!(empty_pattern.contains("team::empty_pat"), "{empty_pattern}");

    let allowed = parse_rules(
        r#"
[[rule]]
id = "team::disabled"
level = "allow"
message = "msg"
macro = "println"
"#,
    )
    .expect("allow rule parses cleanly");
    assert!(allowed.is_empty());
}

#[test]
fn unparseable_rust_file_is_skipped() {
    let krate = TempCrate::new("bad_rust");
    krate.write("src/broken.rs", "fn broken( { not valid rust\n");
    krate.write("src/ok.rs", "pub fn ok() { println!(\"hi\"); }\n");

    let rules = parse_rules(
        r#"
[[rule]]
id = "team::no_println"
level = "warn"
message = "use the logger"
macro = "println"
"#,
    )
    .expect("valid rules");

    let findings = check(&krate.root, &rules).expect("broken file is skipped, not an error");
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].file, "src/ok.rs");
}

#[test]
fn parse_analyzers_accepts_valid_entries_and_ignores_rules() {
    let toml = r#"
[[rule]]
id = "team::no_println"
level = "warn"
message = "use the logger"
macro = "println"

[[analyzer]]
name = "company"
command = ["company-lint", "--sarif"]
output = "target/company.sarif"

[[analyzer]]
name = "extra_tool-2"
command = ["extra-lint"]
"#;

    let analyzers = parse_analyzers(toml).expect("valid analyzers");
    assert_eq!(analyzers.len(), 2);
    assert_eq!(
        analyzers[0],
        Analyzer {
            name: "company".to_string(),
            command: vec!["company-lint".to_string(), "--sarif".to_string()],
            output: Some("target/company.sarif".to_string()),
        }
    );
    assert_eq!(
        analyzers[1],
        Analyzer {
            name: "extra_tool-2".to_string(),
            command: vec!["extra-lint".to_string()],
            output: None,
        }
    );

    let rules = parse_rules(toml).expect("parse_rules ignores [[analyzer]]");
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].id, "team::no_println");
}

#[test]
fn parse_analyzers_refuses_invalid_definitions() {
    let missing_name = parse_analyzers(
        r#"
[[analyzer]]
command = ["tool"]
"#,
    )
    .expect_err("missing name");
    assert!(missing_name.contains("missing `name`"), "{missing_name}");

    let empty_name = parse_analyzers(
        r#"
[[analyzer]]
name = "   "
command = ["tool"]
"#,
    )
    .expect_err("empty name");
    assert!(empty_name.contains("missing `name`"), "{empty_name}");

    for bad in ["Company", "my tool", "my::tool", "---"] {
        let err = parse_analyzers(&format!(
            r#"
[[analyzer]]
name = "{bad}"
command = ["tool"]
"#
        ))
        .expect_err("invalid name");
        assert!(err.contains(bad), "{err}");
    }

    let missing_cmd = parse_analyzers(
        r#"
[[analyzer]]
name = "company"
"#,
    )
    .expect_err("missing command");
    assert!(missing_cmd.contains("company"), "{missing_cmd}");

    let empty_cmd = parse_analyzers(
        r#"
[[analyzer]]
name = "company"
command = []
"#,
    )
    .expect_err("empty command");
    assert!(empty_cmd.contains("company"), "{empty_cmd}");
}
