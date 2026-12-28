//! Agent-facing `flow.*` MCP operations backed by [`FlowDoc`].

use std::path::Path;

use crawrad_flow_view::{FieldEdit, FlowEdit};
use crawrad_game::{
    Trigger, add_entity, add_scene, add_transition, move_scene, order_entity, remove_entity,
    remove_scene, remove_transition, rename_scene, scene_file, set_entity, set_start, set_trigger,
    unwire_event, wire_event,
};
use crawrad_note::note;
use serde_json::Value;

use crate::flow_doc::{FlowDoc, NO_FLOW_OPEN};
use crate::flow_piece;

/// What one `flow.*` tool answers: the flow as `view.get_flow` shows it, or the refusal.
pub type Answer = Result<Value, String>;

const TRIGGER_HELP: &str =
    r#"invalid `trigger` — pass {"Key":"Space"}, {"Timer":2.5}, or {"Condition":"handler_name"}"#;

/// Runs one `flow.*` MCP tool on `doc`; `None` for any other tool.
///
/// # Errors
/// Returns an error if no `.crawflow` is open, an argument is missing or invalid, or the edit fails.
#[note("flow-tool-run")]
pub fn run(doc: Option<&mut FlowDoc>, name: &str, args: &Value) -> Option<Answer> {
    if !name.starts_with("flow.") {
        return None;
    }
    let Some(doc) = doc else {
        return Some(Err(NO_FLOW_OPEN.to_string()));
    };
    Some(dispatch(doc, name, args))
}

