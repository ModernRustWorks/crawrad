//! The items of a `MainMenu` or a `PopupMenu`, edited as one tree.
//!
//! They are CHILDREN in the document, not a property, and they nest: a `MenuItem`
//! holds `MenuItem`s. The Items Editor shows them like the nodes of a `TreeView`
//! and hands the whole tree back to one action, so what was edited is one undo step.

use std::collections::{BTreeMap, BTreeSet};

use crate::items_editor::{EditItem, ItemsEditorState};
use crate::{Action, Args, Context, Effect, Need, Param, ParamKind, Place, ViewAffinity};
use crawrad_doc::{Command, Transaction};
use crawrad_ir::{Document, NodeId, Rect, Shortcut, Value};
use crawrad_registry::Registry;

/// The action that writes the whole tree of a menu.
pub const ACTION_SET_ITEMS: &str = "menu.set_items";
/// The caption that draws a line instead of an item.
pub const SEPARATOR: &str = "-";
const CLICK: &str = "on_click";

/// What a menu item has beyond an item of a list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MenuFields {
    /// The component it is in the document; `None` for one not written yet.
    pub id: Option<NodeId>,
    /// As typed: `Ctrl+O`.
    pub shortcut: String,
    /// The id of the linked `Action`, or empty.
    pub action: NodeId,
    /// The handler of its `OnClick`, or empty.
    pub handler: String,
}

impl MenuFields {
    /// What the button that goes to the code of its click says.
    pub fn click_caption(&self) -> &str {
        match self.handler.as_str() {
            "" => "Write code\u{2026}",
            handler => handler,
        }
    }
}

/// Whether components of `class` own a tree of items: the `MainMenu` and the
/// `PopupMenu`, and not the `MenuItem` itself.
pub fn is_menu(registry: &Registry, class: &str) -> bool {
    let item = registry.get(class).and_then(|d| d.item_class());
    item.is_some_and(|item| {
        item != class && registry.get(item).and_then(|d| d.item_class()) == Some(item)
    })
}

/// The items of the menu `owner`, as the editor shows them.
pub fn load(doc: &Document, owner: &str) -> Vec<EditItem> {
    let children = doc.node(owner).map(|n| n.children.as_slice());
    let nodes = children.unwrap_or_default().iter();
    nodes
        .filter_map(|id| {
            let node = doc.node(id)?;
            let text = |key: &str| match node.props.get(key) {
                Some(Value::Str(s) | Value::Ref(s)) => s.clone(),
                Some(Value::Shortcut(s)) => s.to_string(),
                _ => String::new(),
            };
            Some(EditItem {
                text: text("text"),
                children: load(doc, id),
                menu: MenuFields {
                    id: Some(id.clone()),
                    shortcut: text("shortcut"),
                    action: text("action"),
                    handler: node.events.get(CLICK).cloned().unwrap_or_default(),
                },
                ..EditItem::default()
            })
        })
        .collect()
}

/// The `Action`s of the form an item can be linked to, as `(id, name)`.
pub fn actions(doc: &Document, registry: &Registry) -> Vec<(NodeId, String)> {
    let answers = |class: &str| registry.get(class).is_some_and(|d| d.answers_to("Action"));
    let nodes = doc.nodes.values().filter(|n| answers(&n.class));
    nodes
        .map(|n| (n.id.clone(), n.name().to_string()))
        .collect()
}

/// The call that writes what the editor holds.
pub fn set_items_args(state: &ItemsEditorState) -> Args {
    Args::text("node", state.node_id.clone()).and("items", to_value(&state.items))
}

fn to_value(items: &[EditItem]) -> Value {
    let one = |item: &EditItem| {
        let text = |s: &str| Value::Str(s.to_string());
        let mut map = BTreeMap::from([
            ("text".to_string(), text(&item.text)),
            ("shortcut".to_string(), text(&item.menu.shortcut)),
            ("action".to_string(), text(&item.menu.action)),
            ("items".to_string(), to_value(&item.children)),
        ]);
        if let Some(id) = &item.menu.id {
            map.insert("id".to_string(), text(id));
        }
        Value::Map(map)
    };
    Value::List(items.iter().map(one).collect())
}

/// The first shortcut nobody could press, among `items` and those inside them.
pub(crate) fn wrong_shortcut(items: &[EditItem]) -> Option<&str> {
    items.iter().find_map(|item| {
        let keys = item.menu.shortcut.trim();
        let wrong = !keys.is_empty() && keys.parse::<Shortcut>().is_err();
        wrong
            .then_some(keys)
            .or_else(|| wrong_shortcut(&item.children))
    })
}

pub(crate) fn not_a_shortcut(keys: &str) -> String {
    format!("`{keys}` is not a shortcut; write it like Ctrl+Shift+S")
}

/// The component at `path` of the menu `owner`, once it is written.
pub fn id_at(doc: &Document, owner: &str, path: &[usize]) -> Option<NodeId> {
    let mut at = owner.to_string();
    for step in path {
        at = doc.node(&at)?.children.get(*step)?.clone();
    }
    (!path.is_empty()).then_some(at)
}

