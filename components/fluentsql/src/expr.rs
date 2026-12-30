use std::marker::PhantomData;

use crate::condition::{Condition, Test};
use crate::func::Func;
use crate::select::{Aliased, Body, Members, Order};
use crate::types::{Bool, Comparable, Flag, Other, SqlType, Text};
use crate::value::Value;

/// [`SqlType`] as a value, for the writer.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Integer,
    Real,
    Decimal,
    Text,
    Bool,
    Flag,
    Date,
    Time,
    DateTime,
    Uuid,
    Json,
    Bytes,
    Other,
}

/// A piece of a statement, with its type already checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Node(pub(crate) Piece);

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Piece {
    Column {
        table: &'static str,
        name: &'static str,
        kind: Kind,
        /// The name of the type in its database, for one [`Kind::Other`] says nothing of.
        own: Option<&'static str>,
    },
    Null,
    /// A column of the result, by the name it has there.
    Output(String),
    Call {
        func: Func,
        args: Vec<Node>,
    },
    Math {
        op: &'static str,
        left: Box<Node>,
        right: Box<Node>,
    },
    Case {
        when: Vec<(Test, Node)>,
        other: Option<Box<Node>>,
    },
    Query(Box<Body>),
    Param {
        value: Value,
        kind: Kind,
        /// The type the column beside it has in its database.
        own: Option<&'static str>,
    },
}

impl Node {
    /// `value` as a parameter where a `T` is expected.
    ///
    /// It is what an [`Operand`] of your own gives back, for a type of another crate:
    ///
    /// ```
    /// use fluentsql::{Node, Operand, Value, types::Date};
    ///
    /// struct Day { year: u16, month: u8, day: u8 }
    ///
    /// impl Operand<Date> for Day {
    ///     fn into_node(self) -> Node {
    ///         let text = format!("{:04}-{:02}-{:02}", self.year, self.month, self.day);
    ///         Node::value::<Date>(Value::Text(text))
    ///     }
    /// }
    /// ```
    #[must_use]
    pub fn value<T: SqlType>(value: Value) -> Self {
        Node(Piece::Param {
            value,
            kind: T::KIND,
            own: None,
        })
    }

    /// This piece where it meets `column`: a value learns the type the column was given.
    pub(crate) fn beside(mut self, column: &Node) -> Self {
        if let (Piece::Param { own, .. }, Piece::Column { own: Some(of), .. }) =
            (&mut self.0, &column.0)
        {
            *own = Some(of);
        }
        self
    }
}

/// What can stand beside a `T` in a comparison: a value, or another column.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be compared with a column of type `{T}`",
    label = "not a value for `{T}`"
)]
pub trait Operand<T: SqlType> {
    /// The piece of the statement it is.
    fn into_node(self) -> Node;
}

/// A column of a table, with the type of its values.
#[derive(Debug)]
pub struct Column<T> {
    table: &'static str,
    name: &'static str,
    own: Option<&'static str>,
    kind: PhantomData<T>,
}

impl<T> Clone for Column<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Column<T> {}

impl<T: SqlType> Column<T> {
    /// The column `name` of `table`. The macros write this; use them instead.
    #[must_use]
    pub const fn new(table: &'static str, name: &'static str) -> Self {
        Column {
            table,
            name,
            own: None,
            kind: PhantomData,
        }
    }

    /// The column with the name its type has in the database, such as an enumeration of
    /// PostgreSQL, which takes a text only when told what it is.
    #[must_use]
    pub const fn typed(self, own: &'static str) -> Self {
        Column {
            own: Some(own),
            ..self
        }
    }

    pub(crate) const fn table(&self) -> &'static str {
        self.table
    }

    /// The name of its type, when [`typed`](Column::typed) said it.
    pub(crate) const fn own(&self) -> Option<&'static str> {
        self.own
    }

    /// The column's name in the database.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

impl<T: SqlType> Expression for Column<T> {
    type Sql = T;

    fn node(&self) -> Node {
        Node(Piece::Column {
            table: self.table,
            name: self.name,
            kind: T::KIND,
            own: self.own,
        })
    }
}

impl<T: Comparable<U>, U: SqlType> Operand<T> for Column<U> {
    fn into_node(self) -> Node {
        self.node()
    }
}

/// A value made from others: a total, a text put together, a choice.
#[derive(Debug, Clone)]
pub struct Expr<T> {
    piece: Piece,
    kind: PhantomData<T>,
}

impl<T: SqlType> Expr<T> {
    pub(crate) fn new(piece: Piece) -> Self {
        Expr {
            piece,
            kind: PhantomData,
        }
    }
}

impl<T: SqlType> Expression for Expr<T> {
    type Sql = T;

    fn node(&self) -> Node {
        Node(self.piece.clone())
    }
}

impl<T: Comparable<U>, U: SqlType> Operand<T> for Expr<U> {
    fn into_node(self) -> Node {
        Node(self.piece)
    }
}

