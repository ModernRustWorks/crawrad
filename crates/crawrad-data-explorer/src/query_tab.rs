//! SQL query tab with parameter extraction, schema checking, and execution.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::Instant;

use portadb_core::schema_snapshot::SchemaSnapshot;
use serde::Deserialize;

use crate::probe::Probe;

/// Read-only result of running a SQL statement in [`QueryTab`].
#[derive(Debug, Clone, PartialEq)]
pub struct QueryResult {
    /// Column names returned by a `SELECT`.
    pub columns: Vec<String>,
    /// Inferred type names parallel to `columns`.
    pub kinds: Vec<String>,
    /// Result rows (`None` for `NULL`).
    pub rows: Vec<Vec<Option<String>>>,
    /// Total rows returned before the 500-row cap.
    pub total: u64,
    /// Whether the result was truncated at 500 rows.
    pub truncated: bool,
    /// Affected row count for non-`SELECT` statements.
    pub affected: Option<u64>,
    /// Probe execution duration in milliseconds.
    pub elapsed_ms: f64,
}

/// One schema-check problem located in [`QueryTab::sql`] by byte offsets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryProblem {
    pub message: String,
    pub start: usize,
    pub end: usize,
}

/// Token classification for SQL syntax highlighting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlClass {
    Keyword,
    Parameter,
}

/// Maximum number of run-log lines retained per query tab.
const MAX_OUTPUT_LINES: usize = 200;

/// One entry in a query tab's Output log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputLine {
    /// Local wall-clock time formatted as `HH:MM:SS`.
    pub at: String,
    /// Statement's first SQL keyword (e.g. `SELECT`, `UPDATE`).
    pub verb: String,
    /// Summary (`8 rows · 47 ms`, `1 affected · 46 ms`) or raw database error.
    pub text: String,
    /// `true` when the run failed with a database error.
    pub error: bool,
}

impl OutputLine {
    /// Formats the line as `<HH:MM:SS>  <VERB    > <text>` with the third column aligned.
    pub fn format_line(&self) -> String {
        format!("{}  {:<8} {}", self.at, self.verb, self.text)
    }
}

/// Model for a Data Explorer QUERY tab.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryTab {
    /// Connection URL.
    pub connection: String,
    /// SQL text, possibly containing `:name` parameters.
    pub sql: String,
    /// Parameter values keyed by parameter name (without leading `:`).
    pub params: BTreeMap<String, String>,
    /// Last execution result, if any.
    pub result: Option<QueryResult>,
    /// Schema check problems from [`QueryTab::check`].
    pub problems: Vec<String>,
    /// Run log lines, oldest first, capped at 200.
    pub output: Vec<OutputLine>,
}

#[derive(Deserialize)]
struct RunPayload {
    #[serde(default)]
    columns: Vec<String>,
    #[serde(default)]
    kinds: Vec<String>,
    #[serde(default)]
    rows: Vec<Vec<Option<String>>>,
    #[serde(default)]
    total: u64,
    #[serde(default)]
    truncated: bool,
    #[serde(default)]
    affected: Option<u64>,
    #[serde(default)]
    error: Option<String>,
}

impl QueryTab {
    /// Creates a new query tab for `connection` and `sql`.
    pub fn new(connection: impl Into<String>, sql: impl Into<String>) -> Self {
        Self {
            connection: connection.into(),
            sql: sql.into(),
            params: BTreeMap::new(),
            result: None,
            problems: Vec::new(),
            output: Vec::new(),
        }
    }

