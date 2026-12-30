//! What a value can be made into: totals, texts, dates, arithmetic and choices.

use std::ops::{Add, Div, Mul, Sub};

use crate::condition::{Predicate, Test};
use crate::expr::{Column, Expr, Expression, Kind, Node, Operand, Piece};
use crate::types::{Date, DateTime, Decimal, Flag, Integer, Real, SqlType, Text};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Func {
    CountRows,
    Count,
    CountDistinct,
    Sum(Kind),
    Avg(Kind),
    Min,
    Max,
    Lower,
    Upper,
    Trim,
    Length,
    Concat,
    Substring { start: u32, length: u32 },
    Replace,
    Coalesce,
    Abs,
    Round { kind: Kind, decimals: u8 },
    Year,
    Month,
    Day,
    Today,
    Now,
}

fn call<T: SqlType>(func: Func, args: Vec<Node>) -> Expr<T> {
    Expr::new(Piece::Call { func, args })
}

/// A type that adds up.
pub trait Number: SqlType {
    /// What its sum is.
    type Sum: SqlType;
    /// What its average is.
    type Average: SqlType;
}

impl Number for Integer {
    type Sum = Integer;
    type Average = Real;
}
impl Number for Flag {
    type Sum = Integer;
    type Average = Real;
}
impl Number for Real {
    type Sum = Real;
    type Average = Real;
}
impl Number for Decimal {
    type Sum = Decimal;
    type Average = Decimal;
}

/// A type with a day in it.
pub trait Dated: SqlType {}
impl Dated for Date {}
impl Dated for DateTime {}

/// What an [`Expression`] can be made into.
pub trait Functions: Expression {
    /// How many rows have a value here. For every row, [`count_rows`].
    fn count(self) -> Expr<Integer> {
        call(Func::Count, vec![self.node()])
    }

    /// How many different values there are.
    fn count_distinct(self) -> Expr<Integer> {
        call(Func::CountDistinct, vec![self.node()])
    }

    /// The smallest value.
    fn min(self) -> Expr<Self::Sql> {
        call(Func::Min, vec![self.node()])
    }

    /// The largest value.
    fn max(self) -> Expr<Self::Sql> {
        call(Func::Max, vec![self.node()])
    }

    /// The sum. `NULL` when there is no row: [`coalesce`](Functions::coalesce) makes it a
    /// zero.
    fn sum(self) -> Expr<<Self::Sql as Number>::Sum>
    where
        Self::Sql: Number,
    {
        call(Func::Sum(Self::Sql::KIND), vec![self.node()])
    }

    /// The average, with its decimals even when the numbers are whole.
    fn avg(self) -> Expr<<Self::Sql as Number>::Average>
    where
        Self::Sql: Number,
    {
        call(Func::Avg(Self::Sql::KIND), vec![self.node()])
    }

    /// This value, or `other` where it is `NULL`.
    fn coalesce(self, other: impl Operand<Self::Sql>) -> Expr<Self::Sql> {
        let node = self.node();
        let other = other.into_node().beside(&node);
        call(Func::Coalesce, vec![node, other])
    }

    /// The number without its sign.
    fn abs(self) -> Expr<Self::Sql>
    where
        Self::Sql: Number,
    {
        call(Func::Abs, vec![self.node()])
    }

    /// The number with so many `decimals`.
    fn round(self, decimals: u8) -> Expr<Self::Sql>
    where
        Self::Sql: Number,
    {
        let kind = Self::Sql::KIND;
        call(Func::Round { kind, decimals }, vec![self.node()])
    }

    /// The text in small letters.
    fn lower(self) -> Expr<Text>
    where
        Self: Expression<Sql = Text>,
    {
        call(Func::Lower, vec![self.node()])
    }

    /// The text in capitals.
    fn upper(self) -> Expr<Text>
    where
        Self: Expression<Sql = Text>,
    {
        call(Func::Upper, vec![self.node()])
    }

