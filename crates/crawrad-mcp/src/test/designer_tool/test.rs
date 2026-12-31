//! The `designer.*` tools on a fake IDE: what they ask the catalogue to run,
//! and what they answer.

use super::{
    Designer, add_component, delete_component, get_component_properties, get_selection,
    list_components, select, selected, set_component_properties, wire_event,
};
use crate::protocol::{ToolCallResult, ToolContent};
use crawrad_ir::{Document, Node, Rect};
use serde_json::{Value, json};

fn content_json(res: &ToolCallResult) -> Value {
    let ToolContent::Text { text } = &res.content[0] else {
        panic!("expected text content");
    };
    serde_json::from_str(text).expect("read tool content must be valid JSON")
}

/// A form and the actions run on it; `component.add` adds a Button1 and
/// selects it, as the catalogue does.
struct Fake {
    doc: Option<crawrad_doc::Doc>,
    ran: Vec<(String, Value)>,
    /// The action that fails, when one does.
    fails: Option<&'static str>,
}

impl Fake {
    fn with_button() -> Self {
        let mut d = Document::new("form_main", "Form");
        d.add_child("form_main", Node::new("Button1", "Button"))
            .expect("a child");
        let doc = Some(crawrad_doc::Doc::new(d));
        Self {
            doc,
            ran: Vec::new(),
            fails: None,
        }
    }

    fn names(&self) -> Vec<&str> {
        self.ran.iter().map(|(n, _)| n.as_str()).collect()
    }
}

impl Designer for Fake {
    fn doc(&self) -> Option<&crawrad_doc::Doc> {
        self.doc.as_ref()
    }

    fn doc_mut(&mut self) -> Option<&mut crawrad_doc::Doc> {
        self.doc.as_mut()
    }

    fn run(&mut self, name: &str, args: &Value) -> Result<(), String> {
        self.ran.push((name.to_string(), args.clone()));
        if self.fails == Some(name) {
            return Err(format!("{name} refused"));
        }
        if let (Some(doc), "component.add") = (&self.doc, name) {
            let mut ir = doc.ir().clone();
            ir.add_child("form_main", Node::new("Button2", "Button"))
                .expect("a child");
            let mut doc = crawrad_doc::Doc::new(ir);
            doc.select_one("Button2");
            self.doc = Some(doc);
        }
        Ok(())
    }

    fn prop_keys(&self, _class: &str) -> Vec<&'static str> {
        vec!["caption"]
    }
}

fn code(answer: &(crate::protocol::ToolCallResult, &str)) -> Value {
    answer
        .0
        .data
        .as_ref()
        .map(|d| d["code"].clone())
        .unwrap_or_default()
}

#[test]
fn with_no_form_every_change_says_so_and_runs_nothing() {
    let mut f = Fake {
        doc: None,
        ran: Vec::new(),
        fails: None,
    };
    let id = json!({ "id": "Button1", "event": "clicked", "properties": {} });
    assert_eq!(code(&delete_component(&mut f, &id)), json!("no-form"));
    assert_eq!(
        code(&set_component_properties(&mut f, &id)),
        json!("no-form")
    );
    assert_eq!(
        code(&wire_event(&mut f, &id).unwrap_err()),
        json!("no-form")
    );
    assert!(f.ran.is_empty());
}

#[test]
fn delete_selects_by_name_and_never_takes_the_form() {
    let mut f = Fake::with_button();
    let a = delete_component(&mut f, &json!({ "id": "form_main" }));
    assert_eq!(code(&a), json!("cannot-delete-root"));
    let a = delete_component(&mut f, &json!({ "id": "Button1" }));
    assert_eq!(a.1, "applied");
    assert_eq!(f.names(), ["edit.delete"]);
    let selected = f.doc.as_ref().map(|d| d.selection().to_vec());
    assert_eq!(selected, Some(vec!["Button1".to_string()]));
}

#[test]
fn an_unknown_key_is_refused_without_running_and_a_known_one_runs() {
    let mut f = Fake::with_button();
    let args = json!({ "id": "Button1", "properties": { "caption": "OK", "colour": 1 } });
    let a = set_component_properties(&mut f, &args);
    assert_eq!(
        a.1, "applied",
        "one key applied: the call answers key by key"
    );
    assert_eq!(f.names(), ["component.set_property"]);
    assert_eq!(f.ran[0].1["key"], "caption");
    let only_unknown = json!({ "id": "Button1", "properties": { "colour": 1 } });
    let a = set_component_properties(&mut f, &only_unknown);
    assert_eq!(code(&a), json!("property-refused"));
    assert_eq!(f.ran.len(), 1);
}

#[test]
fn wire_binds_the_default_handler_name() {
    let mut f = Fake::with_button();
    let w = wire_event(&mut f, &json!({ "id": "Button1", "event": "clicked" })).expect("bound");
    assert_eq!(
        w.handler,
        crawrad_ir::default_handler_name("Button1", "clicked")
    );
    assert_eq!(f.names(), ["event.bind"]);
    assert_eq!(f.ran[0].1["handler"], json!(w.handler));
}

#[test]
fn add_passes_the_geometry_then_renames_and_sets() {
    let mut f = Fake::with_button();
    let args = json!({ "class": "Button", "parent": "form_main", "x": 8, "name": "Ok",
        "properties": { "caption": "OK" } });
    let a = add_component(&mut f, &args);
    assert_eq!(a.1, "applied");
    assert_eq!(
        f.names(),
        [
            "component.add",
            "component.rename",
            "component.set_property"
        ]
    );
    assert_eq!(
        f.ran[0].1,
        json!({ "class": "Button", "parent": "form_main", "x": 8 })
    );
    let data = a.0.data.expect("the answer");
    assert_eq!(
        (data["id"].clone(), data["name"].clone()),
        (json!("Button2"), json!("Ok"))
    );
    let a = add_component(&mut f, &json!({ "class": "Button", "parent": "Nope" }));
    assert_eq!(code(&a), json!("parent-not-found"));
}