    /// Extracts `:name` parameters in first-appearance order, ignoring quotes, comments, and `::` casts.
    pub fn parameters(&self) -> Vec<String> {
        let bytes = self.sql.as_bytes();
        let len = bytes.len();
        let mut i = 0;
        let mut out: Vec<String> = Vec::new();

        while i < len {
            let b = bytes[i];
            // Single-quoted string literal '...'
            if b == b'\'' {
                i += 1;
                while i < len {
                    if bytes[i] == b'\'' {
                        if i + 1 < len && bytes[i + 1] == b'\'' {
                            i += 2;
                        } else {
                            i += 1;
                            break;
                        }
                    } else {
                        i += 1;
                    }
                }
                continue;
            }
            // Double-quoted identifier "..."
            if b == b'"' {
                i += 1;
                while i < len {
                    if bytes[i] == b'"' {
                        if i + 1 < len && bytes[i + 1] == b'"' {
                            i += 2;
                        } else {
                            i += 1;
                            break;
                        }
                    } else {
                        i += 1;
                    }
                }
                continue;
            }
            // Line comment -- ...
            if b == b'-' && i + 1 < len && bytes[i + 1] == b'-' {
                i += 2;
                while i < len && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            // Block comment /* ... */
            if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
                i += 2;
                while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                if i + 1 < len {
                    i += 2;
                }
                continue;
            }
            // Named parameter :identifier (ignore :: casts)
            if b == b':' {
                if i + 1 < len && bytes[i + 1] == b':' {
                    i += 2;
                    continue;
                }
                if i + 1 < len && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'_') {
                    i += 1;
                    let start = i;
                    while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                        i += 1;
                    }
                    let name = &self.sql[start..i];
                    if !out.iter().any(|existing| existing == name) {
                        out.push(name.to_string());
                    }
                    continue;
                }
            }
            i += 1;
        }
        out
    }

    /// Checks `self.sql` against `snapshot` and stores any problems in `self.problems`.
    pub fn check(&mut self, snapshot: &SchemaSnapshot) {
        self.problems = match snapshot.check_sql(&self.sql) {
            Ok(()) => Vec::new(),
            Err(probs) => probs,
        };
    }

    /// Returns the first SQL keyword (uppercased), skipping leading whitespace and comments.
    pub fn first_keyword(&self) -> Option<String> {
        let bytes = self.sql.as_bytes();
        let len = bytes.len();
        let mut i = 0;
        loop {
            while i < len && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i + 1 < len && bytes[i] == b'-' && bytes[i + 1] == b'-' {
                i += 2;
                while i < len && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
                i += 2;
                while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                if i + 1 < len {
                    i += 2;
                }
                continue;
            }
            break;
        }
        let start = i;
        while i < len && bytes[i].is_ascii_alphabetic() {
            i += 1;
        }
        if start == i {
            return None;
        }
        Some(self.sql[start..i].to_ascii_uppercase())
    }

    /// Returns `true` when the statement is not a `SELECT` or `WITH` and needs confirmation.
    pub fn needs_confirmation(&self) -> bool {
        match self.first_keyword().as_deref() {
            None | Some("SELECT") | Some("WITH") => false,
            Some(_) => true,
        }
    }

    /// Whether the statement makes, changes or drops something of the database, so that its
    /// tables may be others after it.
    pub fn defines(&self) -> bool {
        let word = self.first_keyword();
        ["CREATE", "ALTER", "DROP", "RECREATE", "EXECUTE"]
            .iter()
            .any(|define| word.as_deref() == Some(define))
    }

    /// Maps each problem message in `self.problems` to a byte span in `self.sql`.
    pub fn problem_spans(&self) -> Vec<QueryProblem> {
        self.problems
            .iter()
            .map(|msg| {
                let (start, end) = find_problem_span(&self.sql, msg);
                QueryProblem {
                    message: msg.clone(),
                    start,
                    end,
                }
            })
            .collect()
    }

    /// Executes `self.sql` through `probe`, refusing non-SELECT statements unless `confirm` is `true`.
    pub fn run(&mut self, probe: &dyn Probe, confirm: bool) -> Result<(), String> {
        if self.needs_confirmation() && !confirm {
            return Err("statement is not a SELECT and needs confirmation".to_string());
        }
        let params_json = params_json(&self.params);
        let mut args = vec![
            "--url",
            &self.connection,
            "--run",
            "--sql",
            &self.sql,
            "--params",
            &params_json,
        ];
        if confirm {
            args.push("--confirm");
        }
        let started = Instant::now();
        let raw = probe.call(&args)?;
        let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
        let payload: RunPayload =
            serde_json::from_str(raw.trim()).map_err(|e| format!("invalid --run JSON: {e}"))?;
        if let Some(err) = payload.error {
            return Err(err);
        }
        self.result = Some(QueryResult {
            columns: payload.columns,
            kinds: payload.kinds,
            rows: payload.rows,
            total: payload.total,
            truncated: payload.truncated,
            affected: payload.affected,
            elapsed_ms,
        });
        Ok(())
    }

    /// Appends one run-log line to `self.output`, keeping at most 200 lines.
    pub fn log_run(&mut self, at: &str, result: &Result<QueryResult, String>) {
        let verb = self.first_keyword().unwrap_or_else(|| "SQL".to_string());
        let (text, error) = match result {
            Ok(res) => {
                let summary = if let Some(affected) = res.affected {
                    format!("{affected} affected")
                } else {
                    let count = res.total.max(res.rows.len() as u64);
                    if count == 1 {
                        "1 row".to_string()
                    } else {
                        format!("{count} rows")
                    }
                };
                (
                    format!("{summary} · {}", format_elapsed(res.elapsed_ms)),
                    false,
                )
            }
            Err(err) => (err.clone(), true),
        };
        if self.output.len() >= MAX_OUTPUT_LINES {
            let drop_count = self.output.len() + 1 - MAX_OUTPUT_LINES;
            self.output.drain(..drop_count);
        }
        self.output.push(OutputLine {
            at: at.to_string(),
            verb,
            text,
            error,
        });
    }

    /// Formats `self.sql` as a `portadb_derive::query!("...")` Rust macro invocation.
    pub fn as_query_macro(&self) -> String {
        let mut lit = String::with_capacity(self.sql.len() + 2);
        lit.push('"');
        for ch in self.sql.chars() {
            match ch {
                '\\' => lit.push_str("\\\\"),
                '"' => lit.push_str("\\\""),
                '\n' => lit.push_str("\\n"),
                '\r' => lit.push_str("\\r"),
                '\t' => lit.push_str("\\t"),
                c if c.is_control() => {
                    let _ = write!(lit, "\\u{{{:x}}}", c as u32);
                }
                c => lit.push(c),
            }
        }
        lit.push('"');
        format!("portadb_derive::query!({lit})")
    }
}

