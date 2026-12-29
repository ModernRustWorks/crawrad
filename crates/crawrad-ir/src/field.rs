//! The dataset's field type system — the contract designer, codegen and
//! runtime all read.
//!
//! The owner's constraint decides the design: in the classic RAD IDE a
//! dataset takes each field's type *from the database*, and ours cannot,
//! because our dataset is abstract. So [`FieldType`] is **ours**, closed, and
//! names no backend; every backend maps INTO it.
//!
//! # Why it lives here and not in the binding engine
//!
//! Stage 1 of epic #126 put it in `crawrad-binding`, where the dataset adapter
//! is. Measured afterwards: **nothing on the IDE side depends on
//! `crawrad-binding`** — not `crawrad-codegen`, not `crawrad-host`, not
//! `crawrad-actions`. Only the runtime does. So codegen could not reach the
//! type system it is supposed to emit accessors from.
//!
//! A type contract three layers share belongs under all three. This crate is
//! that floor, and its own description already says so: *the property contract
//! across runtimes*.
//!
//! # Why the set is what it is
//!
//! The only backend today is `portadb`, whose types are the SQLite storage
//! classes — integer, real, text, blob, boolean. Five. Our set is deliberately
//! richer, which inverts the question the epic asked: no backend type maps to
//! nothing here; it is five of **ours** that have no backend counterpart and
//! can only be declared by the designer. [`FieldType::has_probe_source`] names
//! that asymmetry so nothing has to rediscover it.
//!
//! `crawrad-binding` maps `portadb`'s in-process `DataType` into this enum;
//! [`FieldType::from_probe_kind`] reads the same vocabulary as it crosses a
//! process boundary from `crawrad-dbprobe`, which is the only form the IDE ever
//! sees. One type system, two entry points, no second vocabulary.
//!
//! # Representation is deferred on purpose
//!
//! This crate depends only on `serde` and the note macro; there is no date or
//! decimal crate in it. So `Decimal`, `Date`, `Time` and `Timestamp` carry
//! **validated** text rather than a parsed value. Validated, not merely stored:
//! a `FieldValue::Date` that exists is a real calendar date. What the variant
//! *means* is fixed here; how it is held inside can tighten later without the
//! type system changing, which is the point of the type system being ours.
//!
//! Money is why `Decimal` is not `f64`: `Float` exists for a backend's real,
//! which genuinely is an `f64`, and `Decimal` keeps its digits exactly.

use crawrad_note::note;
use serde::{Deserialize, Serialize};
use std::fmt;

/// The class of a dataset's field items in the form (#126).
pub const FIELD_CLASS: &str = "Field";

/// Names a dataset's field cannot take: the generated dataset type holds
/// the component as `dataset` and reaches its `connection`, `table`, `sql`
/// and every other member through it, and a field by one of these names would hide
/// them from the code that opens the dataset.
pub const RESERVED_FIELD_NAMES: [&str; 12] = [
    "dataset",
    "connection",
    "table",
    "sql",
    "filter",
    "order_by",
    "active",
    "auto_edit",
    "params",
    "asked",
    "requests",
    "adapter",
];

#[note("field-fieldtype")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FieldType {
    /// Single-line UTF-8 text. `portadb` `Text`.
    Text,
    /// Long text. No backend distinguishes it from [`FieldType::Text`]; it
    /// exists because a memo binds to a multi-line editor and text to a
    /// single-line one, which is a real difference in a RAD designer.
    Memo,
    /// 64-bit signed integer. `portadb` `Integer`.
    Integer,
    /// 64-bit binary float, inexact. `portadb` `Real`. Never use it for money.
    Float,
    /// Exact decimal, digits preserved. No backend counterpart; declared by
    /// the designer. This is the one for money.
    Decimal,
    /// Boolean flag. `portadb` `Boolean`.
    Boolean,
    /// Calendar date, ISO-8601 `YYYY-MM-DD`. No backend counterpart.
    Date,
    /// Time of day, ISO-8601 `HH:MM:SS[.fff]`. No backend counterpart.
    Time,
    /// Date and time, ISO-8601 `YYYY-MM-DDTHH:MM:SS[.fff][Z]`. No backend
    /// counterpart.
    Timestamp,
    /// Opaque binary data. `portadb` `Blob`.
    Bytes,
}

