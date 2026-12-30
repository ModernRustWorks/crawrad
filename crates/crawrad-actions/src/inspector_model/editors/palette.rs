//! The colours of a chart: a patch of each of the first ones, and the text with them all.
//!
//! The patches are for the eye, as in [`super::color`]; what is typed is
//! `#338ced, #e76624`, and a word that is no colour is refused.

use crawrad_ir::{Color, Value};
use crawrad_registry::PropKind;

use super::super::editor::{Cell, Editor, Gesture, Outcome, PropEditor, Slot};
use super::{Kind, Subject};

pub const KIND: Kind = Kind { make, sample };

/// How many patches the row has room for.
pub const PATCHES: u8 = 5;

/// The row of a `Palette`.
///
/// # Examples
///
/// ```
/// use crawrad_actions::inspector_model::editor::PropEditor;
/// use crawrad_actions::inspector_model::editors::palette::PaletteRow;
///
/// let row = PaletteRow::new("#338ced, #e76624");
/// assert_eq!(row.template(), "RowPalette");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteRow {
    text: String,
}

impl PaletteRow {
    /// The row of the colours in `text`.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
        }
    }
}

/// The words of `text`: what is between commas.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split([',', ';'])
        .map(str::trim)
        .filter(|w| !w.is_empty())
}

impl PropEditor for PaletteRow {
    fn template(&self) -> &'static str {
        "RowPalette"
    }

    fn cells(&self) -> Vec<Cell> {
        let mut colors = words(&self.text).filter_map(Color::from_hex);
        let mut cells: Vec<Cell> = (0..PATCHES)
            .map(|at| Cell::Swatch {
                slot: Slot::Patch(at),
                // With no colour left the patch is not seen
                rgba: colors.next().map_or([0; 4], |c| [c.r, c.g, c.b, c.a]),
            })
            .collect();
        cells.push(Cell::Field {
            slot: Slot::Value,
            text: self.text.clone(),
        });
        cells
    }

    fn gesture(&self, slot: Slot, gesture: Gesture<'_>) -> Outcome {
        let (Slot::Value, Gesture::Typed(text)) = (slot, gesture) else {
            return Outcome::Ignore;
        };
        match words(text).find(|w| Color::from_hex(w).is_none()) {
            Some(wrong) => Outcome::Refuse(format!(
                "`{wrong}` is not a colour — write #RRGGBB, with commas between them"
            )),
            None => Outcome::Set(Value::Str(text.trim().to_string())),
        }
    }
}

fn make(s: &Subject<'_>) -> Option<Editor> {
    match (&s.desc.kind, s.value) {
        (PropKind::String, Value::Str(text)) if s.desc.key == "palette" => {
            Some(Box::new(PaletteRow::new(text)))
        }
        _ => None,
    }
}

fn sample() -> Editor {
    Box::new(PaletteRow::new("#338ced, #e76624"))
}
