//! MCP tools for user-installed `cargo-generate` templates (#160).
//!
//! All six tools (`templates.list`, `templates.install`, `templates.remove`,
//! `templates.create`, `templates.gallery`, `templates.install_from_gallery`)
//! operate against a template store path via
//! `crawrad_project::installed_templates`, `gallery`, and `CargoTemplate`.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use crawrad_project::cargo_template::{CargoTemplate, PlaceholderKind};
use crawrad_project::gallery::{self, GalleryEntry, GallerySource};
use crawrad_project::installed_templates::{self, Installed};
use crawrad_project::save_template::{self, SaveRequest};
use serde_json::{Value, json};

/// The tools this module answers, in the order the catalogue lists them.
pub const TOOLS: [&str; 8] = [
    "templates.list",
    "templates.install",
    "templates.remove",
    "templates.create",
    "templates.project_values",
    "templates.save_project",
    "templates.gallery",
    "templates.install_from_gallery",
];

/// Runs one `templates.*` tool against the user's installed-template store.
///
/// Returns `None` when `name` is not one of [`TOOLS`] or there is no store.
pub fn run_installed(
    name: &str,
    args: &Value,
    project: Option<&Path>,
) -> Option<Result<Value, String>> {
    run_with_project(&installed_templates::default_store()?, project, name, args)
}

/// Runs one `templates.*` tool against `store` using the default gallery cache.
///
/// Returns `None` when `name` is not one of [`TOOLS`].
pub fn run(store: &Path, name: &str, args: &Value) -> Option<Result<Value, String>> {
    run_with_project(store, None, name, args)
}

/// Runs one `templates.*` tool against `store` for an optional open `project` folder.
///
/// Returns `None` when `name` is not one of [`TOOLS`].
pub fn run_with_project(
    store: &Path,
    project: Option<&Path>,
    name: &str,
    args: &Value,
) -> Option<Result<Value, String>> {
    match name {
        "templates.gallery" | "templates.install_from_gallery" => {
            let Some(cache) = gallery::default_cache() else {
                return Some(Err(
                    "Could not determine gallery cache directory.".to_string()
                ));
            };
            run_with_gallery_and_project(store, &cache, gallery::GALLERY_URL, project, name, args)
        }
        _ => run_with_gallery_and_project(store, Path::new(""), "", project, name, args),
    }
}

/// Runs one `templates.*` tool against `store` with an explicit gallery `cache` and `gallery_url`.
///
/// Returns `None` when `name` is not one of [`TOOLS`].
pub fn run_with_gallery(
    store: &Path,
    cache: &Path,
    gallery_url: &str,
    name: &str,
    args: &Value,
) -> Option<Result<Value, String>> {
    run_with_gallery_and_project(store, cache, gallery_url, None, name, args)
}

