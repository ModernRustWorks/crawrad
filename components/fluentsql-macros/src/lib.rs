//! The macros of `fluentsql`: [`table!`] and [`schema!`]. Use them through it.

#![forbid(unsafe_code)]

mod parse;
mod snapshot;
mod write;

use proc_macro::TokenStream;
use syn::{LitStr, parse_macro_input};

/// Declares tables by hand.
///
/// Each gives a function with the name of the table. `#[name = "..."]` is for a name that
/// Rust cannot write, and `#[schema = "..."]` for a table outside the usual schema. The
/// types are those of `fluentsql::types`.
///
/// `#[sql_type = "..."]` is the name of a type the database has of its own, such as an
/// enumeration of PostgreSQL, whose columns are `Other`.
///
/// ```ignore
/// fluentsql::table! {
///     #[schema = "sales"]
///     orders {
///         id: Integer,
///         #[name = "Order Date"]
///         order_date: Date,
///         #[sql_type = "order_state"]
///         state: Other,
///     }
/// }
/// ```
#[proc_macro]
pub fn table(input: TokenStream) -> TokenStream {
    let tables = parse_macro_input!(input as parse::Tables);
    write::tables(&tables.0).into()
}

/// Declares every table of the project's schema snapshot.
///
/// The snapshot is `fluentsql-schema.json`, beside `Cargo.toml`, and no database is needed to
/// compile. The CrawRAD IDE writes the same as `portadb-schema.json`, which is looked for next.
/// Another file is named in the call: `schema!("db/sales.json")`.
///
/// ```json
/// {
///   "version": 1,
///   "dialect": "postgres",
///   "tables": {
///     "customers": { "columns": [{ "name": "id", "type": "integer" }] }
///   }
/// }
/// ```
///
/// The dialect is `sqlite`, `postgres`, `mysql`, `mssql` or `firebird`, and each type is
/// written as that database writes it.
///
/// A name becomes the way Rust writes it: `CustomerId` is the field `customer_id`. The SQL
/// keeps the name of the database.
#[proc_macro]
pub fn schema(input: TokenStream) -> TokenStream {
    let file = if input.is_empty() {
        None
    } else {
        Some(parse_macro_input!(input as LitStr))
    };
    snapshot::expand(file.as_ref())
        .unwrap_or_else(|error| error.to_compile_error())
        .into()
}
