use std::fmt;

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
}

impl Dialect {
    /// `name` quoted as this database quotes a name, with the quotes inside it doubled.
    #[must_use]
    pub fn quote(self, name: &str) -> String {
        let (open, close) = match self {
            Dialect::Sqlite | Dialect::Postgres => ('"', '"'),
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
            Dialect::Postgres | Dialect::MySql => 65_535,
            // The documented 2100 counts the statement and the list of its parameters,
            // which the drivers send as two more.
            Dialect::SqlServer => 2_098,
        }
    }

    /// How many rows one `INSERT` takes.
    pub(crate) const fn most_rows(self) -> usize {
        match self {
            Dialect::SqlServer => 1_000,
            _ => usize::MAX,
        }
    }
}

impl fmt::Display for Dialect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Dialect::Sqlite => "SQLite",
            Dialect::Postgres => "PostgreSQL",
            Dialect::MySql => "MySQL",
            Dialect::SqlServer => "SQL Server",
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