    /// The text without the spaces around it.
    fn trim(self) -> Expr<Text>
    where
        Self: Expression<Sql = Text>,
    {
        call(Func::Trim, vec![self.node()])
    }

    /// How many characters the text has.
    fn length(self) -> Expr<Integer>
    where
        Self: Expression<Sql = Text>,
    {
        call(Func::Length, vec![self.node()])
    }

    /// The text followed by `other`. `NULL` when either is.
    fn concat(self, other: impl Operand<Text>) -> Expr<Text>
    where
        Self: Expression<Sql = Text>,
    {
        call(Func::Concat, vec![self.node(), other.into_node()])
    }

    /// `length` characters from the one at `start`, the first being 1.
    fn substring(self, start: u32, length: u32) -> Expr<Text>
    where
        Self: Expression<Sql = Text>,
    {
        call(Func::Substring { start, length }, vec![self.node()])
    }

    /// The text with every `from` as `to`.
    fn replace(self, from: impl Operand<Text>, to: impl Operand<Text>) -> Expr<Text>
    where
        Self: Expression<Sql = Text>,
    {
        let args = vec![self.node(), from.into_node(), to.into_node()];
        call(Func::Replace, args)
    }

    /// The year.
    fn year(self) -> Expr<Integer>
    where
        Self::Sql: Dated,
    {
        call(Func::Year, vec![self.node()])
    }

    /// The month, from 1 to 12.
    fn month(self) -> Expr<Integer>
    where
        Self::Sql: Dated,
    {
        call(Func::Month, vec![self.node()])
    }

    /// The day of the month.
    fn day(self) -> Expr<Integer>
    where
        Self::Sql: Dated,
    {
        call(Func::Day, vec![self.node()])
    }
}

impl<E: Expression> Functions for E {}

/// A value that is the same in every row: a number to count from, a word to tell the rows of
/// one query from those of another.
#[must_use]
pub fn constant<T: SqlType>(value: impl Operand<T>) -> Expr<T> {
    Expr::new(value.into_node().0)
}

/// How many rows there are.
#[must_use]
pub fn count_rows() -> Expr<Integer> {
    call(Func::CountRows, Vec::new())
}

/// The day it is now, by the clock of the database.
#[must_use]
pub fn today() -> Expr<Date> {
    call(Func::Today, Vec::new())
}

/// The day and time it is now, by the clock of the database.
#[must_use]
pub fn now() -> Expr<DateTime> {
    call(Func::Now, Vec::new())
}

/// A `CASE` being put together. [`case`] begins one.
#[derive(Debug, Clone)]
#[must_use = "a case is a value only after `otherwise` or `or_null`"]
pub struct Case<T> {
    when: Vec<(Test, Node)>,
    kind: std::marker::PhantomData<T>,
}

/// Begins a `CASE` whose values are of type `T`: the value of the first test a row passes.
///
/// ```
/// use fluentsql::prelude::*;
/// use fluentsql::types::Text;
/// # fluentsql::table! { orders { id: Integer, total: Decimal } }
/// # fn main() -> Result<(), fluentsql::Error> {
/// let o = orders();
/// let size = case::<Text>()
///     .when(o.total.ge(1000), "large")
///     .when(o.total.ge(100), "medium")
///     .otherwise("small");
/// # select(size.alias("size")).from(o).to_sql(Dialect::Sqlite)?;
/// # Ok(())
/// # }
/// ```
pub fn case<T: SqlType>() -> Case<T> {
    Case {
        when: Vec::new(),
        kind: std::marker::PhantomData,
    }
}

impl<T: SqlType> Case<T> {
    /// `value` for the rows that pass `test` and none of the ones before. `None` tests
    /// nothing.
    pub fn when(mut self, test: impl Predicate, value: impl Operand<T>) -> Self {
        if let Some(test) = test.condition() {
            self.when.push((test.0, value.into_node()));
        }
        self
    }

