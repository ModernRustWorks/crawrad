//! What is in a scene, as its field shows it: 800 by 600, with the pieces placed.

use crawrad_note::note;

use crate::FlowRect;

/// The smallest side a piece is left with by the mouse.
const LEAST: f64 = 4.0;

/// How a piece of a scene looks.
#[note("field-piece-look")]
#[derive(Debug, Clone, PartialEq)]
pub enum PieceLook {
    Box {
        color: String,
    },
    Text {
        text: String,
        size: f64,
        color: String,
    },
}

/// One piece of the scene, in the pixels of the field.
#[note("field-piece")]
#[derive(Debug, Clone, PartialEq)]
pub struct FieldPiece {
    pub name: String,
    pub rect: FlowRect,
    pub look: PieceLook,
    pub collides: bool,
}

/// The scene that is open, with its pieces from the one behind to the one in front.
#[note("field-picture")]
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FieldPicture {
    pub scene: String,
    pub pieces: Vec<FieldPiece>,
    pub selected: Option<usize>,
    /// The kind of piece the next click puts in the field.
    pub placing: Option<String>,
}

/// What the field asks for; the host applies it.
#[note("field-edit")]
#[derive(Debug, Clone, PartialEq)]
pub enum FieldEdit {
    /// Back to the flow.
    Close,
    Select(Option<usize>),
    /// A new piece of this kind with its corner here.
    Add(String, f64, f64),
    /// The place and the size of a piece.
    Shape(usize, FlowRect),
    Remove(usize),
    /// One thing of a piece as the Inspector says it: which one, what, and its new value.
    Change(usize, String, String),
}

impl FieldPicture {
    /// The piece in front under a point of the field.
    #[note("field-piece-at")]
    pub fn piece_at(&self, x: f64, y: f64) -> Option<usize> {
        self.pieces.iter().rposition(|p| p.rect.contains(x, y))
    }

    /// Where the selected piece is.
    #[note("field-selected-rect")]
    pub fn selected_rect(&self) -> Option<FlowRect> {
        self.pieces.get(self.selected?).map(|p| p.rect)
    }
}

/// What the mouse holds of a piece.
#[note("field-grab")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grab {
    Whole,
    /// One of the eight handles, from the top left one and with the clock.
    Handle(usize),
}

/// `rect` after the mouse went `by`, its moved edges on the grid.
///
/// The grid has a line each `step`; 0 is no grid.
#[note("field-dragged")]
pub fn dragged(rect: FlowRect, grab: Grab, by: (f64, f64), step: f64) -> FlowRect {
    let snap = |v: f64| match step > 0.0 {
        true => (v / step).round() * step,
        false => v.round(),
    };
    let FlowRect { x, y, w, h } = rect;
    let Grab::Handle(handle) = grab else {
        // An axis the mouse did not move along stays, even off the grid.
        let to = |v: f64, by: f64| if by == 0.0 { v } else { snap(v + by) };
        return FlowRect {
            x: to(x, by.0),
            y: to(y, by.1),
            w,
            h,
        };
    };
    let (left, right) = match handle {
        0 | 6 | 7 => (snap(x + by.0).min(x + w - LEAST), x + w),
        2..=4 => (x, snap(x + w + by.0).max(x + LEAST)),
        _ => (x, x + w),
    };
    let (top, bottom) = match handle {
        0..=2 => (snap(y + by.1).min(y + h - LEAST), y + h),
        4..=6 => (y, snap(y + h + by.1).max(y + LEAST)),
        _ => (y, y + h),
    };
    FlowRect {
        x: left,
        y: top,
        w: right - left,
        h: bottom - top,
    }
}
