//! Non-visual document state for an open `.crawflow` file.

use std::path::{Path, PathBuf};

use crawrad_flow_view::{FlowEdit, FlowPicture};
use crawrad_game::{
    Flow, add_scene, add_transition, move_scene, next_free_trigger, parse_trigger, picture,
    remove_scene, remove_transition, rename_scene, scene_events, scene_file, set_start,
    set_trigger, unwire_event, wire_event,
};
use crawrad_note::note;

/// Open `.crawflow` document with its current scene selection.
#[note("flow-doc")]
#[derive(Debug, Clone, PartialEq)]
pub struct FlowDoc {
    pub path: PathBuf,
    pub flow: Flow,
    pub selected: Option<usize>,
    pub(crate) selected_transition: Option<usize>,
    /// The selected scene is open, with what is in it.
    pub(crate) in_field: bool,
    /// The piece that is selected in the open scene.
    pub(crate) piece: Option<String>,
    /// The kind of piece the Toolbox has in hand.
    pub(crate) placing: Option<String>,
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
            selected_transition: None,
            in_field: false,
            piece: None,
            placing: None,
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

    /// Applies a canvas [`FlowEdit`]; a wired event answers the file to open.
    ///
    /// # Errors
    /// Returns an error if the index is out of range or the underlying edit fails.
    #[note("flow-doc-edit")]
    pub fn edit(&mut self, e: FlowEdit) -> Result<Option<(PathBuf, Option<String>)>, String> {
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
                self.selected_transition = None;
                Ok(None)
            }
            FlowEdit::Rename(i, new_name) => {
                let old = self.scene_name(i)?.to_string();
                let was_selected = self.selected == Some(i);
                self.change(|flow| rename_scene(flow, &old, &new_name))?;
                if was_selected {
                    self.selected = self.flow.scenes.iter().position(|s| s.name == new_name);
                }
                self.selected_transition = None;
                Ok(None)
            }
            FlowEdit::Remove(i) => {
                let name = self.scene_name(i)?.to_string();
                self.change(|flow| remove_scene(flow, &name))?;
                self.selected_transition = None;
                Ok(None)
            }
            FlowEdit::MakeStart(i) => {
                let name = self.scene_name(i)?.to_string();
                self.change(|flow| set_start(flow, &name))?;
                self.selected_transition = None;
                Ok(None)
            }
            FlowEdit::Move(i, x, y) => {
                let name = self.scene_name(i)?.to_string();
                self.change(|flow| move_scene(flow, &name, x, y))?;
                self.selected_transition = None;
                Ok(None)
            }
            FlowEdit::Connect(a, b) => {
                let from = self.scene_name(a)?.to_string();
                let to = self.scene_name(b)?.to_string();
                let idx = self.change(|flow| {
                    let tr = next_free_trigger(flow, &from, &to);
                    add_transition(flow, &from, &to, tr)
                })?;
                self.selected_transition = Some(idx);
                Ok(None)
            }
            FlowEdit::SelectTransition(i) => {
                if i >= self.flow.transitions.len() {
                    return Err(format!("no transition at index {i}"));
                }
                self.selected_transition = Some(i);
                Ok(None)
            }
            FlowEdit::Retrigger(i, text) => {
                let trigger = parse_trigger(&text)?;
                self.change(|flow| set_trigger(flow, i, trigger))?;
                Ok(None)
            }
            FlowEdit::Disconnect(i) => {
                self.change(|flow| remove_transition(flow, i))?;
                self.selected_transition = None;
                Ok(None)
            }
            FlowEdit::OpenField(i) => self.open_field(i).map(|()| None),
            FlowEdit::Field(asked) => self.edit_field(asked).map(|()| None),
            FlowEdit::Unwire(scene, event) => {
                let name = self.scene_name(scene)?.to_string();
                self.change(|flow| unwire_event(flow, &name, &event))?;
                Ok(None)
            }
            FlowEdit::Wire(scene, event) => {
                let name = self.scene_name(scene)?.to_string();
                let handler = self.change(|flow| wire_event(flow, &name, &event))?;
                let member = self.path.parent().unwrap_or_else(|| Path::new(""));
                if let Some(Err(why)) = crawrad_project::generator::generate_game(member) {
                    return Err(format!(
                        "{why} — the handler is in the flow; Run generates it"
                    ));
                }
                Ok(Some(self.target(scene, Some(handler))?))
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
        if self
            .selected_transition
            .is_some_and(|i| i >= self.flow.transitions.len())
        {
            self.selected_transition = None;
        }
    }

    /// Computes the layout picture for the current selection.
    #[note("flow-doc-picture")]
    pub fn picture(&self) -> FlowPicture {
        let mut pic = picture(&self.flow, self.selected);
        pic.selected_arrow = self.selected_transition.filter(|&i| i < pic.arrows.len());
        pic.field = self.field();
        pic
    }

    /// Selects scene `i` if it is in range; ignores out-of-range indices.
    #[note("flow-doc-select")]
    pub fn select(&mut self, i: usize) {
        if i < self.flow.scenes.len() {
            self.selected = Some(i);
            self.selected_transition = None;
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
                let pieces = scene.entities.iter();
                let entities: Vec<_> = pieces.map(crate::flow_piece::describe).collect();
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
                    "trigger": arrow.label,
                })
            })
            .collect();
        let selected_transition = self
            .selected_transition
            .filter(|&i| i < self.flow.transitions.len());
        serde_json::json!({
            "file": self.path.display().to_string(),
            "start": self.flow.start,
            "selected": selected,
            "open_scene": self.field().map(|f| f.scene),
            "selected_entity": self.selected_piece().map(|p| &p.name),
            "selected_transition": selected_transition,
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
    crawrad_os::safe_file::write(path, json)
        .map_err(|e| format!("failed to write {}: {e}", path.display()))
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

/// How what the foot of the canvas says is to be shown.
#[note("flow-doc-foot-tone")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FootTone {
    Quiet,
    Good,
    Warning,
    Error,
}

/// What the foot of the canvas says: of the open flow, or of the form.
#[note("flow-doc-foot")]
pub fn foot(flow: Option<&FlowDoc>, form: Option<(String, (usize, usize))>) -> (String, FootTone) {
    let tone = |errors: usize, warnings: usize| match (errors, warnings) {
        (0, 0) => FootTone::Good,
        (0, _) => FootTone::Warning,
        _ => FootTone::Error,
    };
    let count = |n: usize, what: &str| format!("{n} {what}{}", if n == 1 { "" } else { "s" });
    let Some(doc) = flow else {
        return match form {
            Some((said, (e, w))) => (format!("Form check \u{00b7} {said}"), tone(e, w)),
            None => ("No form open".to_string(), FootTone::Quiet),
        };
    };
    let problems = crawrad_game::validate(&doc.flow);
    let warnings = problems.iter().filter(|p| p.is_warning()).count();
    let said = match problems.first() {
        Some(first) => first.to_string(),
        None => format!(
            "{}, {}",
            count(doc.flow.scenes.len(), "scene"),
            count(doc.flow.transitions.len(), "transition")
        ),
    };
    let tone = tone(problems.len() - warnings, warnings);
    (format!("Flow \u{00b7} {said}"), tone)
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
