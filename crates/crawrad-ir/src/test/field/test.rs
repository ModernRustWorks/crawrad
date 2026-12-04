//! The field contract: the type system itself, independent of any store.

use crate::field::{FieldDescriptor, FieldType, FieldValue};

/// One representative transport string per type.
///
/// The `match` is exhaustive on purpose: it **is** the coverage guard. A
/// new `FieldType` variant does not slip through untested — it stops this
/// function compiling, which is stronger than any assertion a test could
/// make about a list it was told to keep up to date.
fn sample(field_type: FieldType) -> &'static str {
    match field_type {
        FieldType::Text => "hello",
        FieldType::Memo => "line one\nline two",
        FieldType::Integer => "42",
        FieldType::Float => "1.5",
        FieldType::Decimal => "19.90",
        FieldType::Boolean => "true",
        FieldType::Date => "2026-12-04",
        FieldType::Time => "13:45:09",
        FieldType::Timestamp => "2026-12-04T13:45:09Z",
        FieldType::Bytes => "0fa0",
    }
}

#[test]
fn every_field_type_round_trips_through_the_string_transport() {
    assert_eq!(
        FieldType::ALL.len(),
        10,
        "the round trip must cover the whole type system, not a subset"
    );

    for field_type in FieldType::ALL {
        let text = sample(field_type);
        let value = field_type
            .parse(text)
            .unwrap_or_else(|err| panic!("{field_type} rejected its own sample: {err}"));
        assert_eq!(
            value.field_type(),
            Some(field_type),
            "{field_type} parsed into the wrong variant"
        );

        let back = value.to_transport_string();
        assert_eq!(back, text, "{field_type} did not survive the transport");

        let again = field_type
            .parse(&back)
            .unwrap_or_else(|err| panic!("{field_type} failed the second parse: {err}"));
        assert_eq!(again, value, "{field_type} is not idempotent");
    }
}

#[test]
fn null_is_a_variant_so_an_absent_field_stays_distinct_from_a_null_one() {
    // The transport cannot tell "" from null, so the descriptor decides.
    let nullable = FieldDescriptor::new("note", FieldType::Text);
    assert_eq!(nullable.parse(""), Ok(FieldValue::Null));

    // And `Option<FieldValue>` keeps its own job: no such field at all.
    let absent: Option<FieldValue> = None;
    assert!(absent.is_none());
    assert!(FieldValue::Null.is_null());
    assert_eq!(FieldValue::Null.field_type(), None);
}

#[test]
fn a_not_null_field_refuses_the_empty_string_instead_of_nulling_it() {
    let required = FieldDescriptor::new("qty", FieldType::Integer).not_null();
    let err = required.parse("").expect_err("NOT NULL must reject \"\"");
    assert!(
        err.contains("qty"),
        "the error must name the field, got: {err}"
    );

    let nullable = FieldDescriptor::new("qty", FieldType::Integer);
    assert_eq!(nullable.parse(""), Ok(FieldValue::Null));
}

#[test]
fn the_declared_backend_gap_is_the_reverse_of_what_the_epic_asked() {
    // The epic asked what happens to a backend type that maps to nothing.
    // Measured: no such case. The gap runs the other way.
    let designer_only: Vec<FieldType> = FieldType::ALL
        .into_iter()
        .filter(|t| !t.has_probe_source())
        .collect();

    assert_eq!(
        designer_only,
        vec![
            FieldType::Memo,
            FieldType::Decimal,
            FieldType::Date,
            FieldType::Time,
            FieldType::Timestamp,
        ],
        "these have no backend counterpart and can only be declared by the designer"
    );
    assert_eq!(
        FieldType::ALL.len() - designer_only.len(),
        5,
        "the other five are exactly portadb's storage classes"
    );
}

