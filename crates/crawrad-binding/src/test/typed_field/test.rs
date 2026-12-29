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

#[test]
fn a_field_shows_itself_as_the_form_keeps_it() {
    let adapter = people();
    let mut id = TypedField::new("id", FieldType::Integer, false).with_display(FieldDisplay {
        label: "Code".into(),
        display_format: "#,##0".into(),
        read_only: true,
        ..FieldDisplay::default()
    });
    id.attach(&adapter);
    assert_eq!(id.label(), "Code");
    let before = id.text();
    assert!(id.set_text("1234567").is_err(), "a read-only field refuses");
    assert_eq!(id.text(), before, "and keeps its value");
    let plain = TypedField::new("name", FieldType::Text, true);
    assert_eq!(plain.label(), "name", "no DisplayLabel: the name");
    assert!(!plain.is_read_only());
}

#[test]
fn the_display_text_goes_through_the_format() {
    let adapter = people();
    let mut id = TypedField::new("id", FieldType::Integer, false).with_display(FieldDisplay {
        display_format: "0000".into(),
        ..FieldDisplay::default()
    });
    id.attach(&adapter);
    id.set_text("7").unwrap();
    assert_eq!(id.text(), "7", "what is stored");
    assert_eq!(id.display_text(), "0007", "what is shown");
}

/// What does not read as a number is said by the field, holds the save back,
/// and survives the typing in another field -- until the record is let go.
#[test]
fn a_refused_text_is_told_and_holds_the_save_until_it_is_right() {
    let adapter = people();
    let mut id = TypedField::new("id", FieldType::Integer, false);
    let mut name = TypedField::new("name", FieldType::Text, true);
    id.attach(&adapter);
    name.attach(&adapter);

    assert!(id.set_text("abc").is_err());
    assert!(id.error().is_some());
    name.set_text("Cris").expect("another field takes its text");
    assert!(id.error().is_some(), "still refused");
    assert!(
        adapter.post().is_err(),
        "the old number is not saved instead"
    );

    id.set_text("7").expect("a number");
    assert_eq!(id.error(), None);
    adapter.post().expect("saved");
    assert_eq!(id.text(), "7");

    name.set_text("Dora").expect("text");
    let before = adapter.revision();
    id.refuse("only even numbers".to_string());
    assert!(adapter.revision() > before, "the form hears of the refusal");
    let told = adapter.revision();
    id.refuse("only even numbers".to_string());
    assert_eq!(adapter.revision(), told, "said once");
    assert_eq!(adapter.post(), Err("only even numbers".to_string()));
    adapter.cancel().expect("let go");
    assert_eq!(id.error(), None);
    assert_eq!(name.text(), "Cris");
}

/// Each change a program may want to show grows the revision.
#[test]
fn the_revision_grows_with_what_there_is_to_show() {
    let adapter = people();
    let mut id = TypedField::new("id", FieldType::Integer, false);
    id.attach(&adapter);
    let mut last = adapter.revision();
    let mut grew = |what: &str| {
        let now = adapter.revision();
        assert_ne!(now, last, "{what}");
        last = now;
    };
    adapter.edit().expect("editing");
    grew("the state");
    id.set_text("9").expect("a number");
    grew("a value");
    adapter.post().expect("saved");
    grew("a save");
    adapter.collection().next();
    grew("another record");
}
