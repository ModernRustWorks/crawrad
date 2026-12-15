//! Team-defined structural lint rules for `crawrad lint` (#274).
//!
//! Reads [`RULES_FILE`] (`crawrad-rules.toml`) next to `Cargo.toml` and walks
//! each `.rs` file's syntax tree (`syn`) under `src`, `tests`, `examples`, and
//! `benches`. Text inside comments or string literals is never matched.
//!
//! ## Matching rules and limits
//!
//! - `macro = "println"`: matches a macro invocation whose path ends with those
//!   segments (`println!` matches `println` and `std::println`; `std::println`
//!   matches only when the written path ends with `std::println`).
//! - `call = "process::exit"`: matches a function-call expression (`Expr::Call`
//!   whose callee is a path) whose written path ends with those segments.
//!   **Limit**: matching inspects what is written in the source, not resolved
//!   imports — `use std::process::exit; exit(1)` is matched by `call = "exit"`,
//!   not by `call = "process::exit"`.
//! - `method = "unwrap"`: matches a method-call expression with that method name.
//! - `type = "HashMap"`: matches any `syn::TypePath` whose written path ends
//!   with those segments.
//! - `use = "std::sync::Mutex"`: walks `use` items (`UseTree`), including
//!   groups (`use std::sync::{Mutex, Arc}`) and globs (`use std::sync::*`) when
//!   the rule's path is under the glob's prefix.
//! - **Macro bodies**: macro invocations are opaque token streams to `syn`, so
//!   arbitrary macro bodies are not parsed. As a practical exception, common
//!   standard-library expression macros (`vec`, `format`, `print`, `println`,
//!   `eprint`, `eprintln`, `write`, `writeln`, `assert`, `assert_eq`,
//!   `assert_ne`, `dbg`, `panic`) are parsed as an expression or
//!   comma-separated expressions and walked when they parse, and silently
//!   skipped otherwise.

use std::path::{Path, PathBuf};

use syn::visit::Visit;

use crate::lint::Finding;

/// Default filename for structural lint rules inside a crate root.
pub const RULES_FILE: &str = "crawrad-rules.toml";

/// Standard-library macros whose arguments are expressions we try to walk.
const EXPR_MACROS: &[&str] = &[
    "vec",
    "format",
    "print",
    "println",
    "eprint",
    "eprintln",
    "write",
    "writeln",
    "assert",
    "assert_eq",
    "assert_ne",
    "dbg",
    "panic",
];

const PATTERN_KEYS: &[&str] = &["macro", "call", "method", "type", "use"];

/// What a structural rule matches in the syntax tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pattern {
    Macro(Vec<String>),
    Call(Vec<String>),
    Method(String),
    Type(Vec<String>),
    Use(Vec<String>),
}

/// One structural lint rule parsed from [`RULES_FILE`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub id: String,
    pub level: String,
    pub message: String,
    pub pattern: Pattern,
    pub paths: Vec<String>,
    pub except: Vec<String>,
}

/// One external SARIF analyzer declared in [`RULES_FILE`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Analyzer {
    pub name: String,
    pub command: Vec<String>,
    pub output: Option<String>,
}

