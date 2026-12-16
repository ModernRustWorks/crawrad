//! MCP tools for user-installed `cargo-generate` templates (#160).
//!
//! All four tools (`templates.list`, `templates.install`, `templates.remove`,
//! `templates.create`) operate against a template store path via
//! `crawrad_project::installed_templates` and `CargoTemplate`.

use std::collections::BTreeMap;
use std::path::Path;

use crawrad_project::cargo_template::{CargoTemplate, PlaceholderKind};
use crawrad_project::installed_templates::{self, Installed};
use serde_json::{Value, json};

/// The tools this module answers, in the order the catalogue lists them.
pub const TOOLS: [&str; 4] = [
    "templates.list",
    "templates.install",
    "templates.remove",
    "templates.create",
];

/// Runs one `templates.*` tool against `store`.
///
/// Returns `None` when `name` is not one of [`TOOLS`].
pub fn run(store: &Path, name: &str, args: &Value) -> Option<Result<Value, String>> {
    let answer = match name {
        "templates.list" => list(store),
        "templates.install" => install(store, args),
        "templates.remove" => remove(store, args),
        "templates.create" => create(store, args),
        _ => return None,
    };
    Some(answer)
}

fn text<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args[key].as_str().map(str::trim).filter(|s| !s.is_empty())
}

fn questions_json(path: &Path) -> Vec<Value> {
    let Ok(tpl) = CargoTemplate::open(path) else {
        return Vec::new();
    };
    tpl.placeholders()
        .iter()
        .map(|p| {
            let (kind, choices) = match &p.kind {
                PlaceholderKind::Text => ("text", Vec::new()),
                PlaceholderKind::Bool => ("bool", Vec::new()),
                PlaceholderKind::Choice(list) => ("choice", list.clone()),
            };
            json!({
                "name": p.name,
                "prompt": p.prompt,
                "kind": kind,
                "choices": choices,
                "default": p.default,
            })
        })
        .collect()
}

fn entry_json(item: &Installed) -> Value {
    json!({
        "id": item.id,
        "name": item.name,
        "category": item.category,
        "description": item.description,
        "source": item.source,
        "questions": questions_json(&item.path),
    })
}

fn list(store: &Path) -> Result<Value, String> {
    let templates: Vec<Value> = installed_templates::list(store)
        .iter()
        .map(entry_json)
        .collect();
    Ok(json!({ "templates": templates }))
}

fn install(store: &Path, args: &Value) -> Result<Value, String> {
    let Some(source) = text(args, "source") else {
        return Err("`source` is required: a Git URL or local template folder path".to_string());
    };
    let id = text(args, "id");
    let item = if installed_templates::is_git_source(source) {
        installed_templates::install_git(store, source, id)?
    } else {
        installed_templates::install_folder(store, Path::new(source), id)?
    };
    let mut value = entry_json(&item);
    value["said"] = json!(format!("installed {}", item.id));
    Ok(value)
}

fn remove(store: &Path, args: &Value) -> Result<Value, String> {
    let Some(id) = text(args, "id") else {
        return Err("`id` is required: the template id from templates.list".to_string());
    };
    installed_templates::remove(store, id)?;
    Ok(json!({
        "removed": id,
        "said": format!("removed {id}"),
    }))
}

fn parse_answers(args: &Value) -> Result<BTreeMap<String, String>, String> {
    let mut map = BTreeMap::new();
    let Some(raw) = args.get("answers").filter(|v| !v.is_null()) else {
        return Ok(map);
    };
    let Some(obj) = raw.as_object() else {
        return Err("`answers` must be an object mapping placeholder names to values".to_string());
    };
    for (key, val) in obj {
        let text = match val {
            Value::String(s) => s.clone(),
            Value::Bool(b) => b.to_string(),
            Value::Number(n) => n.to_string(),
            _ => {
                return Err(format!(
                    "Answer for '{key}' must be a string, boolean, or number."
                ));
            }
        };
        map.insert(key.clone(), text);
    }
    Ok(map)
}

fn create(store: &Path, args: &Value) -> Result<Value, String> {
    let Some(id) = text(args, "id") else {
        return Err("`id` is required: the template id from templates.list".to_string());
    };
    let Some(project_name) = text(args, "name") else {
        return Err("`name` is required: the new project name".to_string());
    };
    let Some(folder) = text(args, "folder") else {
        return Err("`folder` is required: the parent folder for the new project".to_string());
    };

    let Some(inst) = installed_templates::list(store)
        .into_iter()
        .find(|t| t.id == id)
    else {
        return Err(format!(
            "Template '{id}' is not installed. Call templates.list to see installed templates."
        ));
    };

    let answers = parse_answers(args)?;
    let tpl = CargoTemplate::open(&inst.path)?;
    tpl.check_answers(&answers)?;
    let dest = Path::new(folder).join(project_name);
    tpl.generate(&dest, project_name, &answers)?;
    let path_str = dest.display().to_string();
    Ok(json!({
        "project": path_str,
        "said": format!("created {path_str}"),
    }))
}

#[cfg(test)]
#[path = "test/templates_tool/test.rs"]
mod tests;