    /// `value` for every other row.
    #[must_use]
    pub fn otherwise(self, value: impl Operand<T>) -> Expr<T> {
        self.end(Some(Box::new(value.into_node())))
    }

    /// `NULL` for every other row.
    #[must_use]
    pub fn or_null(self) -> Expr<T> {
        self.end(None)
    }

    fn end(self, other: Option<Box<Node>>) -> Expr<T> {
        Expr::new(Piece::Case {
            when: self.when,
            other,
        })
    }
}

/// What can be added to a `T`, and what comes out.
#[diagnostic::on_unimplemented(
    message = "a `{T}` does no arithmetic with `{Self}`",
    label = "not a number for `{T}`"
)]
pub trait Term<T: SqlType> {
    /// The type of the result.
    type Out: SqlType;
    /// The piece of the statement it is.
    fn into_term(self) -> Node;
}

/// The wider of two kinds of number.
pub trait Wider<Other: SqlType>: SqlType {
    /// The type that holds both.
    type Out: SqlType;
}

macro_rules! wider {
    ($($a:ident $b:ident = $out:ident;)*) => { $(impl Wider<$b> for $a { type Out = $out; })* };
}

wider! {
    Integer Integer = Integer;
    Integer Real = Real;
    Integer Decimal = Decimal;
    Real Integer = Real;
    Real Real = Real;
    Real Decimal = Real;
    Decimal Integer = Decimal;
    Decimal Real = Real;
    Decimal Decimal = Decimal;
}

macro_rules! terms {
    ($($kind:ident: $($rust:ty)*;)*) => {$($(
        impl Term<$kind> for $rust {
            type Out = $kind;
            fn into_term(self) -> Node { Operand::<$kind>::into_node(self) }
        }
    )*)*};
}

terms! {
    Integer: i8 i16 i32 i64 u8 u16 u32;
    Real: i8 i16 i32 u8 u16 u32 f32 f64;
    Decimal: i8 i16 i32 i64 u8 u16 u32 f32 f64 &str String;
}

impl<T: Wider<U>, U: SqlType> Term<T> for Column<U> {
    type Out = T::Out;
    fn into_term(self) -> Node {
        self.node()
    }
}

impl<T: Wider<U>, U: SqlType> Term<T> for Expr<U> {
    type Out = T::Out;
    fn into_term(self) -> Node {
        self.node()
    }
}

fn math<T: SqlType, R: Term<T>>(left: Node, op: &'static str, right: R) -> Expr<R::Out> {
    Expr::new(Piece::Math {
        op,
        left: Box::new(left),
        right: Box::new(right.into_term()),
    })
}

macro_rules! arithmetic {
    ($($on:ident)*) => {$(
        impl<T: SqlType, R: Term<T>> Add<R> for $on<T> {
            type Output = Expr<R::Out>;
            fn add(self, right: R) -> Self::Output { math::<T, R>(self.node(), " + ", right) }
        }
        impl<T: SqlType, R: Term<T>> Sub<R> for $on<T> {
            type Output = Expr<R::Out>;
            fn sub(self, right: R) -> Self::Output { math::<T, R>(self.node(), " - ", right) }
        }
        impl<T: SqlType, R: Term<T>> Mul<R> for $on<T> {
            type Output = Expr<R::Out>;
            fn mul(self, right: R) -> Self::Output { math::<T, R>(self.node(), " * ", right) }
        }
        // Not between whole numbers: the databases do not agree on what is left of 7 / 2.
        impl<R: Term<Real>> Div<R> for $on<Real> {
            type Output = Expr<R::Out>;
            fn div(self, right: R) -> Self::Output { math::<Real, R>(self.node(), " / ", right) }
        }
        impl<R: Term<Decimal>> Div<R> for $on<Decimal> {
            type Output = Expr<R::Out>;
            fn div(self, right: R) -> Self::Output {
                math::<Decimal, R>(self.node(), " / ", right)
            }
        }
    )*};
}

arithmetic!(Column Expr);