impl FieldType {
    #[note("field-fieldtype-all")]
    pub const ALL: [FieldType; 10] = [
        FieldType::Text,
        FieldType::Memo,
        FieldType::Integer,
        FieldType::Float,
        FieldType::Decimal,
        FieldType::Boolean,
        FieldType::Date,
        FieldType::Time,
        FieldType::Timestamp,
        FieldType::Bytes,
    ];

    #[note("field-fieldtype-name")]
    pub fn name(self) -> &'static str {
        match self {
            FieldType::Text => "text",
            FieldType::Memo => "memo",
            FieldType::Integer => "integer",
            FieldType::Float => "float",
            FieldType::Decimal => "decimal",
            FieldType::Boolean => "boolean",
            FieldType::Date => "date",
            FieldType::Time => "time",
            FieldType::Timestamp => "timestamp",
            FieldType::Bytes => "bytes",
        }
    }

    /// The type a [`FieldType::name`] names, as a form stores it.
    pub fn from_name(name: &str) -> Option<FieldType> {
        FieldType::ALL.into_iter().find(|t| t.name() == name)
    }

    #[note("field-fieldtype-has-portadb-source")]
    pub fn has_probe_source(self) -> bool {
        match self {
            FieldType::Text
            | FieldType::Integer
            | FieldType::Float
            | FieldType::Boolean
            | FieldType::Bytes => true,
            FieldType::Memo
            | FieldType::Decimal
            | FieldType::Date
            | FieldType::Time
            | FieldType::Timestamp => false,
        }
    }

    #[note("field-fieldtype-column-look")]
    pub fn column_look(self) -> ColumnLook {
        match self {
            FieldType::Integer => ColumnLook {
                right_aligned: true,
                width: Some(70),
                ..ColumnLook::PLAIN
            },
            // Decimal gets Float's format and not a new one: it is the type
            // the doc comment above calls "the one for money", so money
            // reading like money is consistency, not a new decision. It is
            // also unreachable from the probe today, so nothing on screen
            // changes by its being here.
            FieldType::Float | FieldType::Decimal => ColumnLook {
                right_aligned: true,
                display_format: Some("#,##0.00"),
                ..ColumnLook::PLAIN
            },
            FieldType::Boolean => ColumnLook {
                check_box: true,
                ..ColumnLook::PLAIN
            },
            // **Date, Time and Timestamp are deliberately plain.** How a date
            // column is aligned and formatted is something the owner decides
            // by looking at it, and none of the three can reach here from the
            // probe yet ([`Self::has_probe_source`]). Guessing a format would
            // put a choice on screen that nobody approved; this is the one
            // place to make it when he does.
            FieldType::Text
            | FieldType::Memo
            | FieldType::Date
            | FieldType::Time
            | FieldType::Timestamp
            | FieldType::Bytes => ColumnLook::PLAIN,
        }
    }

    #[note("field-fieldtype-parse")]
    pub fn parse(self, text: &str) -> Result<FieldValue, String> {
        match self {
            FieldType::Text => Ok(FieldValue::Text(text.to_string())),
            FieldType::Memo => Ok(FieldValue::Memo(text.to_string())),
            FieldType::Integer => text
                .trim()
                .parse::<i64>()
                .map(FieldValue::Integer)
                .map_err(|_| "not a whole number".to_string()),
            FieldType::Float => text
                .trim()
                .parse::<f64>()
                .map(FieldValue::Float)
                .map_err(|_| "not a number".to_string()),
            FieldType::Decimal => validate_decimal(text.trim())
                .map(FieldValue::Decimal)
                .map_err(|err| format!("not a decimal number: {err}")),
            FieldType::Boolean => parse_boolean(text.trim())
                .map(FieldValue::Boolean)
                .map_err(|err| format!("not a boolean: {err}")),
            FieldType::Date => validate_date(text.trim())
                .map(FieldValue::Date)
                .map_err(|err| format!("not a date: {err}")),
            FieldType::Time => validate_time(text.trim())
                .map(FieldValue::Time)
                .map_err(|err| format!("not a time: {err}")),
            FieldType::Timestamp => validate_timestamp(text.trim())
                .map(FieldValue::Timestamp)
                .map_err(|err| format!("not a timestamp: {err}")),
            FieldType::Bytes => decode_hex(text.trim())
                .map(FieldValue::Bytes)
                .map_err(|err| format!("not hex-encoded bytes: {err}")),
        }
    }
}

