//! **What the derive has to produce** (#154).
//!
//! The reference is not an idea of mine: `components/portadb/tests/` carried
//! four `FromRow` impls written by hand, and these assert that the generated
//! one behaves as those did -- the column resolved by name, once per result
//! set, and a missing column refused at `plan` rather than at the first row.

use portadb::row_ref::FromRow;
use portadb::{Row, Value};
use portadb_derive::FromRow;

/// A result set's column names, as a driver reports them.
fn columns(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| (*n).to_string()).collect()
}

/// One row, built from the REAL `Row` -- which already implements `RowRef`, so
/// nothing here is a stand-in that could flatter the generated code.
///
/// The names are carried too, because a `Row` without them is not a row a
/// driver ever produces.
fn a_row(names: &[&str], values: Vec<Value>) -> Row {
    Row::new(columns(names), values)
}

#[derive(Debug, PartialEq, Eq, FromRow)]
struct Person {
    id: i64,
    name: String,
    bio: Option<String>,
}

#[test]
fn a_struct_reads_each_field_from_the_column_of_the_same_name() {
    let plan = Person::plan(&columns(&["id", "name", "bio"])).expect("the plan resolves");
    let row = a_row(
        &["id", "name", "bio"],
        vec![
            Value::Integer(1),
            Value::Text("Alice".to_string()),
            Value::Text("developer".to_string()),
        ],
    );
    let read = Person::from_row(&plan, &row).expect("the row decodes");
    assert_eq!(
        read,
        Person {
            id: 1,
            name: "Alice".to_string(),
            bio: Some("developer".to_string()),
        }
    );
}

#[test]
fn the_columns_are_found_by_name_and_not_by_position() {
    // This is the whole point of `plan`: a query that selects the same columns
    // in another order must decode the same struct. A derive that generated
    // positional indices would pass the test above and fail here.
    let plan = Person::plan(&columns(&["bio", "id", "name"])).expect("the plan resolves");
    let row = a_row(
        &["bio", "id", "name"],
        vec![
            Value::Text("developer".to_string()),
            Value::Integer(7),
            Value::Text("Bob".to_string()),
        ],
    );
    let read = Person::from_row(&plan, &row).expect("the row decodes");
    assert_eq!(read.id, 7, "id came from the wrong column");
    assert_eq!(read.name, "Bob");
    assert_eq!(read.bio.as_deref(), Some("developer"));
}

#[test]
fn a_null_reaches_an_option_and_refuses_a_plain_field() {
    let plan = Person::plan(&columns(&["id", "name", "bio"])).expect("the plan resolves");
    let row = a_row(
        &["id", "name", "bio"],
        vec![
            Value::Integer(2),
            Value::Text("Cleo".to_string()),
            Value::Null,
        ],
    );
    let read = Person::from_row(&plan, &row).expect("a null bio is a None");
    assert_eq!(read.bio, None);

    // And the same null in a field that is not an Option is an error, which is
    // the behaviour the hand-written impls had because `decode` decides it.
    let row = a_row(
        &["id", "name", "bio"],
        vec![Value::Null, Value::Text("Cleo".to_string()), Value::Null],
    );
    Person::from_row(&plan, &row).expect_err("a null id must not become 0");
}

#[test]
fn a_column_the_query_did_not_select_is_refused_at_the_plan() {
    // At `plan` and not at the first row: one failure for the whole result set,
    // before any decoding, which is what the two-phase trait buys.
    let why = Person::plan(&columns(&["id", "name"])).expect_err("bio is missing");
    let said = why.to_string();
    assert!(
        said.contains("bio"),
        "the refusal must name the column that is missing: {said}"
    );
}

#[derive(Debug, PartialEq, Eq, FromRow)]
struct Renamed {
    id: i64,
    #[portadb(rename = "biography")]
    bio: String,
}

#[test]
fn rename_reads_the_column_the_database_actually_has() {
    let plan = Renamed::plan(&columns(&["id", "biography"])).expect("the plan resolves");
    let row = a_row(
        &["id", "biography"],
        vec![Value::Integer(3), Value::Text("writer".to_string())],
    );
    let read = Renamed::from_row(&plan, &row).expect("the row decodes");
    assert_eq!(
        read,
        Renamed {
            id: 3,
            bio: "writer".to_string(),
        }
    );

    // And the field's own name is NOT also accepted: a struct that silently
    // took either name would hide a typo in the rename.
    Renamed::plan(&columns(&["id", "bio"])).expect_err("the renamed column is the only one");
}

#[derive(Debug, FromRow)]
struct OneField {
    only: i64,
}

#[test]
fn a_struct_of_one_field_needs_no_special_case() {
    let plan = OneField::plan(&columns(&["only"])).expect("the plan resolves");
    let row = a_row(&["only"], vec![Value::Integer(42)]);
    assert_eq!(OneField::from_row(&plan, &row).expect("decodes").only, 42);
}

#[test]
fn the_plan_is_copy_so_a_long_result_set_does_not_allocate_per_row() {
    // One `usize` per field and nothing else. If the plan ever grew a `String`
    // this stops compiling, which is the point of asserting it.
    let plan = Person::plan(&columns(&["id", "name", "bio"])).expect("the plan resolves");
    let again = plan;
    let _ = plan;
    let _ = again;
}
