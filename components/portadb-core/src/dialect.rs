use crate::database::Database;
use crate::error::Error;
use crate::params::NamedParams;
use crate::value::Value;

/// Prepared query statement containing rewritten SQL and ordered positional parameter values.
#[derive(Debug, Clone, PartialEq)]
pub struct PreparedQuery {
    /// Rewritten SQL statement ready for driver execution.
    pub sql: String,
    /// Parameter values ordered exactly to match placeholders in `sql`.
    pub params: Vec<Value>,
}

/// SQL Dialect contract representing target RDBMS syntax variations.
///
/// Handles database-specific parameter placeholder generation (e.g. `?` vs `$1` vs `@p1`),
/// identifier quoting, and SQL query preparation.
pub trait Dialect: Send + Sync {
    /// Canonical dialect name (e.g. "sqlite", "postgres", "mysql", "sqlserver").
    fn name(&self) -> &'static str;

    /// Corresponding database family.
    fn database(&self) -> Database;

    /// Quotes an SQL identifier according to this dialect's rules.
    fn quote_identifier(&self, ident: &str) -> String;

    /// What goes after a query to have `limit` of its rows from `offset` on, with a space
    /// before it; nothing when neither is given. `ordered` says that the query has an
    /// `ORDER BY`, which SQL Server asks for.
    fn page(&self, limit: Option<usize>, offset: Option<usize>, _ordered: bool) -> String {
        let limit = limit.map(|rows| format!(" LIMIT {rows}"));
        let offset = offset.map(|rows| format!(" OFFSET {rows}"));
        limit.unwrap_or_default() + &offset.unwrap_or_default()
    }

    /// Prepares a query by rewriting `:named` parameters to the target dialect's native placeholders.
    fn prepare_query(&self, sql: &str, params: &NamedParams) -> Result<PreparedQuery, Error>;
}

/// SQLite dialect implementation.
///
/// Uses `?` for positional parameters and double quotes for identifiers.
#[derive(Debug, Default, Clone, Copy)]
pub struct SqliteDialect;

impl Dialect for SqliteDialect {
    fn name(&self) -> &'static str {
        "sqlite"
    }

    fn database(&self) -> Database {
        Database::Sqlite
    }

    fn quote_identifier(&self, ident: &str) -> String {
        quoted(ident, '"', '"')
    }

    fn prepare_query(&self, sql: &str, params: &NamedParams) -> Result<PreparedQuery, Error> {
        rewrite_named_query(sql, params, Reading::Standard, |_idx| "?".to_string())
    }
}

/// PostgreSQL dialect implementation.
///
/// Uses `$1`, `$2`, ... for positional parameters and double quotes for identifiers.
#[derive(Debug, Default, Clone, Copy)]
pub struct PostgresDialect;

impl Dialect for PostgresDialect {
    fn name(&self) -> &'static str {
        "postgres"
    }

    fn database(&self) -> Database {
        Database::Postgres
    }

    fn quote_identifier(&self, ident: &str) -> String {
        quoted(ident, '"', '"')
    }

    fn prepare_query(&self, sql: &str, params: &NamedParams) -> Result<PreparedQuery, Error> {
        rewrite_named_query(sql, params, Reading::Standard, |idx| format!("${idx}"))
    }
}

/// MySQL dialect implementation.
///
/// Uses `?` for positional parameters and backticks for identifiers.
#[derive(Debug, Default, Clone, Copy)]
pub struct MySqlDialect;

impl Dialect for MySqlDialect {
    fn name(&self) -> &'static str {
        "mysql"
    }

    fn database(&self) -> Database {
        Database::MySql
    }

    fn quote_identifier(&self, ident: &str) -> String {
        quoted(ident, '`', '`')
    }

    fn prepare_query(&self, sql: &str, params: &NamedParams) -> Result<PreparedQuery, Error> {
        rewrite_named_query(sql, params, Reading::MySql, |_idx| "?".to_string())
    }
}

/// Microsoft SQL Server dialect implementation.
///
/// Uses `@p1`, `@p2`, ... for positional parameters and square brackets for identifiers.
#[derive(Debug, Default, Clone, Copy)]
pub struct SqlServerDialect;

impl Dialect for SqlServerDialect {
    fn name(&self) -> &'static str {
        "sqlserver"
    }

    fn database(&self) -> Database {
        Database::SqlServer
    }

    fn quote_identifier(&self, ident: &str) -> String {
        quoted(ident, '[', ']')
    }

    fn page(&self, limit: Option<usize>, offset: Option<usize>, ordered: bool) -> String {
        let rows = fetch(limit, offset);
        if ordered || rows.is_empty() {
            return rows;
        }
        format!(" ORDER BY (SELECT NULL){rows}")
    }

    fn prepare_query(&self, sql: &str, params: &NamedParams) -> Result<PreparedQuery, Error> {
        rewrite_named_query(sql, params, Reading::SqlServer, |idx| format!("@p{idx}"))
    }
}

/// Firebird dialect with positional placeholders (`?`) and double-quoted identifiers.
#[derive(Debug, Default, Clone, Copy)]
pub struct FirebirdDialect;

impl Dialect for FirebirdDialect {
    fn name(&self) -> &'static str {
        "firebird"
    }

    fn database(&self) -> Database {
        Database::Firebird
    }

    fn quote_identifier(&self, ident: &str) -> String {
        quoted(ident, '"', '"')
    }

    fn page(&self, limit: Option<usize>, offset: Option<usize>, _ordered: bool) -> String {
        fetch(limit, offset)
    }

    fn prepare_query(&self, sql: &str, params: &NamedParams) -> Result<PreparedQuery, Error> {
        rewrite_named_query(sql, params, Reading::Standard, |_idx| "?".to_string())
    }
}

