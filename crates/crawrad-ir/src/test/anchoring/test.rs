use super::*;
use std::collections::BTreeMap;

fn anchors(left: bool, top: bool, right: bool, bottom: bool) -> Value {
    let edges = [
        ("left", left),
        ("top", top),
        ("right", right),
        ("bottom", bottom),
    ];
    let edges = edges.map(|(k, on)| (k.to_string(), Value::Bool(on)));
    Value::Map(BTreeMap::from(edges))
}

fn add(doc: &mut Document, parent: &str, class: &str, id: &str, prop: Option<(&str, Value)>) {
    let mut node = Node::new(id, class);
    if let Some((key, value)) = prop {
        node.props.insert(key.into(), value);
    }
    doc.add_child(parent, node).unwrap();
}

#[test]
fn what_is_held_comes_from_align_then_anchors_then_left_and_top() {
    let mut node = Node::new("a", "Panel");
    let of = |h: Held| [h.left, h.top, h.right, h.bottom];
    assert_eq!(of(held(&node)), [true, true, false, false]);
    let given = anchors(false, false, true, true);
    node.props.insert("anchors".into(), given);
    assert_eq!(of(held(&node)), [false, false, true, true]);
    for (align, edges) in [
        ("Top", [true, true, true, false]),
        ("Bottom", [true, false, true, true]),
        ("Left", [true, true, false, true]),
        ("Right", [false, true, true, true]),
        ("Client", [true; 4]),
        ("None", [false, false, true, true]),
    ] {
        node.props.insert("align".into(), Value::Enum(align.into()));
        assert_eq!(of(held(&node)), edges, "{align}");
    }
}

#[test]
fn a_parent_grows_only_while_every_container_above_does() {
    let mut doc = Document::new("form", "Form");
    let wide = || Some(("anchors", anchors(true, true, true, false)));
    let all = || Some(("anchors", anchors(true, true, true, true)));
    add(&mut doc, "form", "Panel", "head", wide());
    add(&mut doc, "head", "Label", "status", None);
    add(&mut doc, "form", "Panel", "page", all());
    add(
        &mut doc,
        "page",
        "Panel",
        "side",
        Some(("align", Value::Enum("Right".into()))),
    );
    add(&mut doc, "side", "Button", "go", None);
    add(&mut doc, "page", "PageControl", "pages", all());
    add(&mut doc, "pages", "TabSheet", "sheet", None);
    add(&mut doc, "sheet", "Memo", "memo", all());
    add(&mut doc, "page", "ToolBar", "bar", all());
    add(&mut doc, "bar", "Button", "tool", all());
    for (id, grows) in [
        ("head", (true, true)),
        ("status", (true, false)),
        ("side", (true, true)),
        ("go", (false, true)),
        ("memo", (true, true)),
        ("tool", (false, false)),
    ] {
        assert_eq!(parent_grows(&doc, id), grows, "{id}");
    }
}