impl FieldType {
    #[note("field-fieldtype-from-probe-kind")]
    pub fn from_probe_kind(kind: &str) -> Option<FieldType> {
        match kind.trim().to_ascii_uppercase().as_str() {
            "INTEGER" => Some(FieldType::Integer),
            "REAL" => Some(FieldType::Float),
            "TEXT" => Some(FieldType::Text),
            "BLOB" => Some(FieldType::Bytes),
            "BOOLEAN" => Some(FieldType::Boolean),
            _ => None,
        }
    }
}

#[note("field-columnlook")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColumnLook {
    /// Does the cell's text sit against the right edge?
    pub right_aligned: bool,
    /// A starting width in pixels, when the type suggests one.
    pub width: Option<i64>,
    /// A number format, in the designer's format string syntax.
    pub display_format: Option<&'static str>,
    /// Is the cell drawn as a check box instead of text?
    pub check_box: bool,
}

impl ColumnLook {
    /// Left-aligned text with no format: what a column looks like when its
    /// type suggests nothing.
    pub const PLAIN: ColumnLook = ColumnLook {
        right_aligned: false,
        width: None,
        display_format: None,
        check_box: false,
    };
}

impl fmt::Display for FieldType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

#[note("field-fieldvalue")]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FieldValue {
    /// The field holds SQL NULL.
    ///
    /// Null is a **variant**, not `Option<FieldValue>`, and that is measured
    /// rather than preferred. `portadb`'s own `Value` has `Null` as a variant,
    /// so mirroring it keeps the conversion total. More decisively, the
    /// transport is `BTreeMap<String, String>`, where a key can be *absent* —
    /// a genuinely different condition from a key present and null. With
    /// `Option<FieldValue>` the two would collapse into one `None`, so
    /// `Option<FieldValue>` stays reserved for "no such field in the schema".
    Null,
    Text(String),
    Memo(String),
    Integer(i64),
    Float(f64),
    /// Exact decimal digits, as validated by [`FieldType::parse`].
    Decimal(String),
    Boolean(bool),
    /// ISO-8601 `YYYY-MM-DD`.
    Date(String),
    /// ISO-8601 `HH:MM:SS[.fff]`.
    Time(String),
    /// ISO-8601 `YYYY-MM-DDTHH:MM:SS[.fff][Z]`.
    Timestamp(String),
    Bytes(Vec<u8>),
}

impl FieldValue {
    #[note("field-fieldvalue-field-type")]
    pub fn field_type(&self) -> Option<FieldType> {
        match self {
            FieldValue::Null => None,
            FieldValue::Text(_) => Some(FieldType::Text),
            FieldValue::Memo(_) => Some(FieldType::Memo),
            FieldValue::Integer(_) => Some(FieldType::Integer),
            FieldValue::Float(_) => Some(FieldType::Float),
            FieldValue::Decimal(_) => Some(FieldType::Decimal),
            FieldValue::Boolean(_) => Some(FieldType::Boolean),
            FieldValue::Date(_) => Some(FieldType::Date),
            FieldValue::Time(_) => Some(FieldType::Time),
            FieldValue::Timestamp(_) => Some(FieldType::Timestamp),
            FieldValue::Bytes(_) => Some(FieldType::Bytes),
        }
    }

    #[note("field-fieldvalue-is-null")]
    pub fn is_null(&self) -> bool {
        matches!(self, FieldValue::Null)
    }

    #[note("field-fieldvalue-to-transport-string")]
    pub fn to_transport_string(&self) -> String {
        match self {
            FieldValue::Null => String::new(),
            FieldValue::Text(s) | FieldValue::Memo(s) => s.clone(),
            FieldValue::Integer(n) => n.to_string(),
            FieldValue::Float(x) => x.to_string(),
            FieldValue::Decimal(s)
            | FieldValue::Date(s)
            | FieldValue::Time(s)
            | FieldValue::Timestamp(s) => s.clone(),
            FieldValue::Boolean(b) => b.to_string(),
            FieldValue::Bytes(bytes) => encode_hex(bytes),
        }
    }
}

#[note("field-fielddescriptor")]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldDescriptor {
    /// The field's name in the dataset schema.
    pub name: String,
    /// The field's type in our own system.
    pub field_type: FieldType,
    /// Whether the field admits NULL.
    ///
    /// Present in stage 1 because `portadb`'s `ColumnDef` already carries
    /// `nullable`, so it is backend reality being mirrored rather than a
    /// property being invented. `DisplayLabel`, mask, format and `required`
    /// are stage 4's (the Inspector) and are deliberately absent.
    pub nullable: bool,
}

