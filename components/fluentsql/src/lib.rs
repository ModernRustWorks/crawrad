//! **SQL written as Rust.** The tables and columns are names the compiler and the editor
//! know, the values are always parameters, and one query is written for every database.
//!
//! ```
//! use fluentsql::prelude::*;
//!
//! mod schema {
//!     fluentsql::table! {
//!         customers { id: Integer, name: Text, city: Text }
//!     }
//!     fluentsql::table! {
//!         orders { id: Integer, customer_id: Integer, total: Decimal, paid: Bool }
//!     }
//! }
//! use schema::{customers, orders};
//!
//! # fn main() -> Result<(), fluentsql::Error> {
//! let (c, o) = (customers(), orders());
//! let owing = select((c.name, o.total))
//!     .from(o)
//!     .join(c, c.id.eq(o.customer_id))
//!     .filter(!o.paid)
//!     .filter(o.total.gt(100))
//!     .order_by(o.total.desc())
//!     .limit(20);
//!
//! let statement = owing.to_sql(Dialect::Postgres)?;
//! assert_eq!(
//!     statement.sql,
//!     r#"SELECT "customers"."name", "orders"."total" FROM "orders" JOIN "customers" ON "customers"."id" = "orders"."customer_id" WHERE NOT ("orders"."paid") AND "orders"."total" > $1 ORDER BY "orders"."total" DESC LIMIT $2"#
//! );
//! assert_eq!(statement.params, [Value::Integer(100), Value::Integer(20)]);
//! # Ok(())
//! # }
//! ```
//!
//! By itself it writes SQL and nothing else. With the feature `portadb`, the module of that
//! name runs the queries too.
//!
//! # The tables
//!
//! [`schema!`] reads them from the snapshot CrawRAD keeps in the project, and [`table!`]
//! declares one by hand. Each is a function that gives the table, with a field for each
//! column. The same table twice in a query takes an `alias`:
//!
//! ```
//! # use fluentsql::prelude::*;
//! # fluentsql::table! { people { id: Integer, name: Text, boss_id: Integer } }
//! # fn main() -> Result<(), fluentsql::Error> {
//! let (person, boss) = (people(), people().alias("boss"));
//! let query = select((person.name, boss.name.alias("boss_name")))
//!     .from(person)
//!     .left_join(boss, boss.id.eq(person.boss_id));
//! # query.to_sql(Dialect::Sqlite)?;
//! # Ok(())
//! # }
//! ```
//!
//! # What does not compile
//!
//! A column the table does not have:
//!
//! ```compile_fail,E0609
//! # use fluentsql::prelude::*;
//! # fluentsql::table! { people { id: Integer, name: Text } }
//! # fn main() {
//! select(people().nmae);
//! # }
//! ```
//!
//! A text against a number:
//!
//! ```compile_fail,E0277
//! # use fluentsql::prelude::*;
//! # fluentsql::table! { people { id: Integer, name: Text } }
//! # fn main() {
//! people().name.eq(10);
//! # }
//! ```
//!
//! `NULL` as if it were a value, which no row would ever equal; it is `is_null()`:
//!
//! ```compile_fail,E0277
//! # use fluentsql::prelude::*;
//! # fluentsql::table! { people { id: Integer, name: Text } }
//! # fn main() {
//! people().name.eq(None::<String>);
//! # }
//! ```
//!
//! The same when it is given to the column:
//!
//! ```compile_fail,E0277
//! # use fluentsql::prelude::*;
//! # fluentsql::table! { people { id: Integer, name: Text } }
//! # fn main() {
//! people().id.to("ten");
//! # }
//! ```
//!
//! A column that is no condition:
//!
//! ```compile_fail,E0277
//! # use fluentsql::prelude::*;
//! # fluentsql::table! { people { id: Integer, name: Text } }
//! # fn main() {
//! select(people()).from(people()).filter(people().name);
//! # }
//! ```

#![forbid(unsafe_code)]

mod change;
mod condition;
mod define;
mod dialect;
mod error;
mod expr;
mod func;
#[cfg(feature = "portadb")]
#[path = "run.rs"]
pub mod portadb;
mod query;
mod select;
mod table;
pub mod types;
mod value;
mod writer;

pub use change::{
    Always, Assignable, Assignment, Assignments, Delete, Insert, Perhaps, Update, delete_from,
    insert_into, update,
};
pub use condition::{Condition, Predicate};
pub use define::{
    AlterTable, CreateIndex, CreateTable, CreateView, Defined, Definition, Describes, Drop, Gone,
    add_column, change_column, create_index, create_table, create_view, drop_column, drop_index,
    drop_table, drop_view, rename_column, rename_table,
};
pub use dialect::{Dialect, Placeholders};
pub use error::Error;
pub use expr::{Column, Expr, Expression, Node, Operand, Truth, output};
pub use fluentsql_macros::{schema, table};
pub use func::{
    Case, Dated, Functions, Number, Term, Wider, case, constant, count_rows, now, today,
};
pub use query::{Query, Statement};
pub use select::{
    Aliased, Compound, Item, Members, Order, Ordering, Rows, Select, Selection, Single, exists,
    select,
};
pub use table::{Relation, Source, Table, With, with, with_recursive};
pub use value::Value;

/// What a file that writes queries needs.
pub mod prelude {
    pub use crate::{
        Dialect, Expression, Functions, Gone, Query, Rows, Value, add_column, case, change_column,
        constant, count_rows, create_index, create_table, create_view, delete_from, drop_column,
        drop_index, drop_table, drop_view, exists, insert_into, rename_column, rename_table,
        select, update, with, with_recursive,
    };
}