/// The name an item gets from its caption: `mni_save_as` for `Save &As...`.
pub fn item_name(text: &str, taken: impl Fn(&str) -> bool) -> String {
    let mut words = String::new();
    for c in text.chars().filter(|c| *c != '&') {
        match plain(c) {
            Some(c) => words.push(c),
            None if !words.is_empty() && !words.ends_with('_') => words.push('_'),
            None => {}
        }
    }
    let base = match (text, words.trim_end_matches('_')) {
        (SEPARATOR, _) => "mni_separator".to_string(),
        (_, "") => "mni_item".to_string(),
        (_, words) => format!("mni_{words}"),
    };
    if !taken(&base) {
        return base;
    }
    (2..)
        .map(|n| format!("{base}_{n}"))
        .find(|name| !taken(name))
        .unwrap_or(base)
}

/// The letter without its accent, in lower case; `None` for what no name can hold.
fn plain(c: char) -> Option<char> {
    let c = c.to_lowercase().next()?;
    Some(match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        c if c.is_ascii_alphanumeric() => c,
        _ => return None,
    })
}

/// An item as the action receives it.
struct Wanted {
    id: Option<NodeId>,
    props: Vec<(&'static str, Value)>,
    items: Vec<Wanted>,
}

fn read(value: &Value) -> Result<Vec<Wanted>, String> {
    let Value::List(list) = value else {
        return Err("`items` is a list of {text, shortcut, action, items}".into());
    };
    list.iter()
        .map(|item| {
            let Value::Map(map) = item else {
                return Err("each item is {text, shortcut, action, items}".to_string());
            };
            let text = |key: &str| match map.get(key) {
                Some(Value::Str(s) | Value::Ref(s)) => Some(s.trim().to_string()),
                _ => None,
            };
            let mut props = Vec::new();
            if let Some(caption) = text("text") {
                props.push(("text", Value::Str(caption)));
            }
            if let Some(keys) = text("shortcut") {
                let parsed: Result<Shortcut, ()> = match keys.as_str() {
                    "" => Ok(Shortcut::NONE),
                    keys => keys.parse(),
                };
                let shortcut = parsed.map_err(|()| not_a_shortcut(&keys))?;
                props.push(("shortcut", Value::Shortcut(shortcut)));
            }
            if let Some(action) = text("action") {
                props.push(("action", Value::Ref(action)));
            }
            Ok(Wanted {
                id: text("id"),
                props,
                items: map.get("items").map_or(Ok(Vec::new()), read)?,
            })
        })
        .collect()
}

/// Writes a tree over the one in the document, one command at a time.
struct Writer<'c, 'd> {
    c: &'c Context<'d>,
    ir: &'c Document,
    tx: Transaction,
    kept: BTreeSet<NodeId>,
    ids: BTreeSet<NodeId>,
    names: BTreeSet<String>,
}

impl Writer<'_, '_> {
    /// The items that stay are where they were: each is a child of the same owner.
    fn keep(&mut self, owner: &str, wanted: &[Wanted]) -> Result<(), String> {
        let children = self.ir.node(owner).map(|n| n.children.as_slice());
        let children = children.unwrap_or_default();
        for item in wanted {
            match &item.id {
                Some(id) if !children.contains(id) => {
                    return Err(format!("`{id}` is not an item of `{owner}`"));
                }
                Some(id) if !self.kept.insert(id.clone()) => {
                    return Err(format!("`{id}` is there twice"));
                }
                Some(id) => self.keep(id, &item.items)?,
                None if has_id(&item.items) => {
                    return Err("a new item cannot take in one that exists".into());
                }
                None => {}
            }
        }
        Ok(())
    }

    fn write(&mut self, owner: &str, wanted: Vec<Wanted>) -> Result<(), String> {
        let children = self.ir.node(owner).map(|n| n.children.clone());
        let mut order: Vec<NodeId> = children.unwrap_or_default();
        order.retain(|id| self.kept.contains(id));
        for (index, mut item) in wanted.into_iter().enumerate() {
            for (key, value) in &mut item.props {
                self.resolve(key, value)?;
            }
            let id = match item.id {
                Some(id) => {
                    if let Some(from) = order.iter().position(|o| *o == id).filter(|p| *p != index)
                    {
                        let moved = order.remove(from);
                        order.insert(index, moved);
                        self.tx.push(Command::Reorder {
                            parent: owner.to_string(),
                            from,
                            to: index,
                        });
                    }
                    self.set(&id, item.props);
                    id
                }
                None => {
                    let id = self.add(owner, index, item.props)?;
                    order.insert(index, id.clone());
                    id
                }
            };
            self.write(&id, item.items)?;
        }
        Ok(())
    }

    /// An action may come by its name; the document keeps its id.
    fn resolve(&self, key: &str, value: &mut Value) -> Result<(), String> {
        let ("action", Value::Ref(wanted)) = (key, value) else {
            return Ok(());
        };
        if wanted.is_empty() {
            return Ok(());
        }
        let known = actions(self.ir, self.c.registry);
        let found = known
            .iter()
            .find(|(id, name)| id == wanted || name == wanted);
        let (id, _) = found.ok_or_else(|| format!("no action called `{wanted}` on this form"))?;
        wanted.clone_from(id);
        Ok(())
    }

