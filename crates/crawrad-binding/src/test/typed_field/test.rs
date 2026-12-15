//! A dataset's persistent field, typed (#126): reads the current record in
//! its own type, follows the cursor, and writes back only its own type.

use super::*;
use crate::adapter::dataset::{DataRecord, DatasetAdapter};

fn people() -> DatasetAdapter {
    let row = |id: &str, name: &str| {
        let mut r = DataRecord::new();
        r.insert("id".to_string(), id.to_string());
        r.insert("name".to_string(), name.to_string());
        r
    };
    DatasetAdapter::new(&["id", "name"], vec![row("1", "Ana"), row("2", "Bia")])
}

#[test]
fn before_the_dataset_opens_the_value_is_null() {
    let id = TypedField::new("id", FieldType::Integer, false);
    assert_eq!(id.value(), Ok(FieldValue::Null));
    assert_eq!(id.text(), "");
    assert!(
        id.set(&FieldValue::Integer(3)).is_err(),
        "nowhere to write yet"
    );
}

#[test]
fn an_attached_field_reads_the_current_record_typed_and_follows_the_cursor() {
    let adapter = people();
    let mut id = TypedField::new("id", FieldType::Integer, false);
    let mut name = TypedField::new("name", FieldType::Text, true);
    id.attach(&adapter);
    name.attach(&adapter);
    assert_eq!(id.value(), Ok(FieldValue::Integer(1)));
    assert_eq!(name.value(), Ok(FieldValue::Text("Ana".into())));
    adapter.collection().next();
    assert_eq!(id.value(), Ok(FieldValue::Integer(2)), "the cursor moved");
    assert_eq!(name.text(), "Bia");
}

#[test]
fn a_write_takes_the_field_s_own_type_only() {
    let adapter = people();
    let mut name = TypedField::new("name", FieldType::Text, true);
    name.attach(&adapter);
    name.set(&FieldValue::Text("Cris".into()))
        .expect("text into text");
    assert_eq!(name.text(), "Cris");
    let why = name
        .set(&FieldValue::Integer(5))
        .expect_err("integer into text");
    assert!(why.contains("text"), "{why}");
}

#[test]
fn a_typed_text_is_checked_before_it_is_kept() {
    let adapter = people();
    let mut id = TypedField::new("id", FieldType::Integer, false);
    id.attach(&adapter);
    id.set_text("7").expect("a number into an integer");
    assert_eq!(id.value(), Ok(FieldValue::Integer(7)));
    assert!(id.set_text("seven").is_err(), "not a number");
    assert_eq!(id.text(), "7", "a refused text leaves the value alone");
}
