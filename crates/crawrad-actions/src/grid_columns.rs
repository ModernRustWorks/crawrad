//! "Add all fields" of a grid's columns editor.
//!
//! One `GridColumn` per field of the grid's table, with the defaults the
//! field's type asks for: numbers line up on the right, a whole number is
//! narrow, a real number gets the thousands mask. Fields that already have a
//! column are left alone, so pressing it again adds only what is new.

use crate::{Action, Context, Effect, Need, Param, ParamKind, Place, ViewAffinity};
use crawrad_doc::{Command, Transaction};
use crawrad_ir::field::{ColumnLook, FIELD_CLASS, FieldDisplay, FieldType};
use crawrad_ir::grid_columns::{GRID_COLUMN_CLASS, title_from_field};
use crawrad_ir::{Rect, Value};
use crawrad_note::note;

#[note("grid-columns-action-add-all-fields")]
pub const ACTION_ADD_ALL_FIELDS: &str = "collection.add_all_fields";

/// The catalogue entry of "Add all fields".
pub(crate) fn add_all_fields_action() -> Action {
    Action {
        id: ACTION_ADD_ALL_FIELDS,
        label: "Add all fields",
        hint: "Add one column per field of the grid's table",
        group: "Edit",
        place: Place::TOP,
        shortcut: None,
        params: &[
            Param {
                name: "node",
                kind: ParamKind::String,
                description: "the grid whose columns are added",
                list: false,
                required: true,
                domain: None,
            },
            Param {
                name: "fields",
                kind: ParamKind::String,
                description: "the table's field names, in order",
                list: true,
                required: true,
                domain: None,
            },
            Param {
                name: "kinds",
                kind: ParamKind::String,
                description: "each field's type (INTEGER, REAL, TEXT...), same order",
                list: true,
                required: false,
                domain: None,
            },
        ],
        view: ViewAffinity::Design,
        enabled: Need::Form.only(),
        execute: |c| {
            let Some(grid) = c.args.as_text("node") else {
                return Effect::none().with_status("add all fields: `node` is required");
            };
            add_all_fields(
                c,
                grid,
                &c.args.as_texts("fields"),
                &c.args.as_texts("kinds"),
            )
        },
    }
}