fn run_with_gallery_and_project(
    store: &Path,
    cache: &Path,
    gallery_url: &str,
    project: Option<&Path>,
    name: &str,
    args: &Value,
) -> Option<Result<Value, String>> {
    let answer = match name {
        "templates.list" => list(store),
        "templates.install" => install(store, args),
        "templates.remove" => remove(store, args),
        "templates.create" => create(store, args),
        "templates.project_values" => project_values(project),
        "templates.save_project" => save_project(store, project, args),
        "templates.gallery" => gallery_list(store, cache, gallery_url, args),
        "templates.install_from_gallery" => install_from_gallery(store, cache, gallery_url, args),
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

fn project_values(project: Option<&Path>) -> Result<Value, String> {
    let Some(project_dir) = project else {
        return Err("No project is open.".to_string());
    };
    let values: Vec<Value> = save_template::candidates(project_dir)
        .into_iter()
        .map(|c| {
            json!({
                "value": c.value,
                "found_in": c.found_in,
                "placeholder": c.placeholder,
                "prompt": c.prompt,
                "always": c.always,
            })
        })
        .collect();
    Ok(json!({ "values": values }))
}

fn save_project(store: &Path, project: Option<&Path>, args: &Value) -> Result<Value, String> {
    let Some(project_dir) = project else {
        return Err("No project is open.".to_string());
    };
    let name = args["name"].as_str().unwrap_or("").to_string();
    let category = args["category"].as_str().unwrap_or("Other").to_string();
    let description = args["description"].as_str().unwrap_or("").to_string();

    let mut values = Vec::new();
    if let Some(raw_values) = args.get("values").filter(|v| !v.is_null()) {
        let Some(arr) = raw_values.as_array() else {
            return Err("`values` must be an array of {value, placeholder, prompt}.".to_string());
        };
        for item in arr {
            let value = item["value"].as_str().unwrap_or("").to_string();
            let placeholder = item["placeholder"].as_str().unwrap_or("").to_string();
            let prompt = item["prompt"].as_str().unwrap_or("").to_string();
            values.push((value, placeholder, prompt));
        }
    }

    if !values.iter().any(|(_, ph, _)| ph == "project-name")
        && let Some(proj_val) = save_template::candidates(project_dir)
            .into_iter()
            .find(|c| c.placeholder == "project-name")
    {
        values.insert(0, (proj_val.value, proj_val.placeholder, proj_val.prompt));
    }

    let req = SaveRequest {
        name,
        category,
        description,
        values,
    };
    let report = save_template::save_as_template(project_dir, store, &req)?;
    Ok(json!({
        "id": report.id,
        "folder": report.folder.display().to_string(),
        "files": report.files,
        "questions": report.questions,
        "said": format!("saved template {}", report.id),
    }))
}

fn load_gallery_entries(
    cache: &Path,
    gallery_url: &str,
    force_refresh: bool,
) -> Result<Vec<GalleryEntry>, String> {
    if force_refresh {
        gallery::refresh(cache, gallery_url)
    } else {
        match gallery::read_cached(cache) {
            Ok(entries) => Ok(entries),
            Err(_) => gallery::refresh(cache, gallery_url),
        }
    }
}

fn gallery_entry_json(entry: &GalleryEntry, installed: bool) -> Value {
    let source = match &entry.source {
        GallerySource::Path(p) => json!({ "path": p }),
        GallerySource::Git { url, subfolder } => json!({ "git": url, "subfolder": subfolder }),
    };
    json!({
        "id": entry.id,
        "name": entry.name,
        "category": entry.category,
        "description": entry.description,
        "source": source,
        "installed": installed,
    })
}

fn gallery_list(
    store: &Path,
    cache: &Path,
    gallery_url: &str,
    args: &Value,
) -> Result<Value, String> {
    let force_refresh = args["refresh"].as_bool().unwrap_or(false);
    let entries = load_gallery_entries(cache, gallery_url, force_refresh)?;
    let installed_ids: HashSet<String> = installed_templates::list(store)
        .into_iter()
        .map(|t| t.id)
        .collect();
    let templates: Vec<Value> = entries
        .iter()
        .map(|e| gallery_entry_json(e, installed_ids.contains(&e.id)))
        .collect();
    Ok(json!({ "templates": templates }))
}

fn install_from_gallery(
    store: &Path,
    cache: &Path,
    gallery_url: &str,
    args: &Value,
) -> Result<Value, String> {
    let Some(id) = text(args, "id") else {
        return Err("`id` is required: the template id from templates.gallery".to_string());
    };
    let entries = load_gallery_entries(cache, gallery_url, false)?;
    let Some(entry) = entries.into_iter().find(|e| e.id == id) else {
        return Err(format!("Gallery template '{id}' was not found."));
    };
    let item = gallery::install(store, cache, &entry)?;
    let mut value = entry_json(&item);
    value["said"] = json!(format!("installed {}", item.id));
    Ok(value)
}

#[cfg(test)]
#[path = "test/templates_tool/test.rs"]
mod tests;
