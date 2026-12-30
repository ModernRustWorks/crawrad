//! The statements that make tables, indexes and views, and change them.
//!
//! A database takes no parameter here, so a default, a check and the query of a view are
//! written in the SQL, each text and number in the form that database reads. They are for
//! the program to say, never for the person who uses it.

use std::marker::PhantomData;

use crate::condition::{Condition, Predicate};
use crate::error::Error;
use crate::expr::{Column, Kind, Node, Operand};
use crate::query::Query;
use crate::select::{Body, Item, Order, Ordering, Rows, Selection};
use crate::table::{Source, Table};
use crate::types::{Comparable, Decimal, Integer, SqlType, Text};
use crate::writer::Writer;

/// What a column is in its table, whatever the type of its values.
#[derive(Debug, Clone)]
pub struct Definition {
    pub(crate) table: &'static str,
    pub(crate) name: &'static str,
    pub(crate) kind: Kind,
    /// The type said by its name in the database.
    pub(crate) written: Option<&'static str>,
    /// The name of a type of the person's own, as [`Column::typed`] says it.
    pub(crate) own: Option<&'static str>,
    pub(crate) size: Option<u32>,
    pub(crate) digits: Option<(u8, u8)>,
    pub(crate) big: bool,
    pub(crate) required: bool,
    pub(crate) unique: bool,
    pub(crate) key: bool,
    pub(crate) numbered: bool,
    pub(crate) default: Option<Node>,
    pub(crate) refers: Option<Reference>,
}

/// The column of another table that a value has to be in.
#[derive(Debug, Clone)]
pub(crate) struct Reference {
    pub(crate) table: Source,
    pub(crate) of: &'static str,
    pub(crate) column: &'static str,
    pub(crate) gone: Option<Gone>,
}

/// What becomes of a row when the one it refers to is deleted. Without any of them, that
/// one cannot be deleted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gone {
    /// It is deleted too.
    Delete,
    /// It refers to none: its column is `NULL`.
    Forget,
}

/// A column of type `T` being defined. [`Column::define`] begins one.
#[derive(Debug, Clone)]
#[must_use = "a column is defined in a `create_table`, an `add_column` or a `change_column`"]
pub struct Defined<T> {
    definition: Definition,
    kind: PhantomData<T>,
}

/// What a [`create_table`] takes for a column: the column, or what [`Column::define`] says
/// of it.
pub trait Describes {
    /// What it says.
    fn definition(self) -> Definition;
}

impl<T: SqlType> Describes for Column<T> {
    fn definition(self) -> Definition {
        self.define().definition
    }
}

impl<T: SqlType> Describes for Defined<T> {
    fn definition(self) -> Definition {
        self.definition
    }
}

impl<T: SqlType> Column<T> {
    /// Begins to say what this column is in its table. Each database gets the type it has
    /// for a `T`, and the column may be `NULL` until [`required`](Defined::required).
    pub fn define(self) -> Defined<T> {
        Defined {
            definition: Definition {
                table: self.table(),
                name: self.name(),
                kind: T::KIND,
                written: None,
                own: self.own(),
                size: None,
                digits: None,
                big: false,
                required: false,
                unique: false,
                key: false,
                numbered: false,
                default: None,
                refers: None,
            },
            kind: PhantomData,
        }
    }
}

impl<T: SqlType> Defined<T> {
    /// `NOT NULL`
    pub fn required(mut self) -> Self {
        self.definition.required = true;
        self
    }

    /// `UNIQUE`: no two rows with the same value. SQL Server counts `NULL` as a value, and
    /// takes it in one row only.
    pub fn unique(mut self) -> Self {
        self.definition.unique = true;
        self
    }

    /// `PRIMARY KEY`. For more than one column see [`CreateTable::key`].
    pub fn key(mut self) -> Self {
        self.definition.key = true;
        self
    }

    /// `DEFAULT`: what a new row has when it says nothing. A value, or [`now`](crate::now)
    /// and [`today`](crate::today).
    pub fn default(mut self, value: impl Operand<T>) -> Self {
        self.definition.default = Some(value.into_node());
        self
    }