/// Parses rules from TOML text.
///
/// # Errors
///
/// Returns an error naming the rule's `id` (or its index when `id` is missing)
/// if the TOML is invalid or a rule has a missing `id`/`message`, a malformed
/// `id` (must be `tool::name`), an unknown `level` (must be `allow`, `warn`, or
/// `deny`), zero or multiple pattern keys, or an empty pattern. Rules with
/// `level = "allow"` are dropped.
pub fn parse_rules(text: &str) -> Result<Vec<Rule>, String> {
    let root: toml::Value =
        toml::from_str(text).map_err(|e| format!("invalid {RULES_FILE}: {e}"))?;

    let Some(rule_val) = root.get("rule") else {
        return Ok(Vec::new());
    };
    let arr = rule_val
        .as_array()
        .ok_or_else(|| format!("invalid {RULES_FILE}: `rule` must be an array of tables"))?;

    let mut rules = Vec::new();
    for (idx, item) in arr.iter().enumerate() {
        let table = item
            .as_table()
            .ok_or_else(|| format!("rule #{idx}: must be a table"))?;

        let raw_id = table.get("id").and_then(|v| v.as_str()).map(str::trim);
        let label = match raw_id {
            Some(id) if !id.is_empty() => format!("rule `{id}`"),
            _ => format!("rule #{idx}"),
        };

        let id = raw_id
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("{label}: missing `id`"))?;

        if !is_valid_rule_id(id) {
            return Err(format!("{label}: `id` must be in `tool::name` form"));
        }

        let level = table
            .get("level")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .ok_or_else(|| format!("{label}: missing `level`"))?;

        if !matches!(level, "allow" | "warn" | "deny") {
            return Err(format!(
                "{label}: `level` must be `allow`, `warn`, or `deny`"
            ));
        }

        let message = table
            .get("message")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| format!("{label}: missing `message`"))?;

        let present: Vec<&str> = PATTERN_KEYS
            .iter()
            .copied()
            .filter(|k| table.contains_key(*k))
            .collect();

        if present.is_empty() {
            return Err(format!(
                "{label}: must specify one of `macro`, `call`, `method`, `type`, or `use`"
            ));
        }
        if present.len() > 1 {
            return Err(format!(
                "{label}: must specify only one of `macro`, `call`, `method`, `type`, or `use`"
            ));
        }

        let key = present[0];
        let raw_pat = table
            .get(key)
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("{label}: `{key}` must be a string"))?;

        let pattern = match key {
            "macro" => Pattern::Macro(parse_path_pattern(raw_pat, key, &label)?),
            "call" => Pattern::Call(parse_path_pattern(raw_pat, key, &label)?),
            "method" => {
                let trimmed = raw_pat.trim();
                if trimmed.is_empty() {
                    return Err(format!("{label}: empty `method` pattern"));
                }
                Pattern::Method(trimmed.to_string())
            }
            "type" => Pattern::Type(parse_path_pattern(raw_pat, key, &label)?),
            "use" => Pattern::Use(parse_path_pattern(raw_pat, key, &label)?),
            _ => unreachable!(),
        };

        let paths = parse_string_list(table, "paths", &label)?;
        let except = parse_string_list(table, "except", &label)?;

        if level != "allow" {
            rules.push(Rule {
                id: id.to_string(),
                level: level.to_string(),
                message: message.to_string(),
                pattern,
                paths,
                except,
            });
        }
    }

    Ok(rules)
}

/// Reads and parses [`RULES_FILE`] from `root`.
///
/// Returns an empty list if the file does not exist.
///
/// # Errors
///
/// Returns an error if the file exists but cannot be read or fails [`parse_rules`].
pub fn read_rules(root: &Path) -> Result<Vec<Rule>, String> {
    let path = root.join(RULES_FILE);
    match std::fs::read_to_string(&path) {
        Ok(text) => parse_rules(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("cannot read {}: {e}", path.display())),
    }
}

/// Parses external `[[analyzer]]` entries from TOML text.
///
/// Ignores `[[rule]]` entries.
///
/// # Errors
///
/// Returns an error naming the analyzer (or its index when `name` is missing)
/// if the TOML is invalid or an analyzer has a missing/empty `name`, a `name`
/// that is not a lowercase word with `_`/`-`, an empty or missing `command`, or
/// an invalid `output`.
pub fn parse_analyzers(text: &str) -> Result<Vec<Analyzer>, String> {
    let root: toml::Value =
        toml::from_str(text).map_err(|e| format!("invalid {RULES_FILE}: {e}"))?;

    let Some(analyzer_val) = root.get("analyzer") else {
        return Ok(Vec::new());
    };
    let arr = analyzer_val
        .as_array()
        .ok_or_else(|| format!("invalid {RULES_FILE}: `analyzer` must be an array of tables"))?;

    let mut analyzers = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        let table = item
            .as_table()
            .ok_or_else(|| format!("analyzer #{idx}: must be a table"))?;

        let raw_name = table.get("name").and_then(|v| v.as_str()).map(str::trim);
        let label = match raw_name {
            Some(name) if !name.is_empty() => format!("analyzer `{name}`"),
            _ => format!("analyzer #{idx}"),
        };

        let name = raw_name
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("{label}: missing `name`"))?;

        if !is_valid_analyzer_name(name) {
            return Err(format!(
                "{label}: `name` must be a lowercase word with `_` or `-`"
            ));
        }

        if !table.contains_key("command") {
            return Err(format!("{label}: missing `command`"));
        }
        let command = parse_string_list(table, "command", &label)?;
        if command.is_empty() || command[0].trim().is_empty() {
            return Err(format!("{label}: `command` must not be empty"));
        }

        let output = match table.get("output") {
            None => None,
            Some(v) => {
                let s = v
                    .as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| format!("{label}: `output` must be a non-empty string"))?;
                Some(s.to_string())
            }
        };

        analyzers.push(Analyzer {
            name: name.to_string(),
            command,
            output,
        });
    }

    Ok(analyzers)
}

/// Reads and parses `[[analyzer]]` entries from [`RULES_FILE`] in `root`.
///
/// Returns an empty list if the file does not exist.
///
/// # Errors
///
/// Returns an error if the file exists but cannot be read or fails
/// [`parse_analyzers`].
pub fn read_analyzers(root: &Path) -> Result<Vec<Analyzer>, String> {
    let path = root.join(RULES_FILE);
    match std::fs::read_to_string(&path) {
        Ok(text) => parse_analyzers(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("cannot read {}: {e}", path.display())),
    }
}