/// The `--params` JSON: a field that reads back exactly as an integer goes as a
/// number, so `id = :id` compares an integer column with an integer on every
/// database; anything else (`0123`, `1.0`, `abc`) stays text.
pub fn params_json(params: &BTreeMap<String, String>) -> String {
    let map: serde_json::Map<String, serde_json::Value> = params
        .iter()
        .map(|(name, text)| {
            let value = match text.parse::<i64>() {
                Ok(n) if n.to_string() == *text => serde_json::Value::from(n),
                _ => serde_json::Value::from(text.as_str()),
            };
            (name.clone(), value)
        })
        .collect();
    serde_json::Value::Object(map).to_string()
}

/// Formats elapsed milliseconds: one decimal under 10 ms, else whole ms.
pub fn format_elapsed(ms: f64) -> String {
    if ms < 10.0 {
        format!("{ms:.1} ms")
    } else {
        format!("{ms:.0} ms")
    }
}

/// Returns byte spans `(start, end, class)` for SQL keywords and `:name` parameters,
/// ignoring string literals, quoted identifiers, comments, and `::` casts.
pub fn sql_highlights(sql: &str) -> Vec<(usize, usize, SqlClass)> {
    let bytes = sql.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut out = Vec::new();

    while i < len {
        if let Some(next) = skip_non_code(bytes, i) {
            i = next;
            continue;
        }
        let b = bytes[i];
        if b == b':' {
            if i + 1 < len && bytes[i + 1] == b':' {
                i += 2;
                continue;
            }
            if i + 1 < len && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'_') {
                let start = i;
                i += 2;
                while i < len && is_ident_byte(bytes[i]) {
                    i += 1;
                }
                out.push((start, i, SqlClass::Parameter));
                continue;
            }
            i += 1;
            continue;
        }
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            i += 1;
            while i < len && is_ident_byte(bytes[i]) {
                i += 1;
            }
            if is_sql_keyword(&sql[start..i]) {
                out.push((start, i, SqlClass::Keyword));
            }
            continue;
        }
        i += 1;
    }
    out
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn skip_non_code(bytes: &[u8], i: usize) -> Option<usize> {
    let len = bytes.len();
    let b = bytes[i];
    if b == b'\'' || b == b'"' {
        let quote = b;
        let mut j = i + 1;
        while j < len {
            if bytes[j] == quote {
                if j + 1 < len && bytes[j + 1] == quote {
                    j += 2;
                } else {
                    j += 1;
                    break;
                }
            } else {
                j += 1;
            }
        }
        return Some(j);
    }
    if b == b'-' && i + 1 < len && bytes[i + 1] == b'-' {
        let mut j = i + 2;
        while j < len && bytes[j] != b'\n' {
            j += 1;
        }
        return Some(j);
    }
    if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
        let mut j = i + 2;
        while j + 1 < len && !(bytes[j] == b'*' && bytes[j + 1] == b'/') {
            j += 1;
        }
        if j + 1 < len {
            j += 2;
        } else {
            j = len;
        }
        return Some(j);
    }
    None
}

