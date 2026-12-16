//! Data Explorer model for browsing connections, tables, and running SQL queries.
//!
//! All database access happens out-of-process through [`Probe`] (`crawrad-dbprobe`).

#![forbid(unsafe_code)]

pub mod connections;
pub mod probe;
pub mod query_tab;
pub mod table_tab;
pub mod tree;

pub use connections::{ConnectionEntry, ConnectionOrigin, connections, make_url_absolute};
pub use probe::{PROBE_TIME_LIMIT, Probe, ProcessProbe, probe_next_to_the_ide};
pub use query_tab::{QueryResult, QueryTab};
pub use table_tab::{Change, Filter, FilterOp, Page, TableTab};
pub use tree::{ColumnInfo, TableInfo, Tree};
pub use crawrad_data_view::{Command, GridView, TreeRow, TreeRowKind};

#[cfg(test)]
#[path = "test/explorer/test.rs"]
mod tests;