fn is_valid_analyzer_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
        && name.bytes().any(|b| b.is_ascii_lowercase())
}

/// Checks all `.rs` files under `src`, `tests`, `examples`, and `benches` in
/// `root` against `rules`, returning findings sorted by `(file, line)`.
///
/// Files that do not parse as valid Rust are skipped.
///
/// # Errors
///
/// Returns an error if a source directory or file cannot be read.
pub fn check(root: &Path, rules: &[Rule]) -> Result<Vec<Finding>, String> {
    if rules.is_empty() {
        return Ok(Vec::new());
    }

    let mut src_files = Vec::new();
    for dir in ["src", "tests", "examples", "benches"] {
        let dir = root.join(dir);
        if dir.is_dir() {
            collect_rs_files(&dir, &mut src_files)?;
        }
    }
    src_files.sort();

    let mut findings = Vec::new();
    for path in src_files {
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");

        let active: Vec<&Rule> = rules.iter().filter(|r| rule_applies(r, &rel)).collect();
        if active.is_empty() {
            continue;
        }

        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let Ok(syn_file) = syn::parse_file(&text) else {
            continue;
        };

        let mut visitor = RuleVisitor {
            file: &rel,
            rules: &active,
            findings: Vec::new(),
        };
        visitor.visit_file(&syn_file);
        findings.extend(visitor.findings);
    }

    findings.sort();
    Ok(findings)
}

fn is_valid_rule_id(id: &str) -> bool {
    let Some((tool, name)) = id.split_once("::") else {
        return false;
    };
    !tool.is_empty()
        && !name.is_empty()
        && !name.contains("::")
        && !tool.chars().any(char::is_whitespace)
        && !name.chars().any(char::is_whitespace)
}

fn parse_path_pattern(raw: &str, key: &str, label: &str) -> Result<Vec<String>, String> {
    let trimmed = raw.trim();
    let trimmed = trimmed.strip_prefix("::").unwrap_or(trimmed);
    if trimmed.is_empty() {
        return Err(format!("{label}: empty `{key}` pattern"));
    }
    let segments: Vec<String> = trimmed.split("::").map(|s| s.trim().to_string()).collect();
    if segments.iter().any(|s| s.is_empty()) {
        return Err(format!("{label}: invalid `{key}` pattern `{raw}`"));
    }
    Ok(segments)
}

fn parse_string_list(
    table: &toml::map::Map<String, toml::Value>,
    key: &str,
    label: &str,
) -> Result<Vec<String>, String> {
    let Some(val) = table.get(key) else {
        return Ok(Vec::new());
    };
    let arr = val
        .as_array()
        .ok_or_else(|| format!("{label}: `{key}` must be a list of strings"))?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let s = item
            .as_str()
            .ok_or_else(|| format!("{label}: `{key}` entries must be strings"))?;
        out.push(s.to_string());
    }
    Ok(out)
}

fn is_build_output(dir: &Path) -> bool {
    dir.join("CACHEDIR.TAG").is_file()
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries =
        std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let path = entry.path();
        if path.is_dir() {
            if is_build_output(&path) {
                continue;
            }
            collect_rs_files(&path, out)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
    Ok(())
}

fn rule_applies(rule: &Rule, rel_path: &str) -> bool {
    let included = rule.paths.is_empty() || rule.paths.iter().any(|p| glob_match(p, rel_path));
    let excluded = rule.except.iter().any(|p| glob_match(p, rel_path));
    included && !excluded
}

fn glob_match(pattern: &str, path: &str) -> bool {
    let p_segs: Vec<&str> = pattern.split('/').collect();
    let s_segs: Vec<&str> = path.split('/').collect();
    match_segments(&p_segs, &s_segs)
}

fn match_segments(p_segs: &[&str], s_segs: &[&str]) -> bool {
    match (p_segs, s_segs) {
        ([], []) => true,
        (["**", rest_p @ ..], s) => {
            match_segments(rest_p, s) || (!s.is_empty() && match_segments(p_segs, &s[1..]))
        }
        ([p, rest_p @ ..], [s, rest_s @ ..]) => {
            segment_match(p, s) && match_segments(rest_p, rest_s)
        }
        _ => false,
    }
}

fn segment_match(pat: &str, text: &str) -> bool {
    let p: Vec<char> = pat.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0, 0);
    let (mut star_p, mut star_t) = (None, 0);

    while ti < t.len() {
        if pi < p.len() && p[pi] == '*' {
            star_p = Some(pi);
            star_t = ti;
            pi += 1;
        } else if pi < p.len() && p[pi] == t[ti] {
            pi += 1;
            ti += 1;
        } else if let Some(sp) = star_p {
            pi = sp + 1;
            star_t += 1;
            ti = star_t;
        } else {
            return false;
        }
    }

    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

fn path_ends_with(path: &syn::Path, target: &[String]) -> bool {
    if target.is_empty() || path.segments.len() < target.len() {
        return false;
    }
    let offset = path.segments.len() - target.len();
    path.segments
        .iter()
        .skip(offset)
        .zip(target.iter())
        .all(|(seg, expected)| seg.ident == expected.as_str())
}

fn slice_ends_with(full: &[String], target: &[String]) -> bool {
    !target.is_empty() && full.len() >= target.len() && full[full.len() - target.len()..] == *target
}

fn path_start_line(path: &syn::Path, fallback: usize) -> usize {
    path.segments
        .first()
        .map_or(fallback, |seg| seg.ident.span().start().line)
}

struct RuleVisitor<'a> {
    file: &'a str,
    rules: &'a [&'a Rule],
    findings: Vec<Finding>,
}

