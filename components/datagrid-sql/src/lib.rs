//! SQL backend row source bridge for datagrid through portadb.
//!
//! Provides [`SqlSource`] implementing [`datagrid::RowSource`] to execute
//! grid queries with SQL: inside the file of an SQLite database, and on a copy of the rows
//! when they are on a server (PostgreSQL, MySQL, SQL Server).

#![forbid(unsafe_code)]

pub mod lookup;
mod server;
pub mod source;
pub mod translate;

pub use lookup::SqlLookup;
pub use source::{SqlSource, sqlite_kind};
pub use translate::Table;
