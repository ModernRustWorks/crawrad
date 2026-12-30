use std::marker::PhantomData;

use crate::change::{Assignment, Assignments};
use crate::condition::{Condition, Predicate, Test};
use crate::error::Error;
use crate::expr::{Column, Expr, Expression, Node, Operand, Piece};
use crate::query::Query;
use crate::table::{Related, Relation};
use crate::types::{Comparable, SqlType};
use crate::writer::Writer;

/// A column with a name of its own in the result, made by [`Expression::alias`].
#[derive(Debug, Clone)]
pub struct Aliased<T> {
    pub(crate) node: Node,
    pub(crate) name: String,
    pub(crate) kind: PhantomData<T>,
}

/// One column of a result.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub(crate) node: Node,
    pub(crate) name: Option<String>,
}

impl Item {
    /// The name it has in the result, if it has one.
    pub(crate) fn output(&self) -> Option<&str> {
        match (&self.name, &self.node.0) {
            (Some(name), _) => Some(name),
            (None, Piece::Column { name, .. }) => Some(name),
            _ => None,
        }
    }
}

/// One step of an order, made by [`Expression::asc`] and [`Expression::desc`].
#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub(crate) node: Node,
    pub(crate) descending: bool,
}

/// What a [`select`] takes: a column, a whole table, or a tuple or list of them.
pub trait Selection {
    /// Its columns, in order.
    fn items(self) -> Vec<Item>;
}

/// A [`Selection`] of a single column, which makes the query a value.
pub trait Single: Selection {
    /// The type of its values.
    type Sql: SqlType;
}

/// What an [`order_by`](Select::order_by) takes: a column, its `asc()` or `desc()`, or a
/// tuple or list of them.
pub trait Ordering {
    /// Its steps, in order.
    fn orders(self) -> Vec<Order>;
}

macro_rules! value {
    ($($on:ident)*) => {$(
        impl<T: SqlType> Selection for $on<T> {
            fn items(self) -> Vec<Item> {
                vec![Item { node: self.node(), name: None }]
            }
        }
        impl<T: SqlType> Single for $on<T> {
            type Sql = T;
        }
        impl<T: SqlType> Ordering for $on<T> {
            fn orders(self) -> Vec<Order> {
                vec![self.asc()]
            }
        }
    )*};
}

value!(Column Expr);

impl<T: SqlType> Selection for Aliased<T> {
    fn items(self) -> Vec<Item> {
        vec![Item {
            node: self.node,
            name: Some(self.name),
        }]
    }
}

impl<T: SqlType> Single for Aliased<T> {
    type Sql = T;
}

impl Selection for Item {
    fn items(self) -> Vec<Item> {
        vec![self]
    }
}

impl<S: Selection> Selection for Vec<S> {
    fn items(self) -> Vec<Item> {
        self.into_iter().flat_map(Selection::items).collect()
    }
}

impl Ordering for Order {
    fn orders(self) -> Vec<Order> {
        vec![self]
    }
}

impl<O: Ordering> Ordering for Vec<O> {
    fn orders(self) -> Vec<Order> {
        self.into_iter().flat_map(Ordering::orders).collect()
    }
}

/// Tuples of up to twelve; a tuple inside another takes it further.
macro_rules! tuples {
    ($First:ident $first:ident $($Rest:ident $rest:ident)*) => {
        impl<$First: Selection, $($Rest: Selection),*> Selection for ($First, $($Rest,)*) {
            fn items(self) -> Vec<Item> {
                let ($first, $($rest,)*) = self;
                [$first.items(), $($rest.items()),*].concat()
            }
        }
        impl<$First: Ordering, $($Rest: Ordering),*> Ordering for ($First, $($Rest,)*) {
            fn orders(self) -> Vec<Order> {
                let ($first, $($rest,)*) = self;
                [$first.orders(), $($rest.orders()),*].concat()
            }
        }
        impl<$First: Assignments, $($Rest: Assignments),*> Assignments for ($First, $($Rest,)*) {
            fn assignments(self) -> Vec<Assignment> {
                let ($first, $($rest,)*) = self;
                [$first.assignments(), $($rest.assignments()),*].concat()
            }
        }
        tuples!($($Rest $rest)*);
    };
    () => {};
}

tuples!(A a B b C c D d E e F f G g H h I i J j K k L l);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum JoinKind {
    Inner,
    Left,
    Right,
    Full,
    Cross,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Join {
    pub(crate) kind: JoinKind,
    pub(crate) relation: Related,
    pub(crate) on: Option<Condition>,
}

/// How the rows of two queries meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SetOp {
    Union,
    UnionAll,
    Intersect,
    Except,
}

