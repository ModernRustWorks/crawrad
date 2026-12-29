//! The field contract: the type system itself, independent of any store.

use crate::field::{ColumnLook, FieldDescriptor, FieldType, FieldValue};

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

// ---------------------------------------------------------------------------
// ColumnLook -- one home for how the designer presents a column (#126, item 4)
// ---------------------------------------------------------------------------

#[test]
fn a_number_reads_against_the_right_edge_and_text_does_not() {
    assert!(FieldType::Integer.column_look().right_aligned);
    assert!(FieldType::Float.column_look().right_aligned);
    assert!(FieldType::Decimal.column_look().right_aligned);
    assert!(!FieldType::Text.column_look().right_aligned);
    assert!(!FieldType::Memo.column_look().right_aligned);
    assert!(!FieldType::Bytes.column_look().right_aligned);
}

#[test]
fn only_the_fractional_types_carry_a_format() {
    assert_eq!(
        FieldType::Float.column_look().display_format,
        Some("#,##0.00")
    );
    assert_eq!(
        FieldType::Decimal.column_look().display_format,
        Some("#,##0.00"),
        "money must read like money, the same way Float already did"
    );
    assert_eq!(
        FieldType::Integer.column_look().display_format,
        None,
        "an integer with two decimal places would be a lie"
    );
}

#[test]
fn a_boolean_is_drawn_as_a_box_and_nothing_else_is() {
    assert!(FieldType::Boolean.column_look().check_box);
    for t in FieldType::ALL {
        if t != FieldType::Boolean {
            assert!(!t.column_look().check_box, "{t} must not be a check box");
        }
    }
}

#[test]
fn the_date_types_are_plain_on_purpose_and_this_test_is_the_reminder() {
    // Not an oversight: how a date column is aligned and formatted is a
    // decision the owner takes by looking at it, and none of the three can
    // reach a column from the probe yet. When he decides, `column_look` is
    // the one place to change -- and THIS test is what will fail, which is
    // how the decision gets recorded instead of drifting in.
    for t in [FieldType::Date, FieldType::Time, FieldType::Timestamp] {
        assert_eq!(
            t.column_look(),
            ColumnLook::PLAIN,
            "{t} has gained a look: say so here, deliberately"
        );
        assert!(
            !t.has_probe_source(),
            "{t} now comes from the probe, so its look is reachable and has to be decided"
        );
    }
}

#[test]
fn every_type_answers_without_panicking_and_the_match_stays_exhaustive() {
    // The point of the exhaustive match in `column_look`: a type added to
    // FieldType cannot reach a grid column with no decision behind it.
    for t in FieldType::ALL {
        let look = t.column_look();
        if look.width.is_some() {
            assert!(look.right_aligned, "{t} suggests a width but no alignment");
        }
        if look.check_box {
            assert_eq!(look.display_format, None, "{t} is a box, not a number");
        }
    }
}

/// **A dataset's persistent fields** are its `Field` items, typed by their
/// `data_type`; a nameless item names nothing, and an unknown type reads as
/// text rather than losing the field (#126).
#[test]
fn a_dataset_s_fields_are_its_field_items() {
    use crate::field::FIELD_CLASS;
    use crate::{Document, Node, Value};
    let mut doc = Document::new("form", "Form");
    doc.add_child("form", Node::new("dst1", "Dataset"))
        .expect("dataset");
    let field = |id: &str, name: &str, kind: &str, required: bool| {
        let mut n = Node::new(id, FIELD_CLASS);
        n.props.insert("field".into(), Value::Str(name.into()));
        n.props.insert("data_type".into(), Value::Enum(kind.into()));
        n.props.insert("required".into(), Value::Bool(required));
        n
    };
    for n in [
        field("fld1", "id", "integer", true),
        field("fld2", "name", "text", false),
        field("fld3", "", "text", false),
        field("fld4", "notes", "made_up", false),
    ] {
        doc.add_child("dst1", n).expect("field");
    }
    let dataset = doc.node("dst1").expect("dataset").clone();
    let fields = FieldDescriptor::of_dataset(&doc, &dataset);
    assert_eq!(
        fields,
        vec![
            FieldDescriptor::new("id", FieldType::Integer).not_null(),
            FieldDescriptor::new("name", FieldType::Text),
            FieldDescriptor::new("notes", FieldType::Text),
        ]
    );
    assert_eq!(
        FieldType::from_name("timestamp"),
        Some(FieldType::Timestamp)
    );
    assert_eq!(
        FieldType::from_name("TIMESTAMP"),
        None,
        "the stored name, exactly"
    );
}

/// A grid with no column of its own shows the dataset's fields as they show
/// themselves; its first own column takes over.
#[test]
fn a_grid_without_columns_shows_the_fields_of_its_dataset() {
    use crate::field::FIELD_CLASS;
    use crate::grid_columns::{ColumnSpec, GRID_COLUMN_CLASS};
    use crate::{Document, Node, Value};
    let mut doc = Document::new("form", "Form");
    let reference = |to: &str| Value::Ref(to.into());
    let word = |text: &str| Value::Str(text.into());
    let mut add = |parent: &str, node: Node| doc.add_child(parent, node).expect("added");
    add("form", Node::new("conn1", "Connection"));
    let dataset = Node::new("dst1", "Dataset").with_prop("connection", reference("conn1"));
    add("form", dataset);
    let grid = Node::new("grid1", "Grid").with_prop("data_source", reference("dst1"));
    add("form", grid);
    let field = |id: &str, name: &str, kind: &str| {
        Node::new(id, FIELD_CLASS)
            .with_prop("field", Value::Str(name.into()))
            .with_prop("data_type", Value::Enum(kind.into()))
    };
    let id = field("fld1", "id", "integer").with_prop("visible", Value::Bool(false));
    add("dst1", id);
    let day = field("fld2", "day", "date").with_prop("display_format", word("dd/mm/yyyy"));
    add("dst1", day);
    let price = field("fld3", "unit_price", "decimal").with_prop("display_label", word("Price"));
    add("dst1", price);
    add("dst1", field("fld4", "", "text"));

    let shown = ColumnSpec::of_grid(&doc, doc.node("grid1").unwrap());
    let shown: Vec<(&str, &str, &str, &str)> = shown
        .iter()
        .map(|c| {
            let (field, title) = (c.field.as_str(), c.title.as_str());
            (field, title, c.align.as_str(), c.display_format.as_str())
        })
        .collect();
    let decimal = FieldType::Decimal.column_look().display_format;
    let decimal = decimal.unwrap_or_default();
    assert_eq!(
        shown,
        [
            ("day", "Day", "taLeftJustify", "dd/mm/yyyy"),
            ("unit_price", "Price", "taRightJustify", decimal),
        ]
    );

    let own = Node::new("col1", GRID_COLUMN_CLASS).with_prop("field", Value::Str("id".into()));
    doc.add_child("grid1", own).expect("added");
    let shown = ColumnSpec::of_grid(&doc, doc.node("grid1").unwrap());
    assert_eq!(shown.len(), 1);
}
