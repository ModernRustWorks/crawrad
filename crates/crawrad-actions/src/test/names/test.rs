use crawrad_ir::{Document, Node, Value};

use crate::Args;

/// A form with two buttons; the name of the second is the id of the first.
fn form() -> Document {
    let mut form = Document::new("form_main", "Form");
    for (id, name) in [("button1", "btn_save"), ("button2", "button1")] {
        let mut node = Node::new(id, "Button");
        node.props.insert("name".into(), Value::Str(name.into()));
        form.add_child("form_main", node).unwrap();
    }
    form
}

#[test]
fn a_component_told_by_its_name_is_told_by_its_id() {
    let form = form();
    for key in ["node", "parent", "control"] {
        let args = Args::text(key, "btn_save").by_id(Some(&form));
        assert_eq!(args.as_text(key), Some("button1"), "{key}");
    }
    let all = Args::texts("nodes", ["btn_save", "button2", "gone"]).by_id(Some(&form));
    assert_eq!(all.as_texts("nodes"), ["button1", "button2", "gone"]);
}

#[test]
fn an_id_comes_before_a_name_and_the_rest_is_left_alone() {
    let form = form();
    let id = Args::text("node", "button1").by_id(Some(&form));
    assert_eq!(id.as_text("node"), Some("button1"));
    let text = Args::text("text", "btn_save").by_id(Some(&form));
    assert_eq!(text.as_text("text"), Some("btn_save"));
    let closed = Args::text("node", "btn_save").by_id(None);
    assert_eq!(closed.as_text("node"), Some("btn_save"));
}
