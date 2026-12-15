//! "Add all fields": one column per new field, typed defaults, one undo.

use super::*;
use crate::{Args, Author, Context, Project};
use crawrad_designer::clipboard::Clipboard;
use crawrad_doc::Doc;
use crawrad_ir::{Document, Node};
use crawrad_registry::Registry;

fn form() -> Doc {
    let mut d = Document::new("form_main", "Form");
    let mut grid = Node::new("grid1", "Grid");
    grid.set_rect(Rect::new(0.0, 0.0, 300.0, 200.0));
    d.add_child("form_main", grid).unwrap();
    let mut button = Node::new("button1", "Button");
    button.set_rect(Rect::new(0.0, 210.0, 80.0, 24.0));
    d.add_child("form_main", button).unwrap();
    Doc::new(d)
}

fn ctx<'a>(doc: &'a Doc, reg: &'a Registry, clipboard: &'a Clipboard) -> Context<'a> {
    Context {
        doc: Some(doc),
        registry: reg,
        clipboard,
        args: Args::none(),
        project: Project::default(),
        author: Author::User,
        editor_dirty: false,
        text: Default::default(),
    }
}

fn columns(d: &Doc) -> Vec<&Node> {
    let ir = d.ir();
    ir.node("grid1")
        .unwrap()
        .children
        .iter()
        .filter_map(|id| ir.node(id))
        .collect()
}

#[test]
fn one_column_per_field_with_the_defaults_of_its_type() {
    let (mut d, r, a) = (form(), Registry::builtin(), Clipboard::default());
    let e = add_all_fields(
        &ctx(&d, &r, &a),
        "grid1",
        &["id", "balance", "customer_name"],
        &["INTEGER", "REAL", "TEXT"],
    );
    d.apply(e.transaction.expect("a transaction")).unwrap();
    let cols = columns(&d);
    assert_eq!(cols.len(), 3);
    assert!(cols.iter().all(|c| c.class == GRID_COLUMN_CLASS));
    let prop = |i: usize, k: &str| cols[i].props.get(k).cloned();
    assert_eq!(prop(0, "field"), Some(Value::Str("id".into())));
    assert_eq!(
        prop(0, "alignment"),
        Some(Value::Enum("taRightJustify".into()))
    );
    assert_eq!(prop(0, "width"), Some(Value::Int(70)));
    assert_eq!(
        prop(1, "display_format"),
        Some(Value::Str("#,##0.00".into()))
    );
    assert_eq!(
        prop(1, "alignment"),
        Some(Value::Enum("taRightJustify".into()))
    );
    assert_eq!(prop(2, "title"), Some(Value::Str("Customer name".into())));
    assert_eq!(
        prop(2, "alignment"),
        Some(Value::Enum("taLeftJustify".into()))
    );
    assert_eq!(prop(2, "width"), Some(Value::Int(0)));
    assert_eq!(prop(0, "field_type"), Some(Value::Str("INTEGER".into())));
    assert_eq!(prop(1, "field_type"), Some(Value::Str("REAL".into())));
    assert_eq!(prop(2, "field_type"), Some(Value::Str("TEXT".into())));
    // three distinct names
    let mut ids: Vec<_> = cols.iter().map(|c| c.id.clone()).collect();
    ids.dedup();
    assert_eq!(ids.len(), 3);
}

#[test]
fn boolean_field_gets_checkbox_renderer() {
    let (mut d, r, a) = (form(), Registry::builtin(), Clipboard::default());
    let e = add_all_fields(&ctx(&d, &r, &a), "grid1", &["is_active"], &["BOOLEAN"]);
    d.apply(e.transaction.expect("a transaction")).unwrap();
    let cols = columns(&d);
    assert_eq!(cols.len(), 1);
    assert_eq!(
        cols[0].props.get("renderer").cloned(),
        Some(Value::Enum("crCheckBox".into()))
    );
}