impl SetOp {
    pub(crate) fn text(self) -> &'static str {
        match self {
            SetOp::Union => " UNION ",
            SetOp::UnionAll => " UNION ALL ",
            SetOp::Intersect => " INTERSECT ",
            SetOp::Except => " EXCEPT ",
        }
    }
}

/// A query without its types, as the writer reads it.
#[doc(hidden)]
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub(crate) from: Set,
    pub(crate) order: Vec<Order>,
    pub(crate) limit: Option<u64>,
    pub(crate) offset: Option<u64>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Set {
    One(Box<Core>),
    Two {
        left: Box<Body>,
        op: SetOp,
        right: Box<Body>,
    },
}

/// The part of a `SELECT` before its order.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Core {
    pub(crate) distinct: bool,
    pub(crate) items: Vec<Item>,
    pub(crate) from: Option<Related>,
    pub(crate) joins: Vec<Join>,
    pub(crate) filter: Option<Condition>,
    pub(crate) group: Vec<Item>,
    pub(crate) having: Option<Condition>,
}

impl Body {
    /// The rows of `self` and all of those of `other`.
    pub(crate) fn and_all(self, other: Body) -> Body {
        compound(self, SetOp::UnionAll, other).body
    }

    pub(crate) fn is_paged(&self) -> bool {
        self.limit.is_some() || self.offset.is_some()
    }

    /// The columns of its result. Those of two queries together are named by the first.
    pub(crate) fn items(&self) -> &[Item] {
        match &self.from {
            Set::One(core) => &core.items,
            Set::Two { left, .. } => left.items(),
        }
    }
}

/// A query that gives rows: a [`Select`], or two or more put together.
pub trait Rows {
    #[doc(hidden)]
    fn body(&self) -> Body;

    /// The rows of this and of `other`, each once. Both give as many columns.
    fn union(&self, other: impl Rows) -> Compound {
        compound(self.body(), SetOp::Union, other.body())
    }

    /// The rows of this and all of those of `other`, repeated or not.
    fn union_all(&self, other: impl Rows) -> Compound {
        compound(self.body(), SetOp::UnionAll, other.body())
    }

    /// The rows that are in this and in `other`.
    fn intersect(&self, other: impl Rows) -> Compound {
        compound(self.body(), SetOp::Intersect, other.body())
    }

    /// The rows of this that are not in `other`.
    fn except(&self, other: impl Rows) -> Compound {
        compound(self.body(), SetOp::Except, other.body())
    }
}

fn compound(left: Body, op: SetOp, right: Body) -> Compound {
    Compound {
        body: Body {
            from: Set::Two {
                left: Box::new(left),
                op,
                right: Box::new(right),
            },
            order: Vec::new(),
            limit: None,
            offset: None,
        },
    }
}

/// A `SELECT` being put together. [`select`] begins one. `S` is what it selects.
#[derive(Debug, Clone)]
#[must_use = "a query does nothing until `to_sql` writes it"]
pub struct Select<S> {
    core: Core,
    order: Vec<Order>,
    limit: Option<u64>,
    offset: Option<u64>,
    shape: PhantomData<S>,
}

/// Begins a `SELECT` of `columns`: one, a tuple or list of them, or a whole table.
pub fn select<S: Selection>(columns: S) -> Select<S> {
    Select {
        core: Core {
            items: columns.items(),
            ..Core::default()
        },
        order: Vec::new(),
        limit: None,
        offset: None,
        shape: PhantomData,
    }
}

impl<S> Select<S> {
    /// The table the rows come from, or the query named by [`with`](crate::with).
    pub fn from(mut self, relation: impl Relation) -> Self {
        self.core.from = Some(relation.relation());
        self
    }

    /// `SELECT DISTINCT`: each row of the result once.
    pub fn distinct(mut self) -> Self {
        self.core.distinct = true;
        self
    }

    /// `INNER JOIN`: the rows of both that match.
    pub fn join(self, relation: impl Relation, on: Condition) -> Self {
        self.joined(JoinKind::Inner, relation, Some(on))
    }

    /// `LEFT JOIN`: every row so far, with what matches of `relation`.
    pub fn left_join(self, relation: impl Relation, on: Condition) -> Self {
        self.joined(JoinKind::Left, relation, Some(on))
    }

    /// `RIGHT JOIN`: every row of `relation`, with what matches so far.
    pub fn right_join(self, relation: impl Relation, on: Condition) -> Self {
        self.joined(JoinKind::Right, relation, Some(on))
    }

