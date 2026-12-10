//! **One type vocabulary, and the gate that proves it is one.**
//!
//! The probe turns a `portadb::DataType` into a name; the designer turns that
//! name into a `crawrad_ir::field::FieldType`. The two halves live in
//! different crates and cannot share an enum -- the IR must not know `portadb`
//! exists, and the probe must not grow the designer's type system.
//!
//! So nothing in the compiler connects them, and the join was silent at BOTH
//! ends: `FieldType::from_probe_kind` ends in `_ => None`, and its only caller
//! does `.unwrap_or(FieldType::Text)`. A name the IR had not learned would
//! quietly become a text column.
//!
//! These tests are that missing connection.

use crate::{kind_name, value_kind};
use crawrad_ir::field::FieldType;
use portadb::DataType;

/// Every variant of `portadb::DataType`.
///
/// **The honest limit:** Rust has no stable way to enumerate a foreign enum, so
/// this list is written out. What keeps it from rotting is that
/// [`crate::kind_name`] matches `DataType` EXHAUSTIVELY -- a sixth variant
/// stops the crate compiling until somebody gives it a name -- plus
/// `every_variant_is_in_the_list_above` below, which fails the moment the
/// count moves. Neither can force the new variant into this array by itself;
/// together they make forgetting it loud instead of silent.
const EVERY_DATA_TYPE: [DataType; 5] = [
    DataType::Integer,
    DataType::Real,
    DataType::Text,
    DataType::Blob,
    DataType::Boolean,
];

#[test]
fn every_name_the_probe_can_produce_is_a_name_the_designer_can_read() {
    for kind in EVERY_DATA_TYPE {
        let name = kind_name(kind);
        assert!(
            FieldType::from_probe_kind(name).is_some(),
            "the probe answers `{name}` for {kind:?}, and the IR does not know it: \
             a column of that type would silently become text"
        );
    }
}

#[test]
fn the_name_survives_the_trip_without_changing_meaning() {
    // Not just "some type", but the RIGHT one. A mapping that sent every name
    // to `Text` would pass the test above and fail this one.
    let expected = [
        (DataType::Integer, FieldType::Integer),
        (DataType::Real, FieldType::Float),
        (DataType::Text, FieldType::Text),
        (DataType::Blob, FieldType::Bytes),
        (DataType::Boolean, FieldType::Boolean),
    ];
    for (kind, want) in expected {
        let got = FieldType::from_probe_kind(kind_name(kind));
        assert_eq!(got, Some(want), "{kind:?} lost its meaning on the way");
    }
}

#[test]
fn every_variant_is_in_the_list_above() {
    // The exhaustive match is what makes a new variant break the build here.
    // It also means this test cannot be written to "discover" the count --
    // so the count is asserted, and moving it is a deliberate act.
    for kind in EVERY_DATA_TYPE {
        let _: &str = match kind {
            DataType::Integer => "integer",
            DataType::Real => "real",
            DataType::Text => "text",
            DataType::Blob => "blob",
            DataType::Boolean => "boolean",
        };
    }
    assert_eq!(
        EVERY_DATA_TYPE.len(),
        5,
        "a DataType variant was added or removed: teach `from_probe_kind` the \
         new name and `FieldType::column_look` how it looks, then fix this count"
    );
}

#[test]
fn the_sampled_value_answers_in_the_same_vocabulary() {
    // `value_kind` is the second producer of names -- it reads an actual value
    // rather than a declared column -- and it was never checked against the
    // IR at all.
    let values = [
        portadb::Value::Integer(1),
        portadb::Value::Real(1.5),
        portadb::Value::Text("x".to_string()),
        portadb::Value::Blob(vec![0]),
        portadb::Value::Boolean(true),
        portadb::Value::Null,
    ];
    for v in values {
        let name = value_kind(&v);
        assert!(
            FieldType::from_probe_kind(name).is_some(),
            "a sampled {v:?} is reported as `{name}`, which the IR cannot read"
        );
    }
}

#[test]
fn a_name_the_probe_never_produces_is_refused_rather_than_guessed() {
    // The fallback is the caller's business, not the IR's: `from_probe_kind`
    // says "I do not know this", and that is what lets a caller choose to be
    // loud. If it ever guessed, the gates above would become decorative.
    for unknown in ["NUMERIC", "DATE", "VARCHAR(20)", "", "   "] {
        assert_eq!(
            FieldType::from_probe_kind(unknown),
            None,
            "`{unknown}` is not a name this probe produces and must not be invented"
        );
    }
}