impl FieldDescriptor {
    #[note("field-fielddescriptor-new")]
    pub fn new(name: impl Into<String>, field_type: FieldType) -> Self {
        Self {
            name: name.into(),
            field_type,
            nullable: true,
        }
    }

    /// **A dataset's persistent fields** (#126): its `Field` items, in the
    /// order the form keeps them -- what the generator types `dataset.name`
    /// from, with no database to ask.
    ///
    /// An item with no field name is skipped (it names nothing), and an
    /// unknown `data_type` reads as text, the type every value can be shown
    /// as, rather than dropping a field the person declared.
    pub fn of_dataset(doc: &crate::Document, dataset: &crate::Node) -> Vec<FieldDescriptor> {
        FieldDescriptor::of_dataset_named(doc, dataset)
            .into_iter()
            .map(|(_, d)| d)
            .collect()
    }

    /// [`FieldDescriptor::of_dataset`], each with the name of its `Field`
    /// component -- the name the Inspector shows and the generated code uses
    /// for the member, which the column's own name need not be.
    pub fn of_dataset_named(
        doc: &crate::Document,
        dataset: &crate::Node,
    ) -> Vec<(String, FieldDescriptor)> {
        dataset
            .children
            .iter()
            .filter_map(|id| doc.node(id))
            .filter(|n| n.class == FIELD_CLASS)
            .filter_map(|n| {
                let name = match n.props.get("field") {
                    Some(crate::Value::Str(s)) if !s.trim().is_empty() => s.trim().to_string(),
                    _ => return None,
                };
                let field_type = match n.props.get("data_type") {
                    Some(crate::Value::Enum(t) | crate::Value::Str(t)) => FieldType::from_name(t),
                    _ => None,
                };
                let required = matches!(n.props.get("required"), Some(crate::Value::Bool(true)));
                let descriptor = FieldDescriptor::new(name, field_type.unwrap_or(FieldType::Text));
                let descriptor = if required {
                    descriptor.not_null()
                } else {
                    descriptor
                };
                Some((n.name().to_string(), descriptor))
            })
            .collect()
    }

    #[note("field-fielddescriptor-not-null")]
    pub fn not_null(mut self) -> Self {
        self.nullable = false;
        self
    }

    #[note("field-fielddescriptor-parse")]
    pub fn parse(&self, text: &str) -> Result<FieldValue, String> {
        if text.is_empty() && self.nullable {
            return Ok(FieldValue::Null);
        }
        self.field_type
            .parse(text)
            .map_err(|err| format!("field `{}`: {err}", self.name))
    }
}

/// **How a persistent field shows itself** (#126 stage 4), apart from what
/// it IS (its [`FieldDescriptor`]): the classic field's `DisplayLabel`,
/// `DisplayFormat`, `EditMask`, `Visible` and `ReadOnly`. A grid column made
/// from the field starts with them, and the typed field reads its text
/// through them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FieldDisplay {
    /// The title a grid column or a label shows; empty means the field's name.
    pub label: String,
    /// A number's mask (`#,##0.00`); empty shows the text as stored.
    pub display_format: String,
    /// The edit mask a grid column takes; empty means none.
    pub edit_mask: String,
    /// `false` keeps the field out of the columns *Add all fields* makes.
    pub hidden: bool,
    /// `true` refuses every write through the field.
    pub read_only: bool,
}

impl FieldDisplay {
    /// What the `Field` node `field` keeps: absent props are the defaults.
    pub fn of(field: &crate::Node) -> Self {
        let text = |key: &str| match field.props.get(key) {
            Some(crate::Value::Str(s)) => s.trim().to_string(),
            _ => String::new(),
        };
        FieldDisplay {
            label: text("display_label"),
            display_format: text("display_format"),
            edit_mask: text("edit_mask"),
            hidden: matches!(field.props.get("visible"), Some(crate::Value::Bool(false))),
            read_only: matches!(field.props.get("readonly"), Some(crate::Value::Bool(true))),
        }
    }

    /// The `Field` of `dataset` that reads `column`, and how it shows
    /// itself; `None` when the dataset keeps no field for it.
    pub fn of_column<'a>(
        doc: &'a crate::Document,
        dataset: &'a crate::Node,
        column: &str,
    ) -> Option<(&'a crate::Node, Self)> {
        dataset
            .children
            .iter()
            .filter_map(|id| doc.node(id))
            .filter(|n| n.class == FIELD_CLASS)
            .find(|n| matches!(n.props.get("field"), Some(crate::Value::Str(f)) if f.trim() == column))
            .map(|n| (n, Self::of(n)))
    }

    /// `text` as the field shows it: through the display format, when
    /// there is one.
    pub fn shown(&self, text: &str) -> String {
        crate::number_format::format_display(text, &self.display_format)
    }
}