    /// `REFERENCES`: the value has to be in `column` of `table`.
    pub fn refers<U: SqlType>(mut self, table: impl Table, column: Column<U>) -> Self
    where
        T: Comparable<U>,
    {
        self.definition.refers = Some(Reference {
            table: table.source(),
            of: column.table(),
            column: column.name(),
            gone: None,
        });
        self
    }

    /// What becomes of the row when the one it [`refers`](Defined::refers) to is deleted.
    pub fn when_gone(mut self, gone: Gone) -> Self {
        if let Some(refers) = &mut self.definition.refers {
            refers.gone = Some(gone);
        }
        self
    }

    /// The type by its name in the database, for one that has no name in every database:
    /// `"citext"`, `"geometry"`. It is written as it is.
    pub fn sql_type(mut self, name: &'static str) -> Self {
        self.definition.written = Some(name);
        self
    }
}

impl Defined<Integer> {
    /// Of 64 bits, where the usual is 32: up to nine quintillion instead of two thousand
    /// million. A column refers to one of the same size.
    pub fn big(mut self) -> Self {
        self.definition.big = true;
        self
    }

    /// The key of the table, which the database numbers by itself.
    pub fn numbered(mut self) -> Self {
        self.definition.numbered = true;
        self
    }
}

impl Defined<Text> {
    /// At most `size` characters. Without it, as long as it comes: MySQL and SQL Server
    /// then take it in no key and no index.
    pub fn size(mut self, size: u32) -> Self {
        self.definition.size = Some(size);
        self
    }
}

impl Defined<Decimal> {
    /// `total` digits, `decimals` of them after the point: `digits(12, 2)` goes up to
    /// 9999999999.99. It has to be said, for a database that is not told may round.
    pub fn digits(mut self, total: u8, decimals: u8) -> Self {
        self.definition.digits = Some((total, decimals));
        self
    }
}

/// A `CREATE TABLE` being put together. [`create_table`] begins one.
#[derive(Debug, Clone)]
#[must_use = "a query does nothing until `to_sql` writes it"]
pub struct CreateTable {
    pub(crate) table: Source,
    pub(crate) if_absent: bool,
    pub(crate) columns: Vec<Definition>,
    pub(crate) key: Vec<Item>,
    pub(crate) unique: Vec<Vec<Item>>,
    pub(crate) checks: Vec<Condition>,
}

/// Begins a `CREATE TABLE`.
///
/// The columns are the ones the queries use, so the table that is made is the one they are
/// checked against.
///
/// ```
/// use fluentsql::{now, prelude::*};
/// # fluentsql::table! { customers { id: Integer, name: Text } }
/// # fluentsql::table! { orders { id: Integer, customer_id: Integer, total: Decimal, made: DateTime } }
/// # fn main() -> Result<(), fluentsql::Error> {
/// let (c, o) = (customers(), orders());
/// let first = create_table(c)
///     .column(c.id.define().numbered())
///     .column(c.name.define().size(60).required());
/// let then = create_table(o)
///     .column(o.id.define().numbered())
///     .column(o.customer_id.define().required().refers(c, c.id).when_gone(Gone::Delete))
///     .column(o.total.define().digits(12, 2).required())
///     .column(o.made.define().required().default(now()))
///     .check(o.total.ge(0));
///
/// assert_eq!(
///     first.to_sql(Dialect::Postgres)?.sql,
///     r#"CREATE TABLE "customers" ("id" INTEGER GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY, "name" VARCHAR(60) NOT NULL)"#
/// );
/// # then.to_sql(Dialect::Postgres)?;
/// # Ok(())
/// # }
/// ```
pub fn create_table(table: impl Table) -> CreateTable {
    CreateTable {
        table: table.source(),
        if_absent: false,
        columns: Vec::new(),
        key: Vec::new(),
        unique: Vec::new(),
        checks: Vec::new(),
    }
}

impl CreateTable {
    /// One more column.
    pub fn column(mut self, column: impl Describes) -> Self {
        self.columns.push(column.definition());
        self
    }

    /// Does nothing when there is already a table with this name, whatever its columns.
    pub fn if_absent(mut self) -> Self {
        self.if_absent = true;
        self
    }

    /// `PRIMARY KEY` of these columns together.
    pub fn key(mut self, columns: impl Selection) -> Self {
        self.key = columns.items();
        self
    }

