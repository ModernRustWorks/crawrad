//! The open scene of a [`FlowDoc`]: its pieces, and what the field asks of them.

use crawrad_flow_view::{FieldEdit, FieldPicture, FieldPiece, FlowRect, PieceLook};
use crawrad_game::{Entity, Rect, Scene, Visual, add_entity, remove_entity, set_entity};
use crawrad_note::note;

use crate::flow_doc::FlowDoc;
use crate::flow_piece;

impl FlowDoc {
    /// Opens the scene `i`, to show and edit what is in it.
    ///
    /// # Errors
    /// Returns an error if there is no such scene.
    #[note("flow-field-open")]
    pub fn open_field(&mut self, i: usize) -> Result<(), String> {
        if i >= self.flow.scenes.len() {
            return Err(format!("no scene at index {i}"));
        }
        self.select(i);
        self.in_field = true;
        self.piece = None;
        Ok(())
    }

    /// The open scene with its pieces; `None` while the flow is what is shown.
    #[note("flow-field-picture")]
    pub fn field(&self) -> Option<FieldPicture> {
        let scene = self.open_scene()?;
        Some(FieldPicture {
            scene: scene.name.clone(),
            pieces: scene.entities.iter().map(shown).collect(),
            selected: self.piece_index(),
            placing: self.placing.clone(),
        })
    }

    /// Takes a piece of the Toolbox in hand, by the class of its row.
    #[note("flow-field-take")]
    pub fn take(&mut self, class: &str) {
        let kinds = flow_piece::TOOLBOX.iter();
        let kind = kinds.filter(|(of, _)| *of == class).map(|(_, kind)| kind);
        self.placing = kind.map(|k| k.to_lowercase()).next();
    }

    /// The selected piece of the open scene.
    #[note("flow-field-selected-piece")]
    pub fn selected_piece(&self) -> Option<&Entity> {
        self.open_scene()?.entities.get(self.piece_index()?)
    }

    /// Applies what the field asked; a refusal leaves everything as it was.
    ///
    /// # Errors
    /// Returns an error if no scene is open, the piece is not there or the edit is refused.
    #[note("flow-field-edit")]
    pub fn edit_field(&mut self, edit: FieldEdit) -> Result<(), String> {
        let scene = self.open_scene().ok_or("no scene is open")?;
        let (at, count) = (scene.name.clone(), scene.entities.len());
        let named = |i: usize| scene.entities.get(i).map(|e| e.name.clone());
        let missing = |i: usize| format!("no piece at index {i} — `{at}` has {count}");
        match edit {
            FieldEdit::Close => {
                self.in_field = false;
                self.piece = None;
                self.placing = None;
            }
            FieldEdit::Select(piece) => self.piece = piece.and_then(named),
            FieldEdit::Add(kind, x, y) => {
                let mut piece = flow_piece::of_kind(&kind)?;
                (piece.rect.x, piece.rect.y) = (x, y);
                let name = self.change(|flow| add_entity(flow, &at, piece))?;
                self.piece = Some(name);
                self.placing = None;
            }
            FieldEdit::Shape(i, rect) => {
                let mut piece = scene.entities.get(i).cloned().ok_or_else(|| missing(i))?;
                let FlowRect { x, y, w, h } = rect;
                piece.rect = Rect { x, y, w, h };
                let name = piece.name.clone();
                self.change(|flow| set_entity(flow, &at, &name, piece))?;
                self.piece = Some(name);
            }
            FieldEdit::Change(i, what, to) => {
                let old = scene.entities.get(i).cloned().ok_or_else(|| missing(i))?;
                let name = old.name.clone();
                let piece = flow_piece::said(old, &what, &to)?;
                let new_name = piece.name.clone();
                self.change(|flow| set_entity(flow, &at, &name, piece))?;
                self.piece = Some(new_name);
            }
            FieldEdit::Remove(i) => {
                let name = named(i).ok_or_else(|| missing(i))?;
                self.change(|flow| remove_entity(flow, &at, &name))?;
                self.piece = None;
            }
        }
        Ok(())
    }

    /// Whether a scene is open, in the place of the flow.
    #[note("flow-field-is-open")]
    pub fn field_is_open(&self) -> bool {
        self.open_scene().is_some()
    }

    fn open_scene(&self) -> Option<&Scene> {
        self.flow
            .scenes
            .get(self.selected.filter(|_| self.in_field)?)
    }

    fn piece_index(&self) -> Option<usize> {
        let name = self.piece.as_ref()?;
        let pieces = &self.open_scene()?.entities;
        pieces.iter().position(|e| e.name == *name)
    }
}

fn shown(piece: &Entity) -> FieldPiece {
    let Rect { x, y, w, h } = piece.rect;
    let look = match piece.visual.clone() {
        Visual::Box { color } => PieceLook::Box { color },
        Visual::Text { text, size, color } => PieceLook::Text { text, size, color },
    };
    FieldPiece {
        name: piece.name.clone(),
        rect: FlowRect { x, y, w, h },
        look,
        collides: piece.collides,
    }
}

#[cfg(test)]
#[path = "test/flow_field/test.rs"]
mod tests;
