use std::ops::Not;

use crate::expr::{Column, Expression, Node, Truth};
use crate::select::{Among, Body};

/// A test each row passes or not.
#[derive(Debug, Clone, PartialEq)]
pub struct Condition(pub(crate) Test);

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Test {
    Compare {
        left: Node,
        op: &'static str,
        right: Node,
    },
    Between {
        node: Node,
        low: Node,
        high: Node,
    },
    In {
        node: Node,
        among: Among,
    },
    Null {
        node: Node,
        is: bool,
    },
    Like {
        node: Node,
        pattern: String,
        /// What goes before and after a `pattern` that is plain text; `None` when it
        /// is a pattern already.
        around: Option<(&'static str, &'static str)>,
    },
    Exists(Box<Body>),
    /// The column is itself true or false.
    Is(Node),
    All(Vec<Test>),
    Any(Vec<Test>),
    Not(Box<Test>),
}

impl From<Test> for Condition {
    fn from(test: Test) -> Self {
        Condition(test)
    }
}

impl Condition {
    /// Both this and `other`. With `None`, only this.
    #[must_use]
    pub fn and(self, other: impl Predicate) -> Self {
        match other.condition() {
            None => self,
            Some(other) => {
                let mut all = match self.0 {
                    Test::All(all) => all,
                    one => vec![one],
                };
                all.push(other.0);
                Condition(Test::All(all))
            }
        }
    }

    /// This, `other`, or both. With `None`, only this.
    #[must_use]
    pub fn or(self, other: impl Predicate) -> Self {
        match other.condition() {
            None => self,
            Some(other) => {
                let mut any = match self.0 {
                    Test::Any(any) => any,
                    one => vec![one],
                };
                any.push(other.0);
                Condition(Test::Any(any))
            }
        }
    }
}

impl Not for Condition {
    type Output = Condition;

    fn not(self) -> Condition {
        Condition(match self.0 {
            Test::Not(inner) => *inner,
            Test::Null { node, is } => Test::Null { node, is: !is },
            test => Test::Not(Box::new(test)),
        })
    }
}

/// What a `filter` takes: a [`Condition`], a column that is true or false, or an `Option`
/// of either, where `None` filters nothing.
pub trait Predicate {
    /// The condition, if there is one.
    fn condition(self) -> Option<Condition>;
}

impl Predicate for Condition {
    fn condition(self) -> Option<Condition> {
        Some(self)
    }
}

impl<T: Truth> Predicate for Column<T> {
    fn condition(self) -> Option<Condition> {
        Some(Condition(Test::Is(self.node())))
    }
}

impl<P: Predicate> Predicate for Option<P> {
    fn condition(self) -> Option<Condition> {
        self.and_then(Predicate::condition)
    }
}

impl<T: Truth> Not for Column<T> {
    type Output = Condition;

    fn not(self) -> Condition {
        !Condition(Test::Is(self.node()))
    }
}
