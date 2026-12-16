//! Data Explorer model for browsing connections, tables, and running SQL queries.
//!
//! All database access happens out-of-process through [`Probe`] (`crawrad-dbprobe`).

#![forbid(unsafe_code)]

pub mod connect;
pub mod connections;
pub mod probe;
pub mod query_tab;
pub mod table_tab;
pub mod tree;

pub use connect::{
    ConnectForm, ConnectKind, SavedConnection, load_saved, percent_encode, save_saved,
    strip_url_password, with_url_password,
};
pub use connections::{ConnectionEntry, ConnectionOrigin, connections, make_url_absolute};
pub use crawrad_data_view::{
    Command, ConnectField, ConnectKindView, ConnectView, GridView, MessageLine, QueryProblemView,
    QueryView, SqlHighlight, SqlHighlightKind, Tone, TreeRow, TreeRowKind,
};
pub use probe::{PROBE_TIME_LIMIT, Probe, ProcessProbe, SecretProbe, probe_next_to_the_ide};
pub use query_tab::{
    OutputLine, QueryProblem, QueryResult, QueryTab, SqlClass, format_elapsed, sql_highlights,
};
pub use table_tab::{Change, Filter, FilterOp, Page, TableTab};
pub use tree::{ColumnInfo, TableInfo, Tree};

#[cfg(test)]
#[path = "test/explorer/test.rs"]
mod tests;

#[cfg(test)]
#[path = "test/connect/test.rs"]
mod connect_tests;