/// Redis command dialect implementation.
#[derive(Debug, Default, Clone, Copy)]
pub struct RedisDialect;

impl Dialect for RedisDialect {
    fn name(&self) -> &'static str {
        "redis"
    }

    fn database(&self) -> Database {
        Database::Redis
    }

    fn quote_identifier(&self, ident: &str) -> String {
        ident.to_string()
    }

    fn prepare_query(&self, sql: &str, params: &NamedParams) -> Result<PreparedQuery, Error> {
        rewrite_named_query(sql, params, Reading::Standard, |_idx| "?".to_string())
    }
}

/// Returns the default dialect for the given database system.
#[must_use]
pub fn dialect_for(database: Database) -> &'static (dyn Dialect + Send + Sync) {
    match database {
        Database::Sqlite => &SqliteDialect,
        Database::Postgres => &PostgresDialect,
        Database::MySql => &MySqlDialect,
        Database::SqlServer => &SqlServerDialect,
        Database::Firebird => &FirebirdDialect,
        Database::Redis => &RedisDialect,
    }
}

/// The page as the standard of SQL writes it.
fn fetch(limit: Option<usize>, offset: Option<usize>) -> String {
    if limit.is_none() && offset.is_none() {
        return String::new();
    }
    let rows = limit.map(|rows| format!(" FETCH NEXT {rows} ROWS ONLY"));
    let offset = offset.unwrap_or(0);
    format!(" OFFSET {offset} ROWS{}", rows.unwrap_or_default())
}

/// `ident` between `open` and `close`, with every `close` inside it doubled.
fn quoted(ident: &str, open: char, close: char) -> String {
    let inner = ident.replace(close, &format!("{close}{close}"));
    format!("{open}{inner}{close}")
}

/// What a database reads its own way when telling a text or a comment from the rest.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    /// `'`, `"` and `` ` `` quote, and a doubled quote is part of what it quotes.
    Standard,
    /// `\` also escapes inside a text, and `#` opens a comment.
    MySql,
    /// `[...]` also quotes a name; elsewhere a bracket is an array.
    SqlServer,
}

/// Rewrites the `:identifier` parameters of `sql` as `format_placeholder(1-based index)`.
///
/// Texts, quoted names and comments are copied as they are, and so is `::`.
///
/// The marks this looks for are ASCII, so every cut falls between two characters and
/// what lies between them, accents included, is copied whole.
fn rewrite_named_query<F>(
    sql: &str,
    params: &NamedParams,
    reading: Reading,
    format_placeholder: F,
) -> Result<PreparedQuery, Error>
where
    F: Fn(usize) -> String,
{
    let mut rewritten = String::with_capacity(sql.len());
    let mut ordered_params = Vec::new();
    // `$1` and `@p1` can be written again; each `?` is one more value.
    let numbered = format_placeholder(1) != format_placeholder(2);
    let mut names: Vec<&str> = Vec::new();
    let bytes = sql.as_bytes();
    // `sql[copied..i]` is read and not yet written.
    let mut copied = 0;
    let mut i = 0;

    while i < bytes.len() {
        let next = bytes.get(i + 1).copied();
        i = match (bytes[i], next) {
            (quote @ (b'\'' | b'"'), _) => after_quoted(bytes, i, quote, reading == Reading::MySql),
            (b'`', _) => after_quoted(bytes, i, b'`', false),
            (b'[', _) if reading == Reading::SqlServer => after_quoted(bytes, i, b']', false),
            (b'-', Some(b'-')) => after_line(sql, i),
            (b'#', _) if reading == Reading::MySql => after_line(sql, i),
            (b'/', Some(b'*')) => sql[i + 2..]
                .find("*/")
                .map_or(sql.len(), |at| i + 2 + at + 2),
            (b':', Some(b':')) => i + 2,
            (b':', Some(first)) if first.is_ascii_alphabetic() || first == b'_' => {
                let start = i + 1;
                let end = bytes[start..]
                    .iter()
                    .position(|b| !(b.is_ascii_alphanumeric() || *b == b'_'))
                    .map_or(sql.len(), |at| start + at);
                let name = &sql[start..end];
                let value = params.get(name).ok_or_else(|| {
                    Error::query_error(format!("missing named parameter ':{name}'"))
                })?;
                let before = names.iter().position(|n| numbered && *n == name);
                let place = before.unwrap_or_else(|| {
                    names.push(name);
                    ordered_params.push(value.clone());
                    names.len() - 1
                });
                rewritten.push_str(&sql[copied..i]);
                rewritten.push_str(&format_placeholder(place + 1));
                copied = end;
                end
            }
            _ => i + 1,
        };
    }
    rewritten.push_str(&sql[copied..]);

    Ok(PreparedQuery {
        sql: rewritten,
        params: ordered_params,
    })
}

/// Where the line that holds `at` ends.
fn after_line(sql: &str, at: usize) -> usize {
    sql[at..].find('\n').map_or(sql.len(), |end| at + end)
}

/// Where the quoted run that opens at `open` ends: past its `close`, a doubled `close`
/// being part of it, or at the end of the statement. `backslash` says that `\` takes the
/// next character into the run.
fn after_quoted(bytes: &[u8], open: usize, close: u8, backslash: bool) -> usize {
    let mut i = open + 1;
    while i < bytes.len() {
        if backslash && bytes[i] == b'\\' {
            i += 2;
        } else if bytes[i] != close {
            i += 1;
        } else if bytes.get(i + 1) == Some(&close) {
            i += 2;
        } else {
            return i + 1;
        }
    }
    bytes.len()
}