fn dispatch(doc: &mut FlowDoc, name: &str, args: &Value) -> Result<Value, String> {
    let mut note: Option<String> = None;
    match name {
        "flow.add_scene" => {
            let scene_name = opt_str(args, "name")?;
            let added = doc.change(|flow| add_scene(flow, scene_name))?;
            doc.selected = doc.flow.scenes.iter().position(|s| s.name == added);
        }
        "flow.rename_scene" => {
            let old = req_str(args, "scene")?;
            let new_name = req_str(args, "name")?;
            let was_selected = doc
                .selected
                .and_then(|i| doc.flow.scenes.get(i))
                .is_some_and(|s| s.name == old);
            let old_rel = scene_file(old);
            let old_exists = doc
                .path
                .parent()
                .unwrap_or_else(|| Path::new(""))
                .join(&old_rel)
                .exists();
            doc.change(|flow| rename_scene(flow, old, new_name))?;
            if was_selected {
                doc.selected = doc.flow.scenes.iter().position(|s| s.name == new_name);
            }
            if old_exists {
                let new_rel = scene_file(new_name);
                note = Some(format!(
                    "{old_rel} is kept; Generate creates {new_rel} — move your handler bodies across"
                ));
            }
        }
        "flow.remove_scene" => {
            let scene = req_str(args, "scene")?;
            doc.change(|flow| remove_scene(flow, scene))?;
        }
        "flow.set_start" => {
            let scene = req_str(args, "scene")?;
            doc.change(|flow| set_start(flow, scene))?;
        }
        "flow.add_transition" => {
            let from = req_str(args, "from")?;
            let to = req_str(args, "to")?;
            let trigger = parse_trigger_arg(args)?;
            doc.change(|flow| add_transition(flow, from, to, trigger))?;
        }
        "flow.set_trigger" => {
            let idx = req_usize(args, "index")?;
            let trigger = parse_trigger_arg(args)?;
            doc.change(|flow| set_trigger(flow, idx, trigger))?;
        }
        "flow.wire_event" => {
            let scene = req_str(args, "scene")?;
            let event = req_str(args, "event")?;
            let at = doc.flow.scenes.iter().position(|s| s.name == scene);
            // An unknown scene is refused by `wire_event` with the list of scenes.
            let Some(at) = at else {
                return doc.change(|flow| wire_event(flow, scene, event).map(|_| Value::Null));
            };
            let opened = doc.edit(FlowEdit::Wire(at, event.to_string()))?;
            let (file, handler) = opened.ok_or("the event was not wired")?;
            let file = file.display().to_string();
            return Ok(serde_json::json!({ "handler": handler, "file": file }));
        }
        "flow.unwire_event" => {
            let scene = req_str(args, "scene")?;
            let event = req_str(args, "event")?;
            doc.change(|flow| unwire_event(flow, scene, event))?;
        }
        "flow.remove_transition" => {
            let idx = req_usize(args, "index")?;
            doc.change(|flow| remove_transition(flow, idx))?;
        }
        "flow.move_scene" => {
            let scene = req_str(args, "scene")?;
            let x = req_f64(args, "x")?;
            let y = req_f64(args, "y")?;
            doc.change(|flow| move_scene(flow, scene, x, y))?;
        }
        "flow.add_entity" => {
            let scene = req_str(args, "scene")?;
            let mut piece = flow_piece::with(flow_piece::of_kind(req_str(args, "kind")?)?, args)?;
            piece.name = opt_str(args, "name")?.unwrap_or_default().to_string();
            let name = doc.change(|flow| add_entity(flow, scene, piece))?;
            note = Some(format!("`{name}` is in `{scene}`"));
        }
        "flow.set_entity" => {
            let scene = req_str(args, "scene")?;
            let name = req_str(args, "name")?;
            let new_name = opt_str(args, "new_name")?.unwrap_or(name);
            let place = args.get("place").map(|_| req_usize(args, "place"));
            let place = place.transpose()?;
            doc.change(|flow| {
                let old = flow.scenes.iter().find(|s| s.name == scene);
                let old = old.and_then(|s| s.entities.iter().find(|e| e.name == name));
                let Some(old) = old.cloned() else {
                    // The refusal lists the scenes, or the pieces of this one.
                    return remove_entity(flow, scene, name);
                };
                let mut piece = flow_piece::with(old, args)?;
                piece.name = new_name.to_string();
                set_entity(flow, scene, name, piece)?;
                place.map_or(Ok(()), |at| order_entity(flow, scene, new_name, at))
            })?;
        }
        "flow.remove_entity" => {
            let scene = req_str(args, "scene")?;
            let name = req_str(args, "name")?;
            doc.change(|flow| remove_entity(flow, scene, name))?;
        }
        "flow.open_scene" => {
            let edit = match opt_str(args, "scene")? {
                Some(name) => {
                    let at = doc.flow.scenes.iter().position(|s| s.name == name);
                    FlowEdit::OpenField(at.ok_or_else(|| format!("no scene named `{name}`"))?)
                }
                None if doc.field_is_open() => FlowEdit::Field(FieldEdit::Close),
                None => return Ok(doc.describe()),
            };
            doc.edit(edit)?;
        }
        "flow.undo" => {
            doc.undo()?;
        }
        "flow.redo" => {
            doc.redo()?;
        }
        _ => return Err(format!("unknown flow tool: '{name}'")),
    }
    let mut out = doc.describe();
    if let Some(n) = note {
        out["note"] = Value::String(n);
    }
    Ok(out)
}

fn parse_trigger_arg(args: &Value) -> Result<Trigger, String> {
    let trigger_val = args
        .get("trigger")
        .ok_or_else(|| format!("`trigger` is required — {TRIGGER_HELP}"))?;
    serde_json::from_value(trigger_val.clone()).map_err(|_| TRIGGER_HELP.to_string())
}

fn req_str<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("`{key}` is required and must be a string"))
}

fn opt_str<'a>(args: &'a Value, key: &str) -> Result<Option<&'a str>, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_str()
            .map(Some)
            .ok_or_else(|| format!("`{key}` must be a string")),
    }
}

fn req_f64(args: &Value, key: &str) -> Result<f64, String> {
    args.get(key)
        .and_then(Value::as_f64)
        .ok_or_else(|| format!("`{key}` is required and must be a number"))
}

fn req_usize(args: &Value, key: &str) -> Result<usize, String> {
    args.get(key)
        .and_then(Value::as_u64)
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| format!("`{key}` is required and must be a non-negative integer"))
}

#[cfg(test)]
#[path = "test/flow_tool/test.rs"]
mod tests;
