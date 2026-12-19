//! Non-visual document state for an open `.crawflow` file.

use std::path::{Path, PathBuf};

use crawrad_flow_view::FlowPicture;
use crawrad_game::{Flow, picture, scene_events, scene_file};
use crawrad_note::note;

/// Open `.crawflow` document with its current scene selection.
#[note("flow-doc")]
#[derive(Debug, Clone, PartialEq)]
pub struct FlowDoc {
    pub path: PathBuf,
    pub flow: Flow,
    pub selected: Option<usize>,
}

impl FlowDoc {
    /// Reads and parses a `.crawflow` file, selecting the start scene if present.
    #[note("flow-doc-open")]
    pub fn open(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let flow = Flow::from_json(&text)
            .map_err(|e| format!("failed to parse {}: {e}", path.display()))?;
        let selected = flow.scenes.iter().position(|s| s.name == flow.start);
        Ok(Self {
            path: path.to_path_buf(),
            flow,
            selected,
        })
    }

    /// Computes the layout picture for the current selection.
    #[note("flow-doc-picture")]
    pub fn picture(&self) -> FlowPicture {
        picture(&self.flow, self.selected)
    }

    /// Selects scene `i` if it is in range; ignores out-of-range indices.
    #[note("flow-doc-select")]
    pub fn select(&mut self, i: usize) {
        if i < self.flow.scenes.len() {
            self.selected = Some(i);
        }
    }

    /// Returns the Rust source path for scene `i`, relative to the `.crawflow` parent folder.
    #[note("flow-doc-scene-path")]
    pub fn scene_path(&self, i: usize) -> Option<PathBuf> {
        let scene = self.flow.scenes.get(i)?;
        let base = self.path.parent().unwrap_or_else(|| Path::new(""));
        Some(base.join(scene_file(&scene.name)))
    }

    /// The file the Code tab opens over the flow: the selected scene's.
    #[note("flow-doc-code-file")]
    pub fn code_file(&self) -> Option<PathBuf> {
        self.scene_path(self.selected?)
    }

    /// What a double-click opens: the scene's file and the handler to land on.
    ///
    /// # Errors
    /// The scene does not exist, or its file is not generated yet.
    #[note("flow-doc-target")]
    pub fn target(
        &self,
        scene: usize,
        handler: Option<String>,
    ) -> Result<(PathBuf, Option<String>), String> {
        let path = self.scene_path(scene).ok_or("no such scene")?;
        if !path.exists() {
            return Err(format!(
                "{} is not generated yet — press Generate first",
                path.display()
            ));
        }
        Ok((path, handler))
    }

    /// Returns a JSON summary of the open flow for MCP `view.get_flow`.
    #[note("flow-doc-describe")]
    pub fn describe(&self) -> serde_json::Value {
        let selected = self
            .selected
            .and_then(|i| self.flow.scenes.get(i))
            .map(|s| s.name.as_str());
        let scenes: Vec<serde_json::Value> = self
            .flow
            .scenes
            .iter()
            .enumerate()
            .map(|(i, scene)| {
                let entities: Vec<&str> = scene.entities.iter().map(|e| e.name.as_str()).collect();
                let events: Vec<serde_json::Value> = scene_events(&self.flow, i)
                    .into_iter()
                    .map(|ev| serde_json::json!({ "label": ev.label, "handler": ev.handler }))
                    .collect();
                serde_json::json!({
                    "name": scene.name,
                    "entities": entities,
                    "events": events,
                })
            })
            .collect();
        let pic = self.picture();
        let transitions: Vec<serde_json::Value> = self
            .flow
            .transitions
            .iter()
            .zip(pic.arrows.iter())
            .map(|(tr, arrow)| {
                serde_json::json!({
                    "from": tr.from,
                    "to": tr.to,
                    "label": arrow.label,
                })
            })
            .collect();
        serde_json::json!({
            "file": self.path.display().to_string(),
            "start": self.flow.start,
            "selected": selected,
            "scenes": scenes,
            "transitions": transitions,
        })
    }
}

#[cfg(test)]
#[path = "test/flow_doc/test.rs"]
mod tests;

/// What `view.get_flow` answers: the open flow, or how to open one.
#[note("flow-doc-view-answer")]
pub fn view_answer(doc: Option<&FlowDoc>) -> serde_json::Value {
    doc.map_or_else(
        || serde_json::json!({ "open": false, "hint": NO_FLOW_OPEN }),
        FlowDoc::describe,
    )
}

/// The hint `view.get_flow` gives when no `.crawflow` is open.
#[note("flow-doc-no-flow-open")]
pub const NO_FLOW_OPEN: &str = "no .crawflow is open — open one from the Explorer";

/// What the Code tab opens: the flow's selected scene, or the form's unit.
#[note("flow-doc-code-tab-file")]
pub fn code_tab_file(
    center: crate::ViewCenter,
    flow: Option<&FlowDoc>,
    active: Option<&Path>,
) -> Option<PathBuf> {
    match flow.filter(|_| center == crate::ViewCenter::Flow) {
        Some(doc) => doc.code_file(),
        None => active.map(crawrad_project::source::unit_path),
    }
}