#[test]
fn pressing_it_again_adds_only_the_new_fields() {
    let (mut d, r, a) = (form(), Registry::builtin(), Clipboard::default());
    let e = add_all_fields(&ctx(&d, &r, &a), "grid1", &["id", "name"], &[]);
    d.apply(e.transaction.unwrap()).unwrap();
    let again = add_all_fields(&ctx(&d, &r, &a), "grid1", &["id", "name"], &[]);
    assert!(again.transaction.is_none(), "nothing new to add");
    let more = add_all_fields(&ctx(&d, &r, &a), "grid1", &["id", "name", "city"], &[]);
    d.apply(more.transaction.unwrap()).unwrap();
    assert_eq!(columns(&d).len(), 3);
}

#[test]
fn one_undo_takes_every_column_back() {
    let (mut d, r, a) = (form(), Registry::builtin(), Clipboard::default());
    let e = add_all_fields(&ctx(&d, &r, &a), "grid1", &["id", "name", "city"], &[]);
    d.apply(e.transaction.unwrap()).unwrap();
    assert_eq!(columns(&d).len(), 3);
    d.undo().unwrap();
    assert!(columns(&d).is_empty());
}

#[test]
fn a_component_without_grid_columns_is_refused() {
    let (d, r, a) = (form(), Registry::builtin(), Clipboard::default());
    let e = add_all_fields(&ctx(&d, &r, &a), "button1", &["id"], &[]);
    assert!(e.transaction.is_none());
    let e = add_all_fields(&ctx(&d, &r, &a), "grid1", &[], &[]);
    assert!(e.transaction.is_none());
}

/// `inspector.open_collection` opens the Grid's columns and refuses a Button.
#[test]
fn open_collection_takes_a_grid_and_refuses_a_button() {
    let (d, r, a) = (form(), Registry::builtin(), Clipboard::default());
    let run = |node: &str| {
        let action = crate::catalogue()
            .into_iter()
            .find(|x| x.id == "inspector.open_collection")
            .expect("the action is in the catalogue");
        let mut c = ctx(&d, &r, &a);
        c.args = Args::text("node", node.to_string());
        (action.execute)(&c)
    };
    assert_eq!(
        run("grid1").inspector,
        Some(crate::InspectorCommand::OpenCollection {
            node: "grid1".into()
        })
    );
    let refused = run("button1");
    assert!(refused.inspector.is_none());
    assert!(
        refused
            .status
            .is_some_and(|s| s.contains("no item collection"))
    );
}

/// **A dataset's fields** (#126): one `Field` per field, typed in our own
/// system whether the kind came as our name or the probe's spelling.
#[test]
fn a_dataset_gets_one_typed_field_per_field() {
    let mut r = Registry::builtin();
    let mut dataset = crawrad_registry::components::grid::grid();
    dataset.class = "Dataset";
    dataset.children = crawrad_registry::Children::Collection { item: "Field" };
    r.register(dataset);
    let mut doc = Document::new("form_main", "Form");
    doc.add_child("form_main", Node::new("dst1", "Dataset"))
        .unwrap();
    let (mut d, a) = (Doc::new(doc), Clipboard::default());
    let e = add_all_fields(
        &ctx(&d, &r, &a),
        "dst1",
        &["id", "price"],
        &["integer", "REAL"],
    );
    d.apply(e.transaction.expect("fields added")).unwrap();
    let ir = d.ir();
    let fields = crawrad_ir::field::FieldDescriptor::of_dataset(ir, ir.node("dst1").unwrap());
    let types: Vec<_> = fields
        .iter()
        .map(|f| (f.name.as_str(), f.field_type))
        .collect();
    assert_eq!(
        types,
        vec![("id", FieldType::Integer), ("price", FieldType::Float)]
    );
}