/// The column of the result called `name`, in an `order_by`: the only way to order two
/// queries put together.
///
/// ```
/// use fluentsql::{output, prelude::*};
/// # fluentsql::table! { customers { id: Integer, name: Text } }
/// # fluentsql::table! { suppliers { id: Integer, name: Text } }
/// # fn main() -> Result<(), fluentsql::Error> {
/// let (c, s) = (customers(), suppliers());
/// let everyone = select(c.name).from(c)
///     .union(select(s.name).from(s))
///     .order_by(output("name"));
/// # everyone.to_sql(Dialect::Sqlite)?;
/// # Ok(())
/// # }
/// ```
#[must_use]
pub fn output(name: impl Into<String>) -> Expr<Other> {
    Expr::new(Piece::Output(name.into()))
}

/// Something with a value in each row, and what can be asked of it.
pub trait Expression: Sized {
    /// The type of its values.
    type Sql: SqlType;

    /// The piece of the statement it is.
    fn node(&self) -> Node;

    /// `=`
    fn eq(self, other: impl Operand<Self::Sql>) -> Condition {
        compare(self, "=", other)
    }

    /// `<>`
    fn ne(self, other: impl Operand<Self::Sql>) -> Condition {
        compare(self, "<>", other)
    }

    /// `>`
    fn gt(self, other: impl Operand<Self::Sql>) -> Condition {
        compare(self, ">", other)
    }

    /// `>=`
    fn ge(self, other: impl Operand<Self::Sql>) -> Condition {
        compare(self, ">=", other)
    }

    /// `<`
    fn lt(self, other: impl Operand<Self::Sql>) -> Condition {
        compare(self, "<", other)
    }

    /// `<=`
    fn le(self, other: impl Operand<Self::Sql>) -> Condition {
        compare(self, "<=", other)
    }

    /// `BETWEEN low AND high`, both included.
    fn between(self, low: impl Operand<Self::Sql>, high: impl Operand<Self::Sql>) -> Condition {
        let node = self.node();
        Condition::from(Test::Between {
            low: low.into_node().beside(&node),
            high: high.into_node().beside(&node),
            node,
        })
    }

    /// `IN (...)`: a list of values, or a query of one column. No row passes an empty
    /// list.
    fn is_in(&self, members: impl Members<Self::Sql>) -> Condition {
        let node = self.node();
        Condition::from(Test::In {
            among: members.members(&node),
            node,
        })
    }

    /// `IS NULL`. A value never equals `NULL`, so `eq` takes no `None`.
    fn is_null(&self) -> Condition {
        Condition::from(Test::Null {
            node: self.node(),
            is: true,
        })
    }

    /// `IS NOT NULL`
    fn is_not_null(&self) -> Condition {
        Condition::from(Test::Null {
            node: self.node(),
            is: false,
        })
    }

    /// `LIKE pattern`, where `%` is any text and `_` any character. For a text typed by a
    /// person use [`contains`](Expression::contains), which takes both as plain letters.
    ///
    /// Whether the case of the letters matters is up to the database.
    fn like(self, pattern: impl Into<String>) -> Condition
    where
        Self: Expression<Sql = Text>,
    {
        like(self, pattern.into(), None)
    }

    /// The text has `part` somewhere in it.
    fn contains(self, part: &str) -> Condition
    where
        Self: Expression<Sql = Text>,
    {
        like(self, part.to_string(), Some(("%", "%")))
    }

    /// The text begins with `part`.
    fn starts_with(self, part: &str) -> Condition
    where
        Self: Expression<Sql = Text>,
    {
        like(self, part.to_string(), Some(("", "%")))
    }

    /// The text ends with `part`.
    fn ends_with(self, part: &str) -> Condition
    where
        Self: Expression<Sql = Text>,
    {
        like(self, part.to_string(), Some(("%", "")))
    }

    /// `AS name`, in the columns of a `select`.
    fn alias(self, name: impl Into<String>) -> Aliased<Self::Sql> {
        Aliased {
            node: self.node(),
            name: name.into(),
            kind: PhantomData,
        }
    }

    /// From the smallest to the largest, in an `order_by`.
    fn asc(self) -> Order {
        Order {
            node: self.node(),
            descending: false,
        }
    }

    /// From the largest to the smallest, in an `order_by`.
    fn desc(self) -> Order {
        Order {
            node: self.node(),
            descending: true,
        }
    }
}

fn compare<E: Expression>(left: E, op: &'static str, right: impl Operand<E::Sql>) -> Condition {
    let left = left.node();
    Condition::from(Test::Compare {
        op,
        right: right.into_node().beside(&left),
        left,
    })
}

fn like(
    text: impl Expression<Sql = Text>,
    pattern: String,
    around: Option<(&'static str, &'static str)>,
) -> Condition {
    Condition::from(Test::Like {
        node: text.node(),
        pattern,
        around,
    })
}

/// A type that is true or false by itself.
pub trait Truth: SqlType {}
impl Truth for Bool {}
impl Truth for Flag {}
