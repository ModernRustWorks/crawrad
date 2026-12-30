use std::fmt;

use crate::value::Value;

/// The database a statement is written for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Dialect {
    /// SQLite 3.39 or newer.
    Sqlite,
    /// PostgreSQL.
    Postgres,
    /// MySQL 8 and MariaDB.
    MySql,
    /// SQL Server 2012 or newer.
    SqlServer,
    /// Firebird 3 or newer.
    Firebird,
}

impl Dialect {
    /// `name` quoted as this database quotes a name, with the quotes inside it doubled.
    #[must_use]
    pub fn quote(self, name: &str) -> String {
        let (open, close) = match self {
            Dialect::Sqlite | Dialect::Postgres | Dialect::Firebird => ('"', '"'),
            Dialect::MySql => ('`', '`'),
            Dialect::SqlServer => ('[', ']'),
        };
        let inner = name.replace(close, &format!("{close}{close}"));
        format!("{open}{inner}{close}")
    }
}

impl Dialect {
    /// How many parameters one statement takes.
    pub(crate) const fn most_params(self) -> usize {
        match self {
            Dialect::Sqlite => 32_766,
            Dialect::Postgres | Dialect::MySql | Dialect::Firebird => 65_535,
            // The documented 2100 counts the statement and the list of its parameters,
            // which the drivers send as two more.
            Dialect::SqlServer => 2_098,
        }
    }

    /// How many rows one `INSERT` takes.
    pub(crate) const fn most_rows(self) -> usize {
        match self {
            Dialect::SqlServer => 1_000,
            // Each is a query of its own there, and a statement has at most 256 of them.
            Dialect::Firebird => 250,
            _ => usize::MAX,
        }
    }
}

impl Dialect {
    /// How much room the parameters of one statement have, in bytes.
    pub(crate) const fn most_bytes(self) -> usize {
        match self {
            Dialect::Firebird => 65_000,
            _ => usize::MAX,
        }
    }

    /// The room `value` takes of it: a text, that of the longest one its type holds.
    pub(crate) fn bytes(self, value: &Value) -> usize {
        match (self, value) {
            (Dialect::Firebird, Value::Text(text)) => match text_size(text) {
                Some(size) => 4 * size + 8,
                None => 16,
            },
            (Dialect::Firebird, _) => 16,
            _ => 0,
        }
    }
}

/// The size of the `VARCHAR` Firebird gets `text` in, or `None` when only a `BLOB` holds it.
/// A few sizes, so that the same query with another text is the same statement.
pub(crate) fn text_size(text: &str) -> Option<usize> {
    const MOST: usize = 8_191;
    let count = text.chars().count();
    (count <= MOST).then(|| count.next_power_of_two().clamp(16, MOST))
}

impl fmt::Display for Dialect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Dialect::Sqlite => "SQLite",
            Dialect::Postgres => "PostgreSQL",
            Dialect::MySql => "MySQL",
            Dialect::SqlServer => "SQL Server",
            Dialect::Firebird => "Firebird",
        })
    }
}

/// How a statement marks the place of each parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Placeholders {
    /// As the database does: `?`, `$1` or `@p1`.
    #[default]
    Native,
    /// By name, `:p1`, `:p2`..., for libraries that take named parameters.
    Named,
}
