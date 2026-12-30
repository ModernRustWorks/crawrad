use crate::error::Error;
use crate::expr::Column;
use crate::select::{Body, Item, Rows};
use crate::types::SqlType;

/// A table of the database, as the macros write it: a struct with a field for each column.
pub trait Table: Copy {
    /// Where its rows come from, and the name they answer by.
    fn source(&self) -> Source;
    /// Every column, in the order of the table.
    fn items(&self) -> Vec<Item>;
}

/// Where the rows of a [`Table`] come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source {
    /// The schema that holds the table, when it has to be said.
    pub schema: Option<&'static str>,
    /// The table's name in the database.
    pub table: &'static str,
    /// The name the query knows it by: its own, or the one `alias` gave.
    pub name: &'static str,
}

impl Source {
    /// Whether the query has to say what it calls the table.
    pub(crate) fn is_renamed(&self) -> bool {
        self.schema.is_some() || self.name != self.table
    }
}

/// How a named query stands to itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reads {
    /// It does not read its own rows.
    Others,
    /// It does: [`with_recursive`].
    Itself,
    /// It is its own rows, as the query that finds the next ones reads them.
    Found,
}

/// A query with a name, to be read as a table. [`with`] and [`with_recursive`] make one.
#[derive(Debug, Clone, PartialEq)]
pub struct With {
    pub(crate) with: &'static str,
    pub(crate) name: &'static str,
    pub(crate) body: Box<Body>,
    pub(crate) reads: Reads,
}

/// Names `query`, so that another reads its result as a table: SQL's `WITH`, which the
/// statement that uses it writes by itself.
///
/// ```
/// use fluentsql::prelude::*;
/// use fluentsql::types::{Decimal, Integer};
/// # fluentsql::table! { orders { id: Integer, customer_id: Integer, total: Decimal } }
/// # fluentsql::table! { customers { id: Integer, name: Text } }
/// # fn main() -> Result<(), fluentsql::Error> {
/// let (c, o) = (customers(), orders());
/// let spent = with(
///     "spent",
///     select((o.customer_id, o.total.sum().alias("total")))
///         .from(o)
///         .group_by(o.customer_id),
/// );
/// let total = spent.column::<Decimal>("total");
/// let best = select((c.name, total))
///     .from(c)
///     .join(&spent, spent.column::<Integer>("customer_id").eq(c.id))
///     .order_by(total.desc())
///     .limit(10);
/// # best.to_sql(Dialect::Sqlite)?;
/// # Ok(())
/// # }
/// ```
pub fn with(name: &'static str, query: impl Rows) -> With {
    With {
        with: name,
        name,
        body: Box::new(query.body()),
        reads: Reads::Others,
    }
}

/// Names a query that goes on from its own rows: a tree, a chain, a list of parts made of
/// parts. `first` gives the rows it begins with; `next` receives what was found last, and
/// gives the query that finds more from it, until there is nothing else.
///
/// Its columns have the names and the types that `first` gives them. The rows of a circle
/// have no end: put in `next` a limit of your own, such as the level below.
///
/// ```
/// use fluentsql::prelude::*;
/// use fluentsql::types::Integer;
/// # fluentsql::table! { people { id: Integer, name: Text, boss_id: Integer } }
/// # fn main() -> Result<(), fluentsql::Error> {
/// let p = people();
/// let team = with_recursive(
///     "team",
///     select((p.id, constant::<Integer>(0).alias("level")))
///         .from(p)
///         .filter(p.boss_id.is_null()),
///     |team| {
///         let level = team.column::<Integer>("level");
///         select((p.id, level + 1))
///             .from(p)
///             .join(team, team.column::<Integer>("id").eq(p.boss_id))
///             .filter(level.lt(20))
///     },
/// );
/// let level = team.column::<Integer>("level");
/// let everyone = select((p.name, level))
///     .from(p)
///     .join(&team, team.column::<Integer>("id").eq(p.id))
///     .order_by(level);
/// assert!(everyone.to_sql(Dialect::Postgres)?.sql.starts_with("WITH RECURSIVE"));
/// # Ok(())
/// # }
/// ```
pub fn with_recursive<R: Rows>(
    name: &'static str,
    first: impl Rows,
    next: impl FnOnce(&With) -> R,
) -> With {
    let found = With {
        reads: Reads::Found,
        ..with(name, first)
    };
    let next = next(&found).body();
    let body = Body::and_all(*found.body, next);
    With {
        with: name,
        name,
        body: Box::new(body),
        reads: Reads::Itself,
    }
}

impl With {
    /// The column `name` of its result, whose values are of type `T`. A name the query does
    /// not give is [`Error::NoSuchColumn`] when the statement is written.
    #[must_use]
    pub fn column<T: SqlType>(&self, name: &'static str) -> Column<T> {
        Column::new(self.name, name)
    }

    /// The same query by another name, to have it twice in a statement.
    #[must_use]
    pub fn alias(&self, name: &'static str) -> Self {
        With {
            name,
            ..self.clone()
        }
    }

    /// The names of its columns, in order.
    pub(crate) fn columns(&self) -> Result<Vec<String>, Error> {
        self.body
            .items()
            .iter()
            .map(|item| {
                item.output()
                    .map(str::to_string)
                    .ok_or(Error::NamelessColumn(self.with))
            })
            .collect()
    }
}

/// What a `from` or a join takes: a [`Table`], or a query named by [`with`].
pub trait Relation {
    #[doc(hidden)]
    fn relation(self) -> Related;
}

/// Where the rows of a query come from.
#[doc(hidden)]
#[derive(Debug, Clone, PartialEq)]
pub enum Related {
    Table(Source),
    With(With),
}

impl<T: Table> Relation for T {
    fn relation(self) -> Related {
        Related::Table(self.source())
    }
}

impl Relation for With {
    fn relation(self) -> Related {
        Related::With(self)
    }
}

impl Relation for &With {
    fn relation(self) -> Related {
        Related::With(self.clone())
    }
}