fn validate_decimal(text: &str) -> Result<String, String> {
    let body = text.strip_prefix(['-', '+']).unwrap_or(text);
    let mut digits = 0usize;
    let mut dots = 0usize;
    for ch in body.chars() {
        if ch.is_ascii_digit() {
            digits += 1;
        } else if ch == '.' {
            dots += 1;
        } else {
            return Err(format!("unexpected character `{ch}`"));
        }
    }
    if digits == 0 {
        return Err("no digits".to_string());
    }
    if dots > 1 {
        return Err("more than one decimal point".to_string());
    }
    Ok(text.to_string())
}

fn parse_boolean(text: &str) -> Result<bool, String> {
    match text {
        "true" | "True" | "TRUE" | "1" => Ok(true),
        "false" | "False" | "FALSE" | "0" => Ok(false),
        other => Err(format!("`{other}` is neither true nor false")),
    }
}

fn days_in_month(year: i64, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 0,
    }
}

fn validate_date(text: &str) -> Result<String, String> {
    let parts: Vec<&str> = text.split('-').collect();
    if parts.len() != 3 {
        return Err("expected YYYY-MM-DD".to_string());
    }
    if parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return Err("expected YYYY-MM-DD".to_string());
    }
    let year: i64 = parts[0].parse().map_err(|_| "year is not a number")?;
    let month: u32 = parts[1].parse().map_err(|_| "month is not a number")?;
    let day: u32 = parts[2].parse().map_err(|_| "day is not a number")?;
    if !(1..=12).contains(&month) {
        return Err(format!("month {month} is out of range"));
    }
    let max = days_in_month(year, month);
    if day < 1 || day > max {
        return Err(format!("{year}-{month:02} has no day {day}"));
    }
    Ok(text.to_string())
}

fn validate_time(text: &str) -> Result<String, String> {
    let (clock, fraction) = match text.split_once('.') {
        Some((clock, fraction)) => (clock, Some(fraction)),
        None => (text, None),
    };
    let parts: Vec<&str> = clock.split(':').collect();
    if parts.len() != 3 || parts.iter().any(|p| p.len() != 2) {
        return Err("expected HH:MM:SS".to_string());
    }
    let hour: u32 = parts[0].parse().map_err(|_| "hour is not a number")?;
    let minute: u32 = parts[1].parse().map_err(|_| "minute is not a number")?;
    let second: u32 = parts[2].parse().map_err(|_| "second is not a number")?;
    if hour > 23 {
        return Err(format!("hour {hour} is out of range"));
    }
    if minute > 59 {
        return Err(format!("minute {minute} is out of range"));
    }
    if second > 59 {
        return Err(format!("second {second} is out of range"));
    }
    if let Some(fraction) = fraction
        && (fraction.is_empty() || !fraction.chars().all(|c| c.is_ascii_digit()))
    {
        return Err("fractional seconds must be digits".to_string());
    }
    Ok(text.to_string())
}

fn validate_timestamp(text: &str) -> Result<String, String> {
    let body = text.strip_suffix('Z').unwrap_or(text);
    let (date, time) = body.split_once('T').ok_or("expected YYYY-MM-DDTHH:MM:SS")?;
    validate_date(date)?;
    validate_time(time)?;
    Ok(text.to_string())
}

fn encode_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(char::from_digit((byte >> 4) as u32, 16).expect("nibble is a hex digit"));
        out.push(char::from_digit((byte & 0x0f) as u32, 16).expect("nibble is a hex digit"));
    }
    out
}

fn decode_hex(text: &str) -> Result<Vec<u8>, String> {
    if !text.len().is_multiple_of(2) {
        return Err("odd number of hex digits".to_string());
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::with_capacity(chars.len() / 2);
    for pair in chars.chunks(2) {
        let hi = pair[0]
            .to_digit(16)
            .ok_or_else(|| format!("`{}` is not a hex digit", pair[0]))?;
        let lo = pair[1]
            .to_digit(16)
            .ok_or_else(|| format!("`{}` is not a hex digit", pair[1]))?;
        out.push(((hi << 4) | lo) as u8);
    }
    Ok(out)
}