/// The `Field` of a column is named after it -- the member the generated
/// code reads -- in snake case, never taking a name the dataset uses.
#[test]
fn a_dataset_s_field_is_named_after_its_column() {
    let mut r = Registry::builtin();
    let mut dataset = crawrad_registry::components::grid::grid();
    dataset.class = "Dataset";
    dataset.children = crawrad_registry::Children::Collection { item: "Field" };
    r.register(dataset);
    let mut doc = Document::new("form_main", "Form");
    doc.add_child("form_main", Node::new("dst1", "Dataset"))
        .unwrap();
    let (mut d, a) = (Doc::new(doc), Clipboard::default());
    let e = add_all_fields(
        &ctx(&d, &r, &a),
        "dst1",
        &["id", "CustomerName", "sql"],
        &[],
    );
    d.apply(e.transaction.expect("fields added")).unwrap();
    let ir = d.ir();
    let named = crawrad_ir::field::FieldDescriptor::of_dataset_named(ir, ir.node("dst1").unwrap());
    let names: Vec<(&str, &str)> = named
        .iter()
        .map(|(n, f)| (n.as_str(), f.name.as_str()))
        .collect();
    assert_eq!(
        names,
        vec![
            ("id", "id"),
            ("customer_name", "CustomerName"),
            ("sql_field", "sql")
        ],
        "the column stays the column; only the component's name is a member"
    );
}

/// **A grid over a dataset with persistent fields starts each column as its
/// field shows itself** (#126 stage 4): the field's DisplayLabel is the
/// title, its DisplayFormat, EditMask and ReadOnly carry over, and a field
/// marked not Visible gets no column.
#[test]
fn a_grid_s_columns_start_as_the_dataset_s_fields_show_themselves() {
    let mut doc = Document::new("form_main", "Form");
    doc.add_child("form_main", Node::new("conn1", "Connection"))
        .unwrap();
    let mut dst = Node::new("dst1", "Dataset");
    dst.props
        .insert("connection".into(), Value::Ref("conn1".into()));
    doc.add_child("form_main", dst).unwrap();
    let field = |id: &str, column: &str, props: &[(&str, Value)]| {
        let mut n = Node::new(id, "Field");
        n.props.insert("field".into(), Value::Str(column.into()));
        for (k, v) in props {
            n.props.insert((*k).into(), v.clone());
        }
        n
    };
    doc.add_child(
        "dst1",
        field(
            "field1",
            "price",
            &[
                ("display_label", Value::Str("Unit price".into())),
                ("display_format", Value::Str("#,##0.00".into())),
                ("readonly", Value::Bool(true)),
            ],
        ),
    )
    .unwrap();
    doc.add_child(
        "dst1",
        field("field2", "secret", &[("visible", Value::Bool(false))]),
    )
    .unwrap();
    let mut grid = Node::new("grid1", "Grid");
    grid.set_rect(Rect::new(0.0, 0.0, 300.0, 200.0));
    grid.props
        .insert("data_source".into(), Value::Ref("dst1".into()));
    doc.add_child("form_main", grid).unwrap();

    let (r, a) = (Registry::builtin(), Clipboard::default());
    let mut d = Doc::new(doc);
    let e = add_all_fields(
        &ctx(&d, &r, &a),
        "grid1",
        &["price", "secret", "city"],
        &["DECIMAL", "TEXT", "TEXT"],
    );
    d.apply(e.transaction.expect("columns added")).unwrap();
    let cols = columns(&d);
    let fields: Vec<&Value> = cols.iter().map(|c| &c.props["field"]).collect();
    assert_eq!(
        fields,
        vec![&Value::Str("price".into()), &Value::Str("city".into())],
        "the hidden field gets no column; a column without a field still comes"
    );
    let price = cols[0];
    assert_eq!(price.props["title"], Value::Str("Unit price".into()));
    assert_eq!(price.props["display_format"], Value::Str("#,##0.00".into()));
    assert_eq!(price.props["readonly"], Value::Bool(true));
    assert_eq!(
        cols[1].props["title"],
        Value::Str(title_from_field("city")),
        "no field: the column keeps its own title"
    );
}
