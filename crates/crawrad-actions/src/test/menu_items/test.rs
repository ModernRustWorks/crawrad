use super::*;
use crate::by_id;
use crate::items_editor::{self, ItemEdit, ItemsCommand};
use crawrad_designer::clipboard::Clipboard;
use crawrad_doc::Doc;
use crawrad_ir::Node;

/// A form with a menu (File > Open, Exit), another empty, an action and a button.
fn form() -> Doc {
    let mut doc = Document::new("form_main", "Form");
    let mut add = |parent: &str, id: &str, class: &str, props: &[(&str, Value)]| {
        let mut node = Node::new(id, class);
        for (key, value) in props {
            node.props.insert((*key).into(), value.clone());
        }
        doc.add_child(parent, node).expect("the parent exists");
    };
    let text = |s: &str| ("text", Value::Str(s.into()));
    add("form_main", "main_menu1", "MainMenu", &[]);
    add("form_main", "popup_menu1", "PopupMenu", &[]);
    add("form_main", "button1", "Button", &[]);
    add("form_main", "action_list1", "ActionList", &[]);
    let name = ("name", Value::Str("act_open".into()));
    add("action_list1", "action1", "Action", &[name]);
    add("main_menu1", "menu_item1", "MenuItem", &[text("&File")]);
    let keys = ("shortcut", Value::Shortcut(Shortcut::from("Ctrl+O")));
    add(
        "menu_item1",
        "menu_item2",
        "MenuItem",
        &[text("Open"), keys],
    );
    add("menu_item1", "menu_item3", "MenuItem", &[text("Exit")]);
    Doc::new(doc)
}

fn editor(doc: &Doc, menu: &str) -> ItemsEditorState {
    ItemsEditorState::from_menu(menu, doc.ir(), &Registry::builtin()).expect("a menu")
}

