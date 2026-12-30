//! The kinds of column, as the compiler tells them apart.
//!
//! Two kinds that a database compares are [`Comparable`]; a pair that is not does not
//! compile.

use crate::expr::{Kind, Node, Operand};
use crate::value::Value;

/// A kind of column.
pub trait SqlType: Copy + std::fmt::Debug + 'static {
    #[doc(hidden)]
    const KIND: Kind;
}

/// A kind whose values can be compared with those of `Other`.
pub trait Comparable<Other: SqlType>: SqlType {}

macro_rules! kinds {
    ($($(#[$doc:meta])* $name:ident),* $(,)?) => {$(
        $(#[$doc])*
        #[derive(Debug, Clone, Copy)]
        pub struct $name;
        impl SqlType for $name { const KIND: Kind = Kind::$name; }
        impl Comparable<$name> for $name {}
    )*};
}

kinds! {
    /// A whole number of any size.
    Integer,
    /// A floating point number.
    Real,
    /// An exact number with decimals: `numeric`, `decimal`, `money`.
    Decimal,
    /// A text of any length.
    Text,
    /// True or false.
    Bool,
    /// MySQL's `tinyint`, which is both a small number and its true or false.
    Flag,
    /// A day, written `2026-12-31`.
    Date,
    /// A time of the day, written `23:59:59`.
    Time,
    /// A day and a time, written `2026-12-31 23:59:59`.
    DateTime,
    /// A universally unique identifier.
    Uuid,
    /// A JSON document.
    Json,
    /// Raw bytes.
    Bytes,
    /// A type of one database, such as an enumeration. It compares with anything.
    Other,
}

macro_rules! comparable {
    ($($a:ident: $($b:ident)*;)*) => { $($(impl Comparable<$b> for $a {})*)* };
}

comparable! {
    Integer: Real Decimal Flag Other;
    Real: Integer Decimal Flag Other;
    Decimal: Integer Real Flag Other;
    Flag: Integer Real Decimal Bool Other;
    Bool: Flag Other;
    Text: Other;
    Date: DateTime Other;
    DateTime: Date Other;
    Time: Other;
    Uuid: Other;
    Bytes: Other;
    Other: Integer Real Decimal Flag Bool Text Date DateTime Time Uuid Bytes;
}

/// `$kind: |v| value => Rust types` -- what may be written where a `$kind` is expected.
macro_rules! literals {
    ($($kind:ident: |$v:ident| $value:expr => $($rust:ty)*;)*) => {$($(
        impl Operand<$kind> for $rust {
            fn into_node(self) -> Node {
                let $v = self;
                Node::value::<$kind>($value)
            }
        }
    )*)*};
}

literals! {
    Integer: |v| Value::Integer(i64::from(v)) => i8 i16 i32 u8 u16 u32;
    Integer: |v| Value::Integer(v) => i64;
    Real: |v| Value::Real(f64::from(v)) => i8 i16 i32 u8 u16 u32 f32;
    Real: |v| Value::Real(v) => f64;
    Decimal: |v| Value::Integer(i64::from(v)) => i8 i16 i32 u8 u16 u32;
    Decimal: |v| Value::Integer(v) => i64;
    // The shortest text that reads back as the number is what was written: 99.9, not
    // 99.900000000000005684.
    Decimal: |v| Value::Text(v.to_string()) => f32 f64 &str String;
    Flag: |v| Value::Integer(i64::from(v)) => bool i8 i16 i32 u8 u16 u32;
    Flag: |v| Value::Integer(v) => i64;
    Bool: |v| Value::Bool(v) => bool;
    Text: |v| Value::Text(v.to_string()) => &str char;
    Text: |v| Value::Text(v) => String;
    Text: |v| Value::Text(v.clone()) => &String;
    Date: |v| Value::Text(v.to_string()) => &str String;
    Time: |v| Value::Text(v.to_string()) => &str String;
    DateTime: |v| Value::Text(v.to_string()) => &str String;
    Uuid: |v| Value::Text(v.to_string()) => &str String;
    Json: |v| Value::Text(v.to_string()) => &str String;
    Bytes: |v| Value::Bytes(v) => Vec<u8>;
    Bytes: |v| Value::Bytes(v.to_vec()) => &[u8];
    Other: |v| Value::Integer(i64::from(v)) => i8 i16 i32 u8 u16 u32;
    Other: |v| Value::Integer(v) => i64;
    Other: |v| Value::Real(f64::from(v)) => f32;
    Other: |v| Value::Real(v) => f64;
    Other: |v| Value::Bool(v) => bool;
    Other: |v| Value::Text(v.to_string()) => &str String;
    Other: |v| Value::Bytes(v) => Vec<u8>;
}