#[test]
fn select_finds_component_and_formats_selection() {
    let f = Fake::with_button();
    let doc = f.doc.as_ref().unwrap();

    // Unknown component refuses
    let missing = select(Some(doc), "MissingBtn").unwrap_err();
    assert_eq!(missing.0.data.unwrap()["code"], json!("unknown-component"));

    // No form open refuses
    let no_form = select(None, "Button1").unwrap_err();
    assert_eq!(no_form.0.data.unwrap()["code"], json!("no-form"));

    // Known component resolves by id or name
    let found = select(Some(doc), "Button1").unwrap();
    assert_eq!(found, "Button1");

    let (res, outcome) = selected(doc, &found);
    assert_eq!(outcome, "applied");
    assert_eq!(res.data.unwrap()["selection"], json!(["Button1"]));
}

#[test]
fn designer_read_tools_return_parseable_json_content_with_documented_fields() {
    let mut d = Document::new("form_main", "Form");
    let mut b = Node::new("button1", "Button");
    b.set_rect(Rect::new(10.0, 20.0, 96.0, 32.0));
    b.props
        .insert("text".into(), crawrad_ir::Value::Str("Click".into()));
    d.add_child("form_main", b).expect("button child");
    let mut doc = crawrad_doc::Doc::new(d);
    doc.select_one("button1");

    // designer.list_components
    let (list_res, outcome) = list_components(Some(&doc));
    assert_eq!(outcome, "applied");
    let list_payload = content_json(&list_res);
    assert_eq!(list_payload["count"], json!(1));
    let comp = &list_payload["components"][0];
    assert_eq!(comp["id"], json!("button1"));
    assert_eq!(comp["name"], json!("button1"));
    assert_eq!(comp["class"], json!("Button"));
    assert_eq!(comp["parent"], json!("form_main"));
    assert_eq!(
        comp["rect"],
        json!({ "x": 10.0, "y": 20.0, "w": 96.0, "h": 32.0 })
    );

    // designer.get_selection
    let (sel_res, outcome) = get_selection(Some(&doc));
    assert_eq!(outcome, "applied");
    let sel_payload = content_json(&sel_res);
    assert_eq!(sel_payload["count"], json!(1));
    assert_eq!(sel_payload["selection_ids"], json!(["button1"]));
    assert_eq!(
        sel_payload["selected_components"][0]["id"],
        json!("button1")
    );

    // designer.get_component_properties
    let (props_res, outcome) = get_component_properties(Some(&doc), &json!({ "id": "button1" }));
    assert_eq!(outcome, "applied");
    let props_payload = content_json(&props_res);
    assert_eq!(props_payload["id"], json!("button1"));
    assert_eq!(props_payload["class"], json!("Button"));
    assert_eq!(props_payload["properties"]["text"]["v"], json!("Click"));
    assert_eq!(props_payload["rect"]["w"], json!(96.0));
    assert!(props_payload["events"].is_object());

    // designer.select
    let (select_res, outcome) = selected(&doc, "button1");
    assert_eq!(outcome, "applied");
    let select_payload = content_json(&select_res);
    assert_eq!(select_payload["id"], json!("button1"));
    assert_eq!(select_payload["name"], json!("button1"));
    assert_eq!(select_payload["selection"], json!(["button1"]));

    // Write tool designer.add_component keeps prose in content[0]
    let mut f = Fake::with_button();
    let (added, _) = add_component(&mut f, &json!({ "class": "Button" }));
    assert_eq!(
        added.content[0],
        ToolContent::Text {
            text: "Added Button component 'Button2' (rev 0).".to_string()
        }
    );
    // The name asked for is the one the caller uses from here on
    let mut f = Fake::with_button();
    let (named, _) = add_component(&mut f, &json!({ "class": "Button", "name": "btn_save" }));
    let ToolContent::Text { text } = &named.content[0] else {
        panic!("text");
    };
    assert!(
        text.starts_with("Added Button component 'btn_save' (id '"),
        "{text}"
    );
}

/// **An add is one step or none (#373).** A key the class lacks is refused
/// before anything runs, naming the keys it has.
#[test]
fn add_with_an_unknown_key_adds_nothing_and_names_the_keys() {
    let mut f = Fake::with_button();
    let args = json!({ "class": "Button", "properties": { "text": "OK" } });
    let a = add_component(&mut f, &args);
    assert_eq!(code(&a), json!("property-refused"));
    assert!(f.ran.is_empty(), "ran {:?}", f.names());
    let said = format!("{:?}", a.0.content);
    assert!(
        said.contains("caption") && said.contains("Nothing was added"),
        "{said}"
    );
}

/// **A step that fails after the add takes the component back (#373).**
#[test]
fn add_whose_property_is_refused_takes_the_component_back() {
    let mut f = Fake::with_button();
    f.fails = Some("component.set_property");
    let args = json!({ "class": "Button", "name": "btn_ok", "properties": { "caption": 5 } });
    let a = add_component(&mut f, &args);
    assert_eq!(code(&a), json!("set-property-error"));
    let names = f.names();
    assert_eq!(
        names,
        [
            "component.add",
            "component.rename",
            "component.set_property",
            "edit.delete"
        ]
    );
    let selected = f.doc.as_ref().map(|d| d.selection().to_vec());
    assert_eq!(
        selected,
        Some(vec!["Button2".to_string()]),
        "the added one is what goes"
    );
    assert!(format!("{:?}", a.0.content).contains("taken back"));
}
