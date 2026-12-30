//! The statements that change rows.

use crate::condition::{Condition, Predicate};
use crate::dialect::{Dialect, Placeholders};
use crate::error::Error;
use crate::expr::{Column, Expression, Node, Operand, Piece};
use crate::query::{Query, Statement};
use crate::select::{Body, Item, Rows, Selection};
use crate::table::{Source, Table};
use crate::types::SqlType;
use crate::writer::Writer;

/// A column and the value it gets, made by [`Column::to`].
#[derive(Debug, Clone)]
pub struct Assignment {
    pub(crate) table: &'static str,
    pub(crate) column: &'static str,
    pub(crate) value: Node,
}

/// What a column of type `T` can be given: what compares with it, or an `Option` of that,
/// where `None` is `NULL`. `Way` is one or the other, and the compiler finds it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be given to a column of type `{T}`",
    label = "not a value for `{T}`"
)]
pub trait Assignable<T: SqlType, Way> {
    /// The piece of the statement it is.
    fn into_assigned(self) -> Node;
}

/// The [`Assignable`] that is a value.
#[derive(Debug)]
pub struct Always;

/// The [`Assignable`] that is an `Option` of one.
#[derive(Debug)]
pub struct Perhaps;

impl<T: SqlType, V: Operand<T>> Assignable<T, Always> for V {
    fn into_assigned(self) -> Node {
        self.into_node()
    }
}

impl<T: SqlType, V: Operand<T>> Assignable<T, Perhaps> for Option<V> {
    fn into_assigned(self) -> Node {
        self.map_or(Node(Piece::Null), Operand::into_node)
    }
}

impl<T: SqlType> Column<T> {
    /// This column with `value`, in an [`insert_into`] or an [`update`]. `None` is `NULL`.
    #[must_use]
    pub fn to<Way>(self, value: impl Assignable<T, Way>) -> Assignment {
        Assignment {
            table: self.table(),
            column: self.name(),
            value: value.into_assigned().beside(&self.node()),
        }
    }
}

/// The columns of a row and their values: one [`Assignment`], or a tuple or list of them.
pub trait Assignments {
    /// Each of them, in order.
    fn assignments(self) -> Vec<Assignment>;
}

impl Assignments for Assignment {
    fn assignments(self) -> Vec<Assignment> {
        vec![self]
    }
}

impl<A: Assignments> Assignments for Vec<A> {
    fn assignments(self) -> Vec<Assignment> {
        self.into_iter()
            .flat_map(Assignments::assignments)
            .collect()
    }
}

/// `None` leaves the column out.
impl<A: Assignments> Assignments for Option<A> {
    fn assignments(self) -> Vec<Assignment> {
        self.map(Assignments::assignments).unwrap_or_default()
    }
}

/// An `INSERT` being put together. [`insert_into`] begins one.
#[derive(Debug, Clone)]
#[must_use = "a query does nothing until `to_sql` writes it"]
pub struct Insert {
    pub(crate) into: Source,
    pub(crate) rows: Vec<Vec<Assignment>>,
    /// Rows that come from a query, and the columns they fill.
    pub(crate) query: Option<(Vec<Item>, Body)>,
    pub(crate) returning: Vec<Item>,
    pub(crate) conflict: Option<Conflict>,
}

/// What an insert does with a row that is already there.
#[derive(Debug, Clone)]
pub(crate) struct Conflict {
    /// What tells one row from another.
    pub(crate) key: Vec<Item>,
    /// What the row that is there takes from the new one: nothing, and it stays as it is.
    pub(crate) update: Vec<Item>,
}

/// Begins an `INSERT` into `table`.
///
/// ```
/// use fluentsql::prelude::*;
/// # fluentsql::table! { people { id: Integer, name: Text, city: Text } }
/// # fn main() -> Result<(), fluentsql::Error> {
/// let p = people();
/// let one = insert_into(p).row((p.name.to("Ana"), p.city.to(None::<&str>)));
/// let many = insert_into(p).rows(["Bruno", "Clara"].map(|name| p.name.to(name)));
/// assert_eq!(
///     many.to_sql(Dialect::Sqlite)?.sql,
///     r#"INSERT INTO "people" ("name") VALUES (?), (?)"#
/// );
/// # one.to_sql(Dialect::Sqlite)?;
/// # Ok(())
/// # }
/// ```
pub fn insert_into(table: impl Table) -> Insert {
    Insert {
        into: table.source(),
        rows: Vec::new(),
        query: None,
        returning: Vec::new(),
        conflict: None,
    }
}