fn is_sql_keyword(word: &str) -> bool {
    const KEYWORDS: &[&str] = &[
        "SELECT",
        "FROM",
        "WHERE",
        "JOIN",
        "INNER",
        "LEFT",
        "RIGHT",
        "FULL",
        "OUTER",
        "CROSS",
        "ON",
        "USING",
        "GROUP",
        "BY",
        "ORDER",
        "ASC",
        "DESC",
        "HAVING",
        "LIMIT",
        "OFFSET",
        "FETCH",
        "ROWS",
        "RETURNING",
        "AS",
        "DISTINCT",
        "ALL",
        "UNION",
        "INTERSECT",
        "EXCEPT",
        "INSERT",
        "INTO",
        "VALUES",
        "UPDATE",
        "SET",
        "DELETE",
        "CREATE",
        "ALTER",
        "DROP",
        "TABLE",
        "INDEX",
        "VIEW",
        "IF",
        "EXISTS",
        "NOT",
        "NULL",
        "AND",
        "OR",
        "IN",
        "IS",
        "LIKE",
        "ILIKE",
        "BETWEEN",
        "CASE",
        "WHEN",
        "THEN",
        "ELSE",
        "END",
        "CAST",
        "TRUE",
        "FALSE",
        "WITH",
        "RECURSIVE",
        "RETURNING",
        "DEFAULT",
        "PRIMARY",
        "KEY",
        "FOREIGN",
        "REFERENCES",
        "UNIQUE",
        "CHECK",
        "CONSTRAINT",
        "COUNT",
        "SUM",
        "AVG",
        "MIN",
        "MAX",
        "COALESCE",
        "BEGIN",
        "COMMIT",
        "ROLLBACK",
        "PRAGMA",
        "EXPLAIN",
    ];
    KEYWORDS.iter().any(|kw| kw.eq_ignore_ascii_case(word))
}

fn first_backquoted(message: &str) -> Option<&str> {
    let start = message.find('`')? + 1;
    let rest = &message[start..];
    let end = rest.find('`')?;
    let name = &rest[..end];
    (!name.is_empty()).then_some(name)
}

fn find_problem_span(sql: &str, message: &str) -> (usize, usize) {
    let first_line_end = sql.find('\n').unwrap_or(sql.len());
    let first_line_end = sql[..first_line_end].trim_end_matches('\r').len();

    let Some(name) = first_backquoted(message) else {
        return (0, first_line_end);
    };
    let bytes = sql.as_bytes();
    let len = bytes.len();
    let name_len = name.len();
    let mut i = 0;
    while i < len {
        if let Some(next) = skip_non_code(bytes, i) {
            i = next;
            continue;
        }
        if sql.is_char_boundary(i)
            && let Some(slice) = sql.get(i..i + name_len)
            && slice.eq_ignore_ascii_case(name)
        {
            let left_ok = i == 0 || !is_ident_byte(bytes[i - 1]);
            let right_ok = i + name_len == len || !is_ident_byte(bytes[i + name_len]);
            if left_ok && right_ok {
                let mut start = i;
                if start > 0 && bytes[start - 1] == b'.' {
                    let mut q = start - 1;
                    while q > 0 && is_ident_byte(bytes[q - 1]) {
                        q -= 1;
                    }
                    if q < start - 1 {
                        start = q;
                    }
                }
                return (start, i + name_len);
            }
        }
        i += 1;
    }
    (0, first_line_end)
}
