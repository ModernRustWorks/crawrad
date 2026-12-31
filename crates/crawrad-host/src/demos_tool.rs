//! MCP tools for the finished programs of `crawrad-demos` (#610): which ones this version
//! has, and a copy of one of them as a project of the person.

use std::path::{Path, PathBuf};

use crawrad_project::demos::{self, Brought, Demo};
use serde_json::{Value, json};

/// The tools this module answers, in the order the catalogue lists them.
pub const TOOLS: [&str; 2] = ["demos.list", "demos.copy"];

/// Runs one `demos.*` tool for the CrawRAD of `version`, or `None` when `name` is another.
pub fn run(version: &str, name: &str, args: &Value) -> Option<Result<Value, String>> {
    if !TOOLS.contains(&name) {
        return None;
    }
    let tag = demos::tag(version);
    let Some(cache) = demos::default_cache(&tag) else {
        return Some(Err(
            "There is no user folder to keep the demos in.".to_string()
        ));
    };
    run_from(&cache, demos::DEMOS_URL, &tag, name, args)
}

/// [`run`] with the demos of `tag` brought from `url` into `cache`.
fn run_from(
    cache: &Path,
    url: &str,
    tag: &str,
    name: &str,
    args: &Value,
) -> Option<Result<Value, String>> {
    match name {
        "demos.list" => Some(list(cache, url, tag, args)),
        "demos.copy" => Some(copy(cache, url, tag, args)),
        _ => None,
    }
}

/// What is on the disk, or what the network brings when there is nothing or `refresh`.
fn brought(cache: &Path, url: &str, tag: &str, refresh: bool) -> Result<Brought, String> {
    match demos::saved(cache) {
        Ok(demos) if !refresh => Ok(Brought {
            demos,
            newest: false,
        }),
        _ => demos::bring(cache, url, tag),
    }
}

fn list(cache: &Path, url: &str, tag: &str, args: &Value) -> Result<Value, String> {
    let refresh = args["refresh"].as_bool().unwrap_or(false);
    let found = brought(cache, url, tag, refresh)?;
    let demos: Vec<Value> = found.demos.iter().map(|d| entry(cache, d)).collect();
    Ok(json!({ "tag": tag, "newest": found.newest, "demos": demos }))
}

fn entry(cache: &Path, demo: &Demo) -> Value {
    json!({
        "id": demo.id,
        "name": demo.name,
        "group": demo.group,
        "summary": demo.summary,
        "about": demo.about,
        "shows": demo.shows,
        "runs_on": demo.runs_on,
        "source": format!("{}/tree/main/{}", demos::DEMOS_URL, demo.folder),
        "picture": cache.join(&demo.picture).display().to_string(),
    })
}

fn copy(cache: &Path, url: &str, tag: &str, args: &Value) -> Result<Value, String> {
    let given = |key: &str| {
        let text = args[key].as_str().map(str::trim).unwrap_or_default();
        (!text.is_empty()).then_some(text)
    };
    let id = given("id").ok_or("`id` is required: the one of a demo of demos.list")?;
    let folder = given("folder").ok_or("`folder` is required: where the project goes")?;
    let into = PathBuf::from(folder);
    if !into.is_absolute() {
        return Err(format!("`folder` has to be a whole path, got '{folder}'."));
    }
    let found = brought(cache, url, tag, false)?;
    let Some(demo) = found.demos.iter().find(|demo| demo.id == id) else {
        let ids: Vec<&str> = found.demos.iter().map(|d| d.id.as_str()).collect();
        let ids = ids.join(", ");
        return Err(format!("There is no demo '{id}'. There are: {ids}."));
    };
    let at = demos::copy(cache, demo, &into)?.display().to_string();
    let said = format!("copied {} to '{at}': open it with project.open", demo.name);
    Ok(json!({ "id": demo.id, "folder": at, "said": said }))
}

#[cfg(test)]
#[path = "test/demos_tool/test.rs"]
mod tests;