    fn set(&mut self, id: &str, props: Vec<(&'static str, Value)>) {
        let Some(node) = self.ir.node(id) else { return };
        for (key, value) in props {
            let same = match (node.props.get(key), &value) {
                (Some(now), value) if now == value => true,
                // a form saved long ago may hold the keys as text
                (Some(Value::Str(now)), Value::Shortcut(keys)) => {
                    Shortcut::from(now.as_str()) == *keys
                }
                (None, Value::Shortcut(keys)) => keys.is_none(),
                (None, Value::Ref(id)) => id.is_empty(),
                _ => false,
            };
            if !same {
                self.tx.push(Command::SetProp {
                    node: id.to_string(),
                    key: key.to_string(),
                    value: Some(value),
                });
            }
        }
    }

    fn add(
        &mut self,
        owner: &str,
        index: usize,
        props: Vec<(&'static str, Value)>,
    ) -> Result<NodeId, String> {
        let registry = self.c.registry;
        let class = self.ir.node(owner).and_then(|n| registry.get(&n.class));
        let class = class.and_then(|d| d.item_class()).unwrap_or("MenuItem");
        let id = registry.suggest_id(class, |i| self.ids.contains(i) || self.names.contains(i));
        let (w, h) = crawrad_registry::ICON_SIZE;
        let node = registry.instantiate(class, id.clone(), Rect::new(0.0, 0.0, w, h));
        let mut node = node.ok_or_else(|| format!("unknown class: {class}"))?;
        for (key, value) in props {
            node.props.insert(key.to_string(), value);
        }
        let caption = match node.props.get("text") {
            Some(Value::Str(caption)) => caption.clone(),
            _ => String::new(),
        };
        let name = item_name(&caption, |n| self.names.contains(n) || self.ids.contains(n));
        node.props.insert("name".into(), Value::Str(name.clone()));
        self.names.insert(name);
        self.ids.insert(id.clone());
        self.tx.push(Command::AddNode {
            parent: owner.to_string(),
            node,
            index,
        });
        Ok(id)
    }
}

fn has_id(items: &[Wanted]) -> bool {
    items.iter().any(|i| i.id.is_some() || has_id(&i.items))
}

fn set_items(c: &Context, owner: &str, wanted: Vec<Wanted>) -> Result<Transaction, String> {
    let ir = c.ir().ok_or("no form open")?;
    let node = ir
        .node(owner)
        .ok_or_else(|| format!("no such component: `{owner}`"))?;
    if !is_menu(c.registry, &node.class) {
        return Err(format!("{} has no menu items", node.class));
    }
    let mut writer = Writer {
        c,
        ir,
        tx: Transaction::new("Edit menu", c.author.clone()),
        kept: BTreeSet::new(),
        ids: ir.nodes.keys().cloned().collect(),
        names: ir.nodes.values().map(|n| n.name().to_string()).collect(),
    };
    writer.keep(owner, &wanted)?;
    let gone: Vec<NodeId> = ir
        .subtree(owner)
        .into_iter()
        .filter(|id| id != owner && !writer.kept.contains(id))
        .collect();
    if let Some(doc) = c.doc
        && let Some(id) = gone.iter().find(|id| doc.is_inherited(id))
    {
        return Err(format!("`{id}` comes from the base form: remove it there"));
    }
    for command in crate::removal_of(ir, &gone) {
        writer.tx.push(command);
    }
    writer.write(owner, wanted)?;
    Ok(writer.tx)
}

/// The catalogue entry of the whole tree.
pub(crate) fn set_items_action() -> Action {
    Action {
        id: ACTION_SET_ITEMS,
        label: "Set menu items",
        hint: "Write the whole item tree of a MainMenu or a PopupMenu, in a single undo step",
        group: "Component",
        place: Place::TOP,
        shortcut: None,
        params: &[
            Param {
                name: "node",
                kind: ParamKind::ComponentId,
                description: "the MainMenu or PopupMenu",
                list: false,
                required: true,
                domain: None,
            },
            Param {
                name: "items",
                kind: ParamKind::Any,
                description: "every item in order: [{id, text, shortcut, action, items}]. `id` keeps an item that exists; one left out is removed. Text `-` is a separator, `action` is optional",
                list: false,
                required: true,
                domain: None,
            },
        ],
        view: ViewAffinity::Design,
        enabled: Need::Form.only(),
        execute: |c| {
            let Some(owner) = c.args.as_text("node") else {
                return Effect::refuse("refused: `node` is required, the menu to fill");
            };
            let items = c.args.value("items").unwrap_or(&Value::Null);
            match read(items).and_then(|wanted| set_items(c, owner, wanted)) {
                Ok(tx) if tx.commands.is_empty() => Effect::none(),
                Ok(tx) => Effect::tx(tx),
                Err(why) => Effect::refuse(format!("refused: {why}")),
            }
        },
    }
}

#[cfg(test)]
#[path = "test/menu_items/test.rs"]
mod tests;
