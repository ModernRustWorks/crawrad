//! Non-visual document state for an open `.crawflow` file.

use std::path::{Path, PathBuf};

use crawrad_flow_view::{FlowEdit, FlowPicture};
use crawrad_game::{
    Flow, add_scene, move_scene, picture, remove_scene, rename_scene, scene_events, scene_file,
    set_start,
};
use crawrad_note::note;

/// Open `.crawflow` document with its current scene selection.
#[note("flow-doc")]
#[derive(Debug, Clone, PartialEq)]
pub struct FlowDoc {
    pub path: PathBuf,
    pub flow: Flow,
    pub selected: Option<usize>,
    undo: Vec<Flow>,
    redo: Vec<Flow>,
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
            undo: Vec::new(),
            redo: Vec::new(),
        })
    }

    /// Applies `f` to a copy, writes the file and keeps the old flow for undo.
    ///
    /// # Errors
    /// Returns an error if `f` refuses or writing the `.crawflow` file fails, leaving state unchanged.
    #[note("flow-doc-change")]
    pub fn change<T>(
        &mut self,
        f: impl FnOnce(&mut Flow) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut next = self.flow.clone();
        let out = f(&mut next)?;
        write_flow(&self.path, &next)?;
        let prev_name = self.selected_name().map(str::to_string);
        let old = std::mem::replace(&mut self.flow, next);
        self.undo.push(old);
        self.redo.clear();
        self.restore_selection(prev_name.as_deref());
        Ok(out)
    }

    /// Applies a widget [`FlowEdit`] to the document and persists it to disk.
    ///
    /// # Errors
    /// Returns an error if the scene index is out of range or the underlying edit fails.
    #[note("flow-doc-edit")]
    pub fn edit(&mut self, e: FlowEdit) -> Result<(), String> {
        match e {
            FlowEdit::AddScene => {
                // In view: at the left, under every box (the next column is often off-screen).
                let pic = self.picture();
                let below = pic.nodes.iter().map(|n| n.rect.y + n.rect.h + 40.0);
                let y = below.fold(60.0, f64::max);
                let name = self.change(|flow| {
                    let name = add_scene(flow, None)?;
                    move_scene(flow, &name, 120.0, y).map(|()| name)
                })?;
                self.selected = self.flow.scenes.iter().position(|s| s.name == name);
                Ok(())
            }
            FlowEdit::Rename(i, new_name) => {
                let old = self.scene_name(i)?.to_string();
                let was_selected = self.selected == Some(i);
                self.change(|flow| rename_scene(flow, &old, &new_name))?;
                if was_selected {
                    self.selected = self.flow.scenes.iter().position(|s| s.name == new_name);
                }
                Ok(())
            }
            FlowEdit::Remove(i) => {
                let name = self.scene_name(i)?.to_string();
                self.change(|flow| remove_scene(flow, &name))
            }
            FlowEdit::MakeStart(i) => {
                let name = self.scene_name(i)?.to_string();
                self.change(|flow| set_start(flow, &name))
            }
            FlowEdit::Move(i, x, y) => {
                let name = self.scene_name(i)?.to_string();
                self.change(|flow| move_scene(flow, &name, x, y))
            }
        }
    }

    /// Undoes the most recent change and writes the restored flow to disk.
    ///
    /// # Errors
    /// Returns an error if writing the `.crawflow` file fails.
    #[note("flow-doc-undo")]
    pub fn undo(&mut self) -> Result<bool, String> {
        let Some(prev) = self.undo.pop() else {
            return Ok(false);
        };
        if let Err(err) = write_flow(&self.path, &prev) {
            self.undo.push(prev);
            return Err(err);
        }
        let prev_name = self.selected_name().map(str::to_string);
        let current = std::mem::replace(&mut self.flow, prev);
        self.redo.push(current);
        self.restore_selection(prev_name.as_deref());
        Ok(true)
    }

    /// Redoes the most recently undone change and writes it to disk.
    ///
    /// # Errors
    /// Returns an error if writing the `.crawflow` file fails.
    #[note("flow-doc-redo")]
    pub fn redo(&mut self) -> Result<bool, String> {
        let Some(next) = self.redo.pop() else {
            return Ok(false);
        };
        if let Err(err) = write_flow(&self.path, &next) {
            self.redo.push(next);
            return Err(err);
        }
        let prev_name = self.selected_name().map(str::to_string);
        let current = std::mem::replace(&mut self.flow, next);
        self.undo.push(current);
        self.restore_selection(prev_name.as_deref());
        Ok(true)
    }

    /// Undo (`true`) or Redo, answering the new picture when something changed.
    ///
    /// # Errors
    /// Returns an error if writing the `.crawflow` file fails.
    #[note("flow-doc-step")]
    pub fn step(&mut self, undo: bool) -> Result<Option<FlowPicture>, String> {
        let changed = if undo { self.undo()? } else { self.redo()? };
        Ok(changed.then(|| self.picture()))
    }

    fn selected_name(&self) -> Option<&str> {
        self.selected
            .and_then(|i| self.flow.scenes.get(i))
            .map(|s| s.name.as_str())
    }

    fn scene_name(&self, i: usize) -> Result<&str, String> {
        self.flow
            .scenes
            .get(i)
            .map(|s| s.name.as_str())
            .ok_or_else(|| format!("no scene at index {i}"))
    }

    fn restore_selection(&mut self, prev_name: Option<&str>) {
        self.selected = prev_name
            .and_then(|name| self.flow.scenes.iter().position(|s| s.name == name))
            .or_else(|| {
                self.flow
                    .scenes
                    .iter()
                    .position(|s| s.name == self.flow.start)
            });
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
            let name = &self.flow.scenes[scene].name;
            let bare = scene_events(&self.flow, scene)
                .iter()
                .all(|r| r.handler.is_none());
            return Err(if bare {
                format!("{name} has no handler yet — its file is born with its first handler")
            } else {
                format!("{} is not generated yet — Run generates it", path.display())
            });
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
        let pic = self.picture();
        let scenes: Vec<serde_json::Value> = self
            .flow
            .scenes
            .iter()
            .zip(pic.nodes.iter())
            .enumerate()
            .map(|(i, (scene, node))| {
                let entities: Vec<&str> = scene.entities.iter().map(|e| e.name.as_str()).collect();
                let events: Vec<serde_json::Value> = scene_events(&self.flow, i)
                    .into_iter()
                    .map(|ev| serde_json::json!({ "label": ev.label, "handler": ev.handler }))
                    .collect();
                let mut obj = serde_json::json!({
                    "name": scene.name,
                    "entities": entities,
                    "events": events,
                    "rect": {
                        "x": node.rect.x,
                        "y": node.rect.y,
                        "w": node.rect.w,
                        "h": node.rect.h,
                    },
                });
                if let Some((ax, ay)) = scene.at {
                    obj["at"] = serde_json::json!([ax, ay]);
                }
                obj
            })
            .collect();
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

fn write_flow(path: &Path, flow: &Flow) -> Result<(), String> {
    let mut json = flow
        .to_json()
        .map_err(|e| format!("failed to serialize {}: {e}", path.display()))?;
    json.push('\n');
    std::fs::write(path, json).map_err(|e| format!("failed to write {}: {e}", path.display()))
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

/// Whether an action id is Undo (`Some(true)`), Redo (`Some(false)`) or neither.
#[note("flow-doc-history-of")]
pub fn history_of(action_id: &str) -> Option<bool> {
    match action_id {
        "edit.undo" => Some(true),
        "edit.redo" => Some(false),
        _ => None,
    }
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