    /// `UNIQUE` of these columns together. It may be said more than once.
    pub fn unique(mut self, columns: impl Selection) -> Self {
        self.unique.push(columns.items());
        self
    }

    /// `CHECK`: every row has to pass. It may be said more than once.
    pub fn check(mut self, test: impl Predicate) -> Self {
        self.checks.extend(test.condition());
        self
    }
}

impl Query for CreateTable {
    fn write(&self, writer: &mut Writer) -> Result<(), Error> {
        writer.create_table(self)
    }
}

/// A `CREATE INDEX` being put together. [`create_index`] begins one.
#[derive(Debug, Clone)]
#[must_use = "a query does nothing until `to_sql` writes it"]
pub struct CreateIndex {
    pub(crate) name: String,
    pub(crate) table: Source,
    pub(crate) if_absent: bool,
    pub(crate) unique: bool,
    pub(crate) on: Vec<Order>,
    pub(crate) filter: Option<Condition>,
}

/// Begins a `CREATE INDEX` called `name`, on `table`.
///
/// ```
/// use fluentsql::prelude::*;
/// # fluentsql::table! { orders { id: Integer, customer_id: Integer, day: Date } }
/// # fn main() -> Result<(), fluentsql::Error> {
/// let o = orders();
/// let index = create_index("orders_by_customer", o).on((o.customer_id, o.day.desc()));
/// assert_eq!(
///     index.to_sql(Dialect::Sqlite)?.sql,
///     r#"CREATE INDEX "orders_by_customer" ON "orders" ("customer_id", "day" DESC)"#
/// );
/// # Ok(())
/// # }
/// ```
pub fn create_index(name: impl Into<String>, table: impl Table) -> CreateIndex {
    CreateIndex {
        name: name.into(),
        table: table.source(),
        if_absent: false,
        unique: false,
        on: Vec::new(),
        filter: None,
    }
}

impl CreateIndex {
    /// What it puts in order, the first before the others.
    pub fn on(mut self, columns: impl Ordering) -> Self {
        self.on.extend(columns.orders());
        self
    }

    /// `UNIQUE`: no two rows with the same.
    pub fn unique(mut self) -> Self {
        self.unique = true;
        self
    }

    /// `WHERE`: only the rows that pass are in it. MySQL does not have it.
    pub fn filter(mut self, test: impl Predicate) -> Self {
        if let Some(test) = test.condition() {
            self.filter = Some(match self.filter {
                Some(before) => before.and(test),
                None => test,
            });
        }
        self
    }

    /// Does nothing when the table already has an index with this name. MySQL does not
    /// have it.
    pub fn if_absent(mut self) -> Self {
        self.if_absent = true;
        self
    }
}

impl Query for CreateIndex {
    fn write(&self, writer: &mut Writer) -> Result<(), Error> {
        writer.create_index(self)
    }
}

/// A `CREATE VIEW` being put together. [`create_view`] begins one.
#[derive(Debug, Clone)]
#[must_use = "a query does nothing until `to_sql` writes it"]
pub struct CreateView {
    pub(crate) name: String,
    pub(crate) body: Body,
    pub(crate) replaces: bool,
}

/// Begins a `CREATE VIEW` called `name`, with the rows `query` gives.
///
/// ```
/// use fluentsql::prelude::*;
/// # fluentsql::table! { customers { id: Integer, name: Text, city: Text } }
/// # fn main() -> Result<(), fluentsql::Error> {
/// let c = customers();
/// let here = select((c.id, c.name)).from(c).filter(c.city.eq("Recife"));
/// assert_eq!(
///     create_view("in_recife", here).to_sql(Dialect::Sqlite)?.sql,
///     r#"CREATE VIEW "in_recife" AS SELECT "customers"."id", "customers"."name" FROM "customers" WHERE "customers"."city" = 'Recife'"#
/// );
/// # Ok(())
/// # }
/// ```
pub fn create_view(name: impl Into<String>, query: impl Rows) -> CreateView {
    CreateView {
        name: name.into(),
        body: query.body(),
        replaces: false,
    }
}

impl CreateView {
    /// Takes the place of the view with this name, if there is one. SQLite does not have
    /// it: drop the view first.
    pub fn or_replace(mut self) -> Self {
        self.replaces = true;
        self
    }
}