#[note("grid-columns-add-all-fields")]
pub fn add_all_fields(c: &Context, grid: &str, fields: &[&str], kinds: &[&str]) -> Effect {
    let Some(ir) = c.ir() else {
        return Effect::none();
    };
    let Some(node) = ir.node(grid) else {
        return Effect::none().with_status(format!("no such component: `{grid}`"));
    };
    // A grid's columns, or a dataset's persistent fields (#126): one item
    // per field either way, and only the grid's carry the look.
    let item_class = match c.registry.get(&node.class).and_then(|d| d.item_class()) {
        Some(class @ (GRID_COLUMN_CLASS | FIELD_CLASS)) => class,
        _ => {
            return Effect::none()
                .with_status(format!("`{}` has no grid columns or fields", node.class));
        }
    };
    if fields.is_empty() {
        return Effect::none().with_status("add all fields: the table has no fields");
    }
    let has_column = |field: &str| {
        node.children
            .iter()
            .filter_map(|id| ir.node(id))
            .any(|n| matches!(n.props.get("field"), Some(Value::Str(f)) if f == field))
    };
    // A grid over a dataset that keeps persistent fields (#126 stage 4): each
    // column starts as its field shows itself, as the classic grid's do.
    let dataset = crawrad_ir::design_rows::grid_binding(ir, node).and_then(|b| b.dataset);
    let display = |field: &str| {
        dataset
            .and_then(|d| FieldDisplay::of_column(ir, d, field))
            .map(|(_, shown)| shown)
    };
    let mut tx = Transaction::new("Add all fields", c.author.clone());
    let mut created: Vec<String> = Vec::new();
    let mut index = node.children.len();
    for (i, field) in fields.iter().enumerate() {
        let shown = (item_class == GRID_COLUMN_CLASS)
            .then(|| display(field))
            .flatten();
        if field.is_empty() || has_column(field) || shown.as_ref().is_some_and(|d| d.hidden) {
            continue;
        }
        // The columns made here are not in the document yet: `created` counts too.
        let id = c.registry.suggest_id(item_class, |n| {
            ir.node(n).is_some() || ir.node_by_name(n).is_some() || created.iter().any(|k| k == n)
        });
        let (w, h) = crawrad_registry::ICON_SIZE;
        let Some(mut col) =
            c.registry
                .instantiate(item_class, id.clone(), Rect::new(0.0, 0.0, w, h))
        else {
            return Effect::none()
                .with_status(format!("add all fields: no {item_class} in the catalogue"));
        };
        col.props
            .insert("field".into(), Value::Str(field.to_string()));
        if item_class == FIELD_CLASS {
            // Our own type: the stored name, or the probe's spelling mapped in.
            let kind = kinds.get(i).copied().unwrap_or_default();
            let field_type =
                FieldType::from_name(kind).or_else(|| FieldType::from_probe_kind(kind));
            let name = field_type.unwrap_or(FieldType::Text).name();
            col.props
                .insert("data_type".into(), Value::Enum(name.into()));
            // The component's name is the member the generated code reads,
            // so it starts as the column's own -- suggested here, once, and
            // the person's to change in the Inspector afterwards.
            let taken = |n: &str| {
                ir.node(n).is_some()
                    || ir.node_by_name(n).is_some()
                    || created.iter().any(|k| k == n)
            };
            if let Some(name) = field_component_name(field, &taken) {
                col.props.insert("name".into(), Value::Str(name));
            }
            tx.push(Command::AddNode {
                parent: grid.to_string(),
                node: col,
                index,
            });
            created.push(id);
            index += 1;
            continue;
        }
        col.props
            .insert("title".into(), Value::Str(title_from_field(field)));
        // `field_type` keeps the probe's own spelling, because it is declared
        // as "Database type of the bound column" and the runtime matches it
        // loosely -- a column can carry `DATE` from a path the probe does not
        // serve. The LOOK, though, is decided once, by `FieldType`.
        if let Some(kind) = kinds.get(i).copied()
            && !kind.is_empty()
        {
            col.props
                .insert("field_type".into(), Value::Str(kind.to_string()));
        }
        let look = kinds
            .get(i)
            .copied()
            .and_then(|k| FieldType::from_name(k).or_else(|| FieldType::from_probe_kind(k)))
            .map_or(ColumnLook::PLAIN, FieldType::column_look);
        if look.right_aligned {
            col.props
                .insert("alignment".into(), Value::Enum("taRightJustify".into()));
        }
        if let Some(w) = look.width {
            col.props.insert("width".into(), Value::Int(w));
        }
        if let Some(format) = look.display_format {
            col.props
                .insert("display_format".into(), Value::Str(format.to_string()));
        }
        if look.check_box {
            col.props
                .insert("renderer".into(), Value::Enum("crCheckBox".into()));
        }
        if let Some(shown) = shown {
            for (key, value) in [
                ("title", shown.label),
                ("display_format", shown.display_format),
                ("edit_mask", shown.edit_mask),
            ] {
                if !value.is_empty() {
                    col.props.insert(key.into(), Value::Str(value));
                }
            }
            if shown.read_only {
                col.props.insert("readonly".into(), Value::Bool(true));
            }
        }
        tx.push(Command::AddNode {
            parent: grid.to_string(),
            node: col,
            index,
        });
        created.push(id);
        index += 1;
    }
    if created.is_empty() {
        return Effect::none().with_status("every field is already there");
    }
    Effect::tx(tx)
}

/// The name *Add all fields* gives the `Field` of `column`: the column when
/// it is already a snake_case name, else the Inspector's own suggestion for
/// it, with `_field` after a name the dataset type uses itself; `None` when
/// that name is taken, and the item keeps its suggested id.
fn field_component_name(column: &str, taken: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut name = match crawrad_ir::is_snake_case_name(column) {
        true => column.to_string(),
        false => crawrad_ir::snake_case_hint(column)?,
    };
    if crawrad_ir::field::RESERVED_FIELD_NAMES.contains(&name.as_str()) {
        name.push_str("_field");
    }
    (crawrad_ir::is_snake_case_name(&name) && !taken(&name)).then_some(name)
}

#[cfg(test)]
#[path = "test/grid_columns/test.rs"]
mod tests;
