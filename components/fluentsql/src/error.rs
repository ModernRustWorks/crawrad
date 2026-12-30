use std::fmt;

use crate::Dialect;

/// Why a query could not be written.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The query selects nothing.
    NoColumns,
    /// The query has no `from`.
    NoTable,
    /// A column of a table that is not in the query, or that is joined further on.
    TableNotInQuery {
        /// The table, or its alias.
        table: String,
        /// The column that was asked of it.
        column: String,
    },
    /// Two tables of the query answer by the same name.
    RepeatedTable(String),
    /// An `insert_into` with no row.
    NoRows,
    /// A row of an `insert_into` gives values to other columns than the first one.
    UnevenRows {
        /// Which row, the first being 1.
        row: usize,
    },
    /// A value for a column of another table.
    OtherTable {
        /// The table that is being changed.
        table: String,
        /// The column, with its table.
        column: String,
    },
    /// The same column gets two values.
    RepeatedColumn(String),
    /// An `or_update` or an `or_ignore` with a column the new rows give no value to.
    NotInRow(String),
    /// An `update` or a `delete_from` that would reach every row, and does not say so.
    EveryRow,
    /// More parameters, or more rows, than the database takes in one statement.
    TooMany(Dialect),
    /// A column asked of a query named by `with`, which does not give it.
    NoSuchColumn {
        /// The query's name.
        table: String,
        /// The column.
        column: String,
    },
    /// A query named by `with` has a column with no name, which `alias` gives it.
    NamelessColumn(&'static str),
    /// What `with_recursive` hands to find the next rows was used somewhere else, or in a
    /// query inside another named one.
    NotItself(&'static str),
    /// Two queries put together do not give as many columns.
    UnevenColumns {
        /// How many the first gives.
        left: usize,
        /// How many the second gives.
        right: usize,
    },
    /// A `case` with no `when`.
    EmptyCase,
    /// A `create_table` with two primary keys, one of them a column that is `numbered`.
    TwoKeys(String),
    /// A column that is defined without all that its type needs.
    NoType {
        /// The column.
        column: String,
        /// What has to be said of it.
        what: &'static str,
    },
    /// The database has no way to say this.
    Unsupported {
        /// The database.
        dialect: Dialect,
        /// What it cannot do, and what to do instead.
        what: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NoColumns => f.write_str("the query has no column"),
            Error::NoSuchColumn { table, column } => {
                write!(f, "the query `{table}` gives no column `{column}`")
            }
            Error::NamelessColumn(name) => write!(
                f,
                "a column of the query `{name}` has no name: give it one with `alias`"
            ),
            Error::NotItself(name) => write!(
                f,
                "the rows of `{name}` found so far are read only by the query that finds the \
                 next ones: elsewhere use what `with_recursive` gives"
            ),
            Error::UnevenColumns { left, right } => write!(
                f,
                "the queries put together give {left} and {right} columns, and have to give \
                 as many"
            ),
            Error::TwoKeys(table) => write!(
                f,
                "`{table}` has two primary keys: a column that is `numbered` is the whole key"
            ),
            Error::NoType { column, what } => {
                write!(f, "the type of `{column}` is not whole: say its {what}")
            }
            Error::EmptyCase => f.write_str("a `case` has no `when`"),
            Error::NoRows => f.write_str("there is no row to insert"),
            Error::UnevenRows { row } => write!(
                f,
                "row {row} does not give values to the same columns as the first, in the \
                 same order"
            ),
            Error::OtherTable { table, column } => {
                write!(f, "`{column}` is not a column of `{table}`")
            }
            Error::RepeatedColumn(column) => write!(f, "`{column}` gets two values"),
            Error::NotInRow(column) => write!(
                f,
                "the new rows give no value to `{column}`, which `or_update` or `or_ignore` needs"
            ),
            Error::EveryRow => f.write_str(
                "this would reach every row of the table: give it a `filter`, or say \
                 `all_rows` if that is what it is for",
            ),
            Error::TooMany(dialect) => write!(
                f,
                "{dialect} does not take so many values in one statement; `to_batches` \
                 splits the rows of an insert"
            ),
            Error::NoTable => f.write_str("the query has no table: call `from`"),
            Error::TableNotInQuery { table, column } => write!(
                f,
                "`{table}.{column}` is used, but `{table}` is not in the query at that point: \
                 add it with `from` or a join before"
            ),
            Error::RepeatedTable(name) => write!(
                f,
                "`{name}` is in the query twice: give one of them another name with `alias`"
            ),
            Error::Unsupported { dialect, what } => write!(f, "{dialect} has no {what}"),
        }
    }
}

impl std::error::Error for Error {}
