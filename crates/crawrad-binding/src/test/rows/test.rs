use datagrid::{Filter, Nulls, Order, Owned, Query, RowSource, SortKey};

use crate::rows::{ChartFollow, DatasetRows, GridFollow};
use crate::{DataRecord, DatasetAdapter, DatasetState};

/// Records 0 Carla, 1 Ana, 2 Bruno: sorted by name they are 1, 2, 0.
fn people() -> DatasetAdapter {
    let rows = [("7", "Carla"), ("8", "Ana"), ("9", "Bruno")];
    let records = rows
        .iter()
        .map(|(id, name)| {
            DataRecord::from([
                ("id".to_string(), (*id).to_string()),
                ("name".to_string(), (*name).to_string()),
            ])
        })
        .collect();
    DatasetAdapter::new(&["id", "name"], records)
}

fn by_name() -> Query {
    Query {
        sort: vec![SortKey {
            column: "name".to_string(),
            order: Order::Asc,
            nulls: Nulls::First,
        }],
        ..Query::default()
    }
}

fn name(dataset: &DatasetAdapter) -> String {
    dataset.field_or_create("name").get()
}

/// The grid is sorted, the person picks its first row and deletes: Ana goes, not
/// the first record of the table.
#[test]
fn delete_in_a_sorted_grid_takes_the_record_on_screen() {
    let dataset = people();
    let mut follow = GridFollow::default();
    assert!(follow.rows(&dataset).is_some());
    assert_eq!(follow.row(&dataset, None, 0), Some(0));

    // The sort moves the grid to where Carla is now, not the dataset.
    assert_eq!(follow.row(&dataset, Some(&by_name()), 0), Some(2));
    assert_eq!(name(&dataset), "Carla");

    assert_eq!(follow.row(&dataset, Some(&by_name()), 0), None);
    assert_eq!(name(&dataset), "Ana");
    dataset.delete().expect("deleted");
    let left = dataset.collection().window(0, 9);
    let left: Vec<&str> = left.iter().map(|r| r["name"].as_str()).collect();
    assert_eq!(left, ["Carla", "Bruno"]);

    // The rows are read again and the grid stands on the record that took its place.
    assert!(follow.rows(&dataset).is_some());
    assert_eq!(name(&dataset), "Bruno");
    assert_eq!(follow.row(&dataset, Some(&by_name()), 0), Some(0));
    assert!(follow.rows(&dataset).is_none(), "nothing else changed");
}

#[test]
fn the_grid_follows_a_dataset_that_moves() {
    let dataset = people();
    let mut follow = GridFollow::default();
    follow.rows(&dataset);
    follow.row(&dataset, Some(&by_name()), 0);
    dataset.collection().next();
    assert_eq!(name(&dataset), "Ana");
    assert!(follow.rows(&dataset).is_none(), "the records are the same");
    assert_eq!(follow.row(&dataset, Some(&by_name()), 2), Some(0));
    assert_eq!(follow.row(&dataset, Some(&by_name()), 0), None);
}

/// The filter hides the record: the dataset comes to a row the person can see.
#[test]
fn a_filter_that_hides_the_record_moves_the_dataset() {
    let dataset = people();
    let mut follow = GridFollow::default();
    follow.rows(&dataset);
    follow.row(&dataset, None, 0);
    let only_bruno = Query {
        filter: Some(Filter::Eq(
            "name".to_string(),
            Owned::Text("Bruno".to_string()),
        )),
        ..Query::default()
    };
    assert_eq!(follow.row(&dataset, Some(&only_bruno), 0), Some(0));
    assert_eq!(name(&dataset), "Bruno");
}

/// A record being changed is not left by a click on another row.
#[test]
fn the_grid_goes_back_to_the_record_being_changed() {
    let dataset = people();
    let mut follow = GridFollow::default();
    follow.rows(&dataset);
    follow.row(&dataset, None, 0);
    dataset.edit().expect("editing");
    assert_eq!(follow.row(&dataset, None, 2), Some(0));
    assert_eq!(dataset.collection().cursor(), Some(0));
    // The grid's own new row is after the last one: it is left alone.
    assert_eq!(follow.row(&dataset, None, 3), None);
}

/// What the grid writes is a change of the dataset.
#[test]
fn a_cell_written_in_the_grid_is_saved_through_the_dataset() {
    let dataset = people();
    let rows = DatasetRows::new(&dataset);
    let to = |text: &str| vec![("name".to_string(), Some(Owned::Text(text.to_string())))];
    rows.update(2, &to("Bruna")).expect("saved");
    assert_eq!(dataset.state().get(), DatasetState::Browse);
    assert_eq!(dataset.collection().cursor(), Some(2));
    assert_eq!(name(&dataset), "Bruna");
    assert_eq!(rows.insert(&to("Davi")).expect("inserted"), 3);
    assert_eq!(name(&dataset), "Davi");

    dataset.edit().expect("editing");
    assert!(rows.update(0, &to("Zoe")).is_err(), "Davi is being changed");
}

/// `AutoEdit`: a control may be typed in while the record is only shown, and what
/// is typed starts the edit. Without it, only the program starts one.
#[test]
fn what_is_typed_starts_the_edit_of_the_record_shown() {
    let dataset = people();
    dataset.collection().set_cursor(Some(0));
    assert!(dataset.takes_changes(true) && !dataset.takes_changes(false));

    dataset.field_or_create("name").set("Anna".to_string());
    assert_eq!(dataset.state().get(), DatasetState::Edit);
    assert!(dataset.takes_changes(false));
    dataset.post().expect("saved");
    assert_eq!(name(&dataset), "Anna");

    let empty = DatasetAdapter::new(&["name"], Vec::new());
    assert!(!empty.takes_changes(true), "there is no record to change");
    assert_eq!(
        empty.takes_rows(true),
        empty.state().get() == DatasetState::Browse
    );
}

/// A save the dataset refuses leaves it as it was before the grid wrote: the row
/// may be left, and another one changed.
#[test]
fn a_refused_cell_does_not_hold_the_dataset() {
    let dataset = people();
    let rows = DatasetRows::new(&dataset);
    let refuse = || dataset.refusals().set("name", Some("too long".to_string()));
    let change = [("id".to_string(), Some(Owned::Int(1)))];
    refuse();
    let why = rows.update(0, &change).expect_err("refused");
    assert!(why.to_string().contains("too long"), "{why}");
    assert_eq!(dataset.state().get(), DatasetState::Browse);

    // A change the program began is the program's to end.
    dataset.edit().expect("editing");
    refuse();
    assert!(rows.update(0, &change).is_err());
    assert_eq!(dataset.state().get(), DatasetState::Edit);
}

/// A chart reads the records once, and again when one of them changes or other fields
/// are wanted.
#[test]
fn a_chart_reads_its_records_again_only_when_they_changed() {
    let dataset = people();
    let mut follow = ChartFollow::default();
    let records = follow.records(&dataset, "name:id").expect("not read yet");
    assert_eq!(records.len(), 3);
    assert_eq!(records.text(1, "NAME").as_deref(), Some("Ana"));
    assert_eq!(records.text(1, "city"), None);
    assert!(follow.records(&dataset, "name:id").is_none());
    assert!(follow.records(&dataset, "id:id").is_some());

    dataset.delete().expect("the first record");
    let records = follow.records(&dataset, "id:id").expect("one was deleted");
    assert_eq!(records.len(), 2);
}