#[test]
fn a_date_is_validated_as_a_calendar_date_not_merely_as_a_shape() {
    assert!(
        FieldType::Date.parse("2024-02-29").is_ok(),
        "2024 is a leap year"
    );
    assert!(FieldType::Date.parse("2026-02-29").is_err(), "2026 is not");
    assert!(FieldType::Date.parse("1900-02-29").is_err(), "1900 is not");
    assert!(FieldType::Date.parse("2000-02-29").is_ok(), "2000 is");
    assert!(FieldType::Date.parse("2026-13-01").is_err());
    assert!(FieldType::Date.parse("2026-04-31").is_err());
    assert!(FieldType::Date.parse("2026-4-1").is_err(), "shape is fixed");
}

#[test]
fn a_time_and_a_timestamp_reject_out_of_range_clocks() {
    assert!(FieldType::Time.parse("23:59:59").is_ok());
    assert!(FieldType::Time.parse("24:00:00").is_err());
    assert!(FieldType::Time.parse("12:60:00").is_err());
    assert!(FieldType::Time.parse("12:00:60").is_err());
    assert!(FieldType::Time.parse("12:00:00.123").is_ok());
    assert!(FieldType::Time.parse("12:00:00.").is_err());

    assert!(FieldType::Timestamp.parse("2026-12-04T13:45:09").is_ok());
    assert!(FieldType::Timestamp.parse("2026-12-04 13:45:09").is_err());
    assert!(FieldType::Timestamp.parse("2026-02-30T00:00:00").is_err());
}

#[test]
fn a_decimal_keeps_its_digits_and_refuses_what_is_not_one() {
    assert_eq!(
        FieldType::Decimal.parse("-0.10"),
        Ok(FieldValue::Decimal("-0.10".to_string())),
        "trailing zeros are significant and must survive"
    );
    assert!(FieldType::Decimal.parse("1.2.3").is_err());
    assert!(FieldType::Decimal.parse("-").is_err());
    assert!(
        FieldType::Decimal.parse("1e5").is_err(),
        "exponent is a float"
    );
    assert!(FieldType::Float.parse("1e5").is_ok());
}

#[test]
fn bytes_round_trip_through_hex_and_refuse_a_broken_pair() {
    let value = FieldType::Bytes.parse("00ff10").expect("valid hex");
    assert_eq!(value, FieldValue::Bytes(vec![0x00, 0xff, 0x10]));
    assert_eq!(value.to_transport_string(), "00ff10");

    assert!(FieldType::Bytes.parse("abc").is_err(), "odd length");
    assert!(FieldType::Bytes.parse("zz").is_err(), "not hex");
}

#[test]
fn the_probe_vocabulary_joins_this_type_system_and_no_second_one() {
    // Every kind name `crawrad-dbprobe` can print must land in the contract:
    // the probe is the only shape the IDE ever sees, so a name it emits with
    // no home here would force a second set of type names to grow.
    let probe_emits = ["INTEGER", "REAL", "TEXT", "BLOB", "BOOLEAN"];
    for kind in probe_emits {
        let mapped = FieldType::from_probe_kind(kind)
            .unwrap_or_else(|| panic!("the probe prints `{kind}` and nothing maps it"));
        assert!(
            mapped.has_probe_source(),
            "`{kind}` mapped to {mapped}, which claims no probe source"
        );
    }

    // The five with a probe source are exactly the five it can produce.
    let with_source: Vec<FieldType> = FieldType::ALL
        .into_iter()
        .filter(|t| t.has_probe_source())
        .collect();
    assert_eq!(
        with_source.len(),
        probe_emits.len(),
        "has_probe_source and the probe's vocabulary disagree"
    );
    for field_type in with_source {
        assert!(
            probe_emits
                .iter()
                .any(|k| FieldType::from_probe_kind(k) == Some(field_type)),
            "{field_type} claims a probe source but no kind name maps to it"
        );
    }

    // Case does not matter, and an unknown name is a decision for the caller.
    assert_eq!(FieldType::from_probe_kind("real"), Some(FieldType::Float));
    assert_eq!(FieldType::from_probe_kind(" Text "), Some(FieldType::Text));
    assert_eq!(FieldType::from_probe_kind("GEOGRAPHY"), None);

    // And never money as a float.
    assert_ne!(FieldType::from_probe_kind("REAL"), Some(FieldType::Decimal));
}