impl Query for CreateView {
    fn write(&self, writer: &mut Writer) -> Result<(), Error> {
        writer.create_view(self)
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Dropped {
    Table(Source),
    Index(String, Source),
    View(String),
}

/// A `DROP`. [`drop_table`], [`drop_index`] and [`drop_view`] make one.
#[derive(Debug, Clone)]
#[must_use = "a query does nothing until `to_sql` writes it"]
pub struct Drop {
    pub(crate) what: Dropped,
    pub(crate) if_exists: bool,
}

/// `DROP TABLE`, with all its rows.
pub fn drop_table(table: impl Table) -> Drop {
    dropped(Dropped::Table(table.source()))
}

/// `DROP INDEX`, of the index `name` of `table`.
pub fn drop_index(name: impl Into<String>, table: impl Table) -> Drop {
    dropped(Dropped::Index(name.into(), table.source()))
}

/// `DROP VIEW`
pub fn drop_view(name: impl Into<String>) -> Drop {
    dropped(Dropped::View(name.into()))
}

fn dropped(what: Dropped) -> Drop {
    Drop {
        what,
        if_exists: false,
    }
}

impl Drop {
    /// Does nothing when there is none. MySQL does not have it for an index.
    pub fn if_exists(mut self) -> Self {
        self.if_exists = true;
        self
    }
}

impl Query for Drop {
    fn write(&self, writer: &mut Writer) -> Result<(), Error> {
        writer.dropped(self)
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Change {
    Add(Box<Definition>),
    Define(Box<Definition>),
    Drop(String),
    RenameColumn { from: String, to: &'static str },
    RenameTable { from: String },
}

/// An `ALTER TABLE`, which makes one change. [`add_column`], [`drop_column`],
/// [`change_column`], [`rename_column`] and [`rename_table`] make one.
#[derive(Debug, Clone)]
#[must_use = "a query does nothing until `to_sql` writes it"]
pub struct AlterTable {
    pub(crate) table: Source,
    pub(crate) change: Change,
}

fn altered(table: impl Table, change: Change) -> AlterTable {
    AlterTable {
        table: table.source(),
        change,
    }
}

/// `ALTER TABLE ... ADD`: `table` gets `column`. A `required` one needs a `default` when
/// there are rows, for they get it too.
///
/// ```
/// use fluentsql::prelude::*;
/// # fluentsql::table! { orders { id: Integer, paid: Bool } }
/// # fn main() -> Result<(), fluentsql::Error> {
/// let o = orders();
/// let change = add_column(o, o.paid.define().required().default(false));
/// assert_eq!(
///     change.to_sql(Dialect::Postgres)?.sql,
///     r#"ALTER TABLE "orders" ADD COLUMN "paid" BOOLEAN DEFAULT FALSE NOT NULL"#
/// );
/// # Ok(())
/// # }
/// ```
pub fn add_column(table: impl Table, column: impl Describes) -> AlterTable {
    altered(table, Change::Add(Box::new(column.definition())))
}

/// `ALTER TABLE ... DROP COLUMN`, with all its values.
pub fn drop_column(table: impl Table, column: impl Into<String>) -> AlterTable {
    altered(table, Change::Drop(column.into()))
}

/// The column gets this type, and is `required` and has a `default` or not, as `column`
/// says. SQLite does not have it.
///
/// Its keys, and what it is `unique` in or `refers` to, stay as they are.
pub fn change_column(table: impl Table, column: impl Describes) -> AlterTable {
    altered(table, Change::Define(Box::new(column.definition())))
}

/// `ALTER TABLE ... RENAME COLUMN`: the column called `from` gets the name of `to`.
pub fn rename_column<T: SqlType>(
    table: impl Table,
    from: impl Into<String>,
    to: Column<T>,
) -> AlterTable {
    let change = Change::RenameColumn {
        from: from.into(),
        to: to.name(),
    };
    altered(table, change)
}

/// `ALTER TABLE ... RENAME`: the table called `from` gets the name of `to`.
pub fn rename_table(from: impl Into<String>, to: impl Table) -> AlterTable {
    altered(to, Change::RenameTable { from: from.into() })
}

impl Query for AlterTable {
    fn write(&self, writer: &mut Writer) -> Result<(), Error> {
        writer.alter_table(self)
    }
}