impl Insert {
    /// One more row.
    pub fn row(mut self, values: impl Assignments) -> Self {
        self.rows.push(values.assignments());
        self
    }

    /// Many more rows. All of them give values to the same columns, in the same order.
    pub fn rows<R: Assignments>(mut self, rows: impl IntoIterator<Item = R>) -> Self {
        self.rows
            .extend(rows.into_iter().map(Assignments::assignments));
        self
    }

    /// The rows `query` gives, its columns filling `columns` in order. It takes the place
    /// of any row given before.
    pub fn from_query(mut self, columns: impl Selection, query: impl Rows) -> Self {
        self.query = Some((columns.items(), query.body()));
        self
    }

    /// When there is already a row with the same `key`, that one takes the values of
    /// `columns` from the new, and no row is added: `ON CONFLICT`, or `MERGE`.
    ///
    /// The key is a primary key or a `unique` of the table, and MySQL goes by any of them,
    /// whichever is said here. MySQL also counts two for each row it changes.
    ///
    /// ```
    /// use fluentsql::prelude::*;
    /// # fluentsql::table! { prices { code: Text, price: Decimal } }
    /// # fn main() -> Result<(), fluentsql::Error> {
    /// let p = prices();
    /// let price = insert_into(p)
    ///     .row((p.code.to("A1"), p.price.to("9.90")))
    ///     .or_update(p.code, p.price);
    /// assert!(price.to_sql(Dialect::Sqlite)?.sql.ends_with(
    ///     r#"ON CONFLICT ("code") DO UPDATE SET "price" = excluded."price""#
    /// ));
    /// # Ok(())
    /// # }
    /// ```
    pub fn or_update(mut self, key: impl Selection, columns: impl Selection) -> Self {
        self.conflict = Some(Conflict {
            key: key.items(),
            update: columns.items(),
        });
        self
    }

    /// When there is already a row with the same `key`, that one stays as it is, and no row
    /// is added. See [`or_update`](Insert::or_update).
    pub fn or_ignore(mut self, key: impl Selection) -> Self {
        self.conflict = Some(Conflict {
            key: key.items(),
            update: Vec::new(),
        });
        self
    }

    /// Gives back `columns` of the new rows, such as the number the database chose for
    /// them. MySQL does not have it.
    pub fn returning(mut self, columns: impl Selection) -> Self {
        self.returning.extend(columns.items());
        self
    }

    /// Writes as many statements as `dialect` needs for the rows: each database takes only
    /// so many values at a time, and [`to_sql`](Query::to_sql) refuses more.
    ///
    /// Run them in one transaction, or some rows may go in without the others.
    ///
    /// # Errors
    ///
    /// Those of [`to_sql`](Query::to_sql).
    pub fn to_batches(
        &self,
        dialect: Dialect,
        placeholders: Placeholders,
    ) -> Result<Vec<Statement>, Error> {
        let columns = self.rows.first().map_or(0, Vec::len).max(1);
        let most = (dialect.most_params() / columns)
            .min(dialect.most_rows())
            .max(1);
        let room = |row: &[Assignment]| -> usize {
            row.iter()
                .map(|value| match &value.value.0 {
                    Piece::Param { value, .. } => dialect.bytes(value),
                    _ => 0,
                })
                .sum()
        };
        let mut batches: Vec<&[Vec<Assignment>]> = Vec::new();
        let mut rest = self.rows.as_slice();
        while !rest.is_empty() {
            let mut left = dialect.most_bytes();
            let fits = rest
                .iter()
                .take(most)
                .take_while(|row| match left.checked_sub(room(row)) {
                    Some(after) => {
                        left = after;
                        true
                    }
                    None => false,
                })
                .count();
            let (batch, after) = rest.split_at(fits.max(1));
            batches.push(batch);
            rest = after;
        }
        if batches.len() < 2 {
            return Ok(vec![self.to_sql_with(dialect, placeholders)?]);
        }
        batches
            .into_iter()
            .map(|rows| {
                let batch = Insert {
                    into: self.into,
                    rows: rows.to_vec(),
                    query: None,
                    returning: self.returning.clone(),
                    conflict: self.conflict.clone(),
                };
                batch.to_sql_with(dialect, placeholders)
            })
            .collect()
    }
}