/// Runs the action as the IDE and the MCP do.
fn apply(doc: &mut Doc, args: Args) -> Result<(), String> {
    let registry = Registry::builtin();
    let clipboard = Clipboard::default();
    let mut c = crate::tests::ctx(doc, &registry, &clipboard);
    c.args = args;
    let effect = (by_id(ACTION_SET_ITEMS).expect("in the catalogue").execute)(&c);
    if effect.refused {
        return Err(effect.status.unwrap_or_default());
    }
    if let Some(tx) = effect.transaction {
        doc.apply(tx).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn tree(doc: &Doc, owner: &str) -> Vec<String> {
    items_editor::rows(&load(doc.ir(), owner))
        .iter()
        .map(|r| format!("{}{}", "  ".repeat(r.level), r.text))
        .collect()
}

#[test]
fn only_a_menu_opens_as_a_tree_of_components() {
    let registry = Registry::builtin();
    for (class, menu) in [
        ("MainMenu", true),
        ("PopupMenu", true),
        ("MenuItem", false),
        ("Grid", false),
        ("TreeView", false),
        ("Button", false),
    ] {
        assert_eq!(is_menu(&registry, class), menu, "{class}");
    }
}

#[test]
fn an_empty_menu_is_filled_from_scratch() {
    let mut doc = form();
    let mut state = editor(&doc, "popup_menu1");
    assert_eq!(state.selected, None);
    assert!(items_editor::note_of(&state).0.contains("New Item"));
    for (command, text) in [
        (ItemsCommand::NewItem, "Save &As..."),
        (ItemsCommand::Separator, "-"),
        (ItemsCommand::NewItem, "Configuração"),
        (ItemsCommand::NewSubItem, "Idioma"),
    ] {
        items_editor::run(&mut state, command);
        items_editor::edit_selected(&mut state, ItemEdit::Text(text.into()));
    }
    apply(&mut doc, set_items_args(&state)).unwrap();
    assert_eq!(
        tree(&doc, "popup_menu1"),
        ["Save &As...", "-", "Configuração", "  Idioma"]
    );
    let names: Vec<&str> = [&[0][..], &[1], &[2], &[2, 0]]
        .iter()
        .map(|path| {
            let id = id_at(doc.ir(), "popup_menu1", path).expect("written");
            doc.ir().node(&id).expect("there").name()
        })
        .collect();
    assert_eq!(
        names,
        [
            "mni_save_as",
            "mni_separator",
            "mni_configuracao",
            "mni_idioma"
        ]
    );
    // one step undoes the whole edit
    doc.undo().unwrap();
    assert!(tree(&doc, "popup_menu1").is_empty());
}

#[test]
fn what_was_there_keeps_its_component_through_a_move_and_a_removal() {
    let mut doc = form();
    let mut state = editor(&doc, "main_menu1");
    state.selected = Some(vec![0, 1]);
    items_editor::run(&mut state, ItemsCommand::MoveUp);
    items_editor::run(&mut state, ItemsCommand::NewItem);
    apply(&mut doc, set_items_args(&state)).unwrap();
    assert_eq!(tree(&doc, "main_menu1").len(), 4);
    let file = doc.ir().node("menu_item1").unwrap().children.clone();
    assert_eq!(
        (file[0].as_str(), file[2].as_str()),
        ("menu_item3", "menu_item2")
    );

    let mut state = editor(&doc, "main_menu1");
    state.selected = Some(vec![0]);
    items_editor::run(&mut state, ItemsCommand::Delete);
    apply(&mut doc, set_items_args(&state)).unwrap();
    assert!(tree(&doc, "main_menu1").is_empty());
    assert!(doc.ir().node("menu_item2").is_none());
    doc.undo().unwrap();
    assert_eq!(tree(&doc, "main_menu1").len(), 4);
}

#[test]
fn an_action_is_optional_and_may_come_by_its_name() {
    let mut doc = form();
    let mut state = editor(&doc, "main_menu1");
    state.selected = Some(vec![0, 0]);
    let (choices, at) = items_editor::action_choices(&state);
    assert_eq!((choices.len(), choices[1].as_str(), at), (2, "act_open", 0));
    items_editor::edit_selected(&mut state, ItemEdit::Action(1));
    apply(&mut doc, set_items_args(&state)).unwrap();
    let linked = |doc: &Doc| {
        doc.ir()
            .node("menu_item2")
            .unwrap()
            .props
            .get("action")
            .cloned()
    };
    assert_eq!(linked(&doc), Some(Value::Ref("action1".into())));
    // back to none
    items_editor::edit_selected(&mut state, ItemEdit::Action(0));
    apply(&mut doc, set_items_args(&state)).unwrap();
    assert_eq!(linked(&doc), Some(Value::Ref(String::new())));

    let item = BTreeMap::from([
        ("text".to_string(), Value::Str("Open".into())),
        ("action".to_string(), Value::Str("act_open".into())),
    ]);
    let args = |item: BTreeMap<String, Value>| {
        Args::text("node", "popup_menu1").and("items", Value::List(vec![Value::Map(item)]))
    };
    apply(&mut doc, args(item.clone())).unwrap();
    assert_eq!(load(doc.ir(), "popup_menu1")[0].menu.action, "action1");

    let mut wrong = item;
    wrong.insert("action".into(), Value::Str("act_nothing".into()));
    let why = apply(&mut doc, args(wrong)).unwrap_err();
    assert!(why.contains("act_nothing"), "{why}");
}

#[test]
fn writing_what_is_already_there_changes_nothing() {
    let mut doc = form();
    let before = doc.revision();
    let args = set_items_args(&editor(&doc, "main_menu1"));
    apply(&mut doc, args).unwrap();
    assert_eq!(doc.revision(), before);
}

#[test]
fn a_wrong_call_is_refused_and_writes_nothing() {
    let mut doc = form();
    let before = doc.revision();
    let mut state = editor(&doc, "main_menu1");
    items_editor::edit_selected(&mut state, ItemEdit::Shortcut("Ctrl+Nothing".into()));
    assert!(
        !items_editor::note_of(&state).1,
        "the dialog lets it through"
    );
    let why = apply(&mut doc, set_items_args(&state)).unwrap_err();
    assert!(why.contains("Ctrl+Nothing"), "{why}");
    let button = Args::text("node", "button1").and("items", Value::List(Vec::new()));
    assert!(apply(&mut doc, button).unwrap_err().contains("Button"));
    // an item of another menu
    let mut other = set_items_args(&editor(&doc, "main_menu1"));
    other = other.and("node", Value::Str("popup_menu1".into()));
    assert!(apply(&mut doc, other).is_err());
    assert_eq!(doc.revision(), before);
}