    /// `FULL JOIN`: every row of both. MySQL does not have it.
    pub fn full_join(self, relation: impl Relation, on: Condition) -> Self {
        self.joined(JoinKind::Full, relation, Some(on))
    }

    /// `CROSS JOIN`: every row so far with every row of `relation`.
    pub fn cross_join(self, relation: impl Relation) -> Self {
        self.joined(JoinKind::Cross, relation, None)
    }

    fn joined(mut self, kind: JoinKind, relation: impl Relation, on: Option<Condition>) -> Self {
        self.core.joins.push(Join {
            kind,
            relation: relation.relation(),
            on,
        });
        self
    }

    /// `WHERE`: only the rows that pass. Called again, a row has to pass both; `None`
    /// filters nothing, which suits a search form with fields left empty.
    pub fn filter(mut self, test: impl Predicate) -> Self {
        self.core.filter = both(self.core.filter, test);
        self
    }

    /// `GROUP BY`: one row for each different value of `columns`.
    pub fn group_by(mut self, columns: impl Selection) -> Self {
        self.core.group.extend(columns.items());
        self
    }

    /// `HAVING`: only the groups that pass. Called again, a group has to pass both.
    pub fn having(mut self, test: impl Predicate) -> Self {
        self.core.having = both(self.core.having, test);
        self
    }
}

fn both(before: Option<Condition>, test: impl Predicate) -> Option<Condition> {
    match before {
        Some(before) => Some(before.and(test)),
        None => test.condition(),
    }
}

/// Two or more queries as one, made by [`Rows::union`] and its like. Its order is by the
/// names of the first one's columns: see [`output`](crate::output).
#[derive(Debug, Clone)]
#[must_use = "a query does nothing until `to_sql` writes it"]
pub struct Compound {
    body: Body,
}

/// The order and the page, which both kinds of query have.
macro_rules! ordered {
    ($($generic:ident)?, $on:ty, $($at:ident)?) => {
        impl<$($generic)?> $on {
            /// `ORDER BY`. Called again, it orders what the ones before left even.
            pub fn order_by(mut self, order: impl Ordering) -> Self {
                self.$($at.)?order.extend(order.orders());
                self
            }

            /// At most `rows` rows.
            pub fn limit(mut self, rows: u64) -> Self {
                self.$($at.)?limit = Some(rows);
                self
            }

            /// Leaves the first `rows` rows out.
            pub fn offset(mut self, rows: u64) -> Self {
                self.$($at.)?offset = Some(rows);
                self
            }
        }

        impl<$($generic)?> Query for $on {
            fn write(&self, writer: &mut Writer) -> Result<(), Error> {
                writer.query(&self.body())
            }
        }
    };
}

ordered!(S, Select<S>,);
ordered!(, Compound, body);

impl<S> Rows for Select<S> {
    fn body(&self) -> Body {
        Body {
            from: Set::One(Box::new(self.core.clone())),
            order: self.order.clone(),
            limit: self.limit,
            offset: self.offset,
        }
    }
}

impl Rows for Compound {
    fn body(&self) -> Body {
        self.body.clone()
    }
}

/// A query of one column is a value: that of its one row, or `NULL` without one.
impl<S: Single, T: Comparable<S::Sql>> Operand<T> for Select<S> {
    fn into_node(self) -> Node {
        Node(Piece::Query(Box::new(self.body())))
    }
}

impl<S: Single> Select<S> {
    /// The query as a value among the columns of another.
    #[must_use]
    pub fn value(self) -> Expr<S::Sql> {
        Expr::new(Piece::Query(Box::new(self.body())))
    }
}

/// Whether `query` gives any row.
#[must_use]
pub fn exists(query: impl Rows) -> Condition {
    Condition::from(Test::Exists(Box::new(query.body())))
}

/// What an [`is_in`](Expression::is_in) looks in: a list of values, or a query of one
/// column.
pub trait Members<T: SqlType> {
    #[doc(hidden)]
    fn members(self, of: &Node) -> Among;
}

/// The two kinds of [`Members`].
#[doc(hidden)]
#[derive(Debug, Clone, PartialEq)]
pub enum Among {
    Values(Vec<Node>),
    Query(Box<Body>),
}

impl<T: SqlType, V: Operand<T>, I: IntoIterator<Item = V>> Members<T> for I {
    fn members(self, of: &Node) -> Among {
        Among::Values(
            self.into_iter()
                .map(|value| value.into_node().beside(of))
                .collect(),
        )
    }
}

impl<S: Single, T: Comparable<S::Sql>> Members<T> for Select<S> {
    fn members(self, _of: &Node) -> Among {
        Among::Query(Box::new(self.body()))
    }
}