impl Query for Insert {
    fn write(&self, writer: &mut Writer) -> Result<(), Error> {
        writer.insert(self)
    }
}

/// Which rows a change reaches.
#[derive(Debug, Clone)]
pub(crate) enum Reach {
    /// Nobody said yet.
    Unsaid,
    Every,
    Where(Condition),
}

impl Reach {
    fn narrow(self, test: impl Predicate) -> Self {
        match (self, test.condition()) {
            (reach, None) => reach,
            (Reach::Where(before), Some(test)) => Reach::Where(before.and(test)),
            (_, Some(test)) => Reach::Where(test),
        }
    }
}

/// An `UPDATE` being put together. [`update`] begins one.
#[derive(Debug, Clone)]
#[must_use = "a query does nothing until `to_sql` writes it"]
pub struct Update {
    pub(crate) table: Source,
    pub(crate) set: Vec<Assignment>,
    pub(crate) reach: Reach,
}

/// Begins an `UPDATE` of `table`.
///
/// ```
/// use fluentsql::prelude::*;
/// # fluentsql::table! { people { id: Integer, name: Text, city: Text } }
/// # fn main() -> Result<(), fluentsql::Error> {
/// let p = people();
/// let moved = update(p).set(p.city.to("Recife")).filter(p.id.eq(7));
/// assert_eq!(
///     moved.to_sql(Dialect::Sqlite)?.sql,
///     r#"UPDATE "people" SET "city" = ? WHERE "people"."id" = ?"#
/// );
/// # Ok(())
/// # }
/// ```
pub fn update(table: impl Table) -> Update {
    Update {
        table: table.source(),
        set: Vec::new(),
        reach: Reach::Unsaid,
    }
}

impl Update {
    /// The columns that change, and to what. Called again, it changes these too.
    pub fn set(mut self, values: impl Assignments) -> Self {
        self.set.extend(values.assignments());
        self
    }

    /// `WHERE`: only the rows that pass. Called again, a row has to pass both.
    pub fn filter(mut self, test: impl Predicate) -> Self {
        self.reach = self.reach.narrow(test);
        self
    }

    /// Changes every row of the table. Without this and without a `filter` the update is
    /// refused, for one left out by mistake would change them all.
    pub fn all_rows(mut self) -> Self {
        if matches!(self.reach, Reach::Unsaid) {
            self.reach = Reach::Every;
        }
        self
    }
}

impl Query for Update {
    fn write(&self, writer: &mut Writer) -> Result<(), Error> {
        writer.update(self)
    }
}

/// A `DELETE` being put together. [`delete_from`] begins one.
#[derive(Debug, Clone)]
#[must_use = "a query does nothing until `to_sql` writes it"]
pub struct Delete {
    pub(crate) from: Source,
    pub(crate) reach: Reach,
}

/// Begins a `DELETE` from `table`.
///
/// ```
/// use fluentsql::prelude::*;
/// # fluentsql::table! { people { id: Integer, name: Text, city: Text } }
/// # fn main() -> Result<(), fluentsql::Error> {
/// let p = people();
/// let gone = delete_from(p).filter(p.city.is_null());
/// assert_eq!(
///     gone.to_sql(Dialect::Sqlite)?.sql,
///     r#"DELETE FROM "people" WHERE "people"."city" IS NULL"#
/// );
/// // A filter left out by mistake does not empty the table.
/// assert!(delete_from(p).to_sql(Dialect::Sqlite).is_err());
/// # Ok(())
/// # }
/// ```
pub fn delete_from(table: impl Table) -> Delete {
    Delete {
        from: table.source(),
        reach: Reach::Unsaid,
    }
}

impl Delete {
    /// `WHERE`: only the rows that pass. Called again, a row has to pass both.
    pub fn filter(mut self, test: impl Predicate) -> Self {
        self.reach = self.reach.narrow(test);
        self
    }

    /// Deletes every row of the table. Without this and without a `filter` the delete is
    /// refused.
    pub fn all_rows(mut self) -> Self {
        if matches!(self.reach, Reach::Unsaid) {
            self.reach = Reach::Every;
        }
        self
    }
}

impl Query for Delete {
    fn write(&self, writer: &mut Writer) -> Result<(), Error> {
        writer.delete(self)
    }
}
