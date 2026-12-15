//! *Add all fields* on a grid over a dataset that keeps persistent fields.

use super::*;
use crawrad_ir::{Document, Node, Value};

/// **The grid takes the dataset's fields, with no database** (#126 stage
/// 4): the fields the form keeps are what the grid offers, in their order
/// and with their types -- a dataset left inactive at design time shows no
/// rows, and the grid must not need them.
#[test]
fn a_grid_over_a_dataset_with_fields_offers_them() {
    let mut doc = Document::new("form_main", "Form");
    doc.add_child("form_main", Node::new("conn1", "Connection"))
        .unwrap();
    let mut dst = Node::new("dst1", "Dataset");
    dst.props
        .insert("connection".into(), Value::Ref("conn1".into()));
    doc.add_child("form_main", dst).unwrap();
    for (id, column, kind) in [("field1", "id", "integer"), ("field2", "name", "text")] {
        let mut f = Node::new(id, "Field");
        f.props.insert("field".into(), Value::Str(column.into()));
        f.props.insert("data_type".into(), Value::Enum(kind.into()));
        doc.add_child("dst1", f).unwrap();
    }
    let mut grid = Node::new("grid1", "Grid");
    grid.props
        .insert("data_source".into(), Value::Ref("dst1".into()));
    doc.add_child("form_main", grid).unwrap();

    let mut host = HostModel::new();
    host.open_form(Doc::new(doc), None);
    assert_eq!(
        host.fields_to_add(None, "grid1"),
        Some((
            vec!["id".to_string(), "name".to_string()],
            vec!["integer".to_string(), "text".to_string()]
        ))
    );
}