impl RuleVisitor<'_> {
    fn push(&mut self, rule: &Rule, line: usize) {
        self.findings.push(Finding {
            file: self.file.to_string(),
            line,
            // As cargo writes it: a report mixes both, and reads one way.
            level: if rule.level == "deny" {
                "error"
            } else {
                "warning"
            }
            .to_string(),
            lint: rule.id.clone(),
            message: rule.message.clone(),
        });
    }

    fn check_use_leaf(&mut self, ident: &syn::Ident, prefix: &mut Vec<String>) {
        let mut pushed = false;
        if ident != "self" {
            prefix.push(ident.to_string());
            pushed = true;
        }
        let line = ident.span().start().line;
        for rule in self.rules {
            if let Pattern::Use(target) = &rule.pattern
                && slice_ends_with(prefix, target)
            {
                self.push(rule, line);
            }
        }
        if pushed {
            prefix.pop();
        }
    }

    fn walk_use_tree(&mut self, tree: &syn::UseTree, prefix: &mut Vec<String>) {
        match tree {
            syn::UseTree::Path(p) => {
                prefix.push(p.ident.to_string());
                self.walk_use_tree(&p.tree, prefix);
                prefix.pop();
            }
            syn::UseTree::Name(n) => self.check_use_leaf(&n.ident, prefix),
            syn::UseTree::Rename(r) => self.check_use_leaf(&r.ident, prefix),
            syn::UseTree::Glob(g) => {
                let line = g.star_token.span.start().line;
                for rule in self.rules {
                    if let Pattern::Use(target) = &rule.pattern
                        && target.len() > prefix.len()
                        && target.starts_with(prefix.as_slice())
                    {
                        self.push(rule, line);
                    }
                }
            }
            syn::UseTree::Group(g) => {
                for item in &g.items {
                    self.walk_use_tree(item, prefix);
                }
            }
        }
    }
}

impl<'ast> Visit<'ast> for RuleVisitor<'_> {
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let line = path_start_line(&mac.path, mac.bang_token.span.start().line);
        for rule in self.rules {
            if let Pattern::Macro(target) = &rule.pattern
                && path_ends_with(&mac.path, target)
            {
                self.push(rule, line);
            }
        }

        if let Some(last) = mac.path.segments.last()
            && EXPR_MACROS.contains(&last.ident.to_string().as_str())
        {
            if let Ok(expr) = syn::parse2::<syn::Expr>(mac.tokens.clone()) {
                self.visit_expr(&expr);
            } else if let Ok(exprs) = syn::parse::Parser::parse2(
                syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated,
                mac.tokens.clone(),
            ) {
                for expr in &exprs {
                    self.visit_expr(expr);
                }
            }
        }

        syn::visit::visit_macro(self, mac);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let syn::Expr::Path(expr_path) = &*call.func {
            let line = path_start_line(&expr_path.path, call.paren_token.span.open().start().line);
            for rule in self.rules {
                if let Pattern::Call(target) = &rule.pattern
                    && path_ends_with(&expr_path.path, target)
                {
                    self.push(rule, line);
                }
            }
        }
        syn::visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let line = call.method.span().start().line;
        for rule in self.rules {
            if let Pattern::Method(name) = &rule.pattern
                && call.method == name.as_str()
            {
                self.push(rule, line);
            }
        }
        syn::visit::visit_expr_method_call(self, call);
    }

    fn visit_type_path(&mut self, tp: &'ast syn::TypePath) {
        let line = path_start_line(&tp.path, 1);
        for rule in self.rules {
            if let Pattern::Type(target) = &rule.pattern
                && path_ends_with(&tp.path, target)
            {
                self.push(rule, line);
            }
        }
        syn::visit::visit_type_path(self, tp);
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        let mut prefix = Vec::new();
        self.walk_use_tree(&item.tree, &mut prefix);
        syn::visit::visit_item_use(self, item);
    }
}

#[cfg(test)]
#[path = "test/lint_rules/test.rs"]
mod tests;
