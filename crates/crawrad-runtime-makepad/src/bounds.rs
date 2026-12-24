//! **`Left`, `Top`, `Width` and `Height` of a control, while the app runs.**
//!
//! Each control keeps its box in fields of its own, in its parent's
//! coordinates. What changes a box is the window (through the `Anchors`), the
//! parent's own box, or the user's code, which has the last word. The
//! generated `place_controls` asks [`Bounds::follow`] which ones moved and
//! hands each of them to [`place`].

pub use crawrad_component::pieces::anchors::Anchors;
use makepad_widgets::*;

/// A control's box: left, top, width and height.
pub type Box4 = [f32; 4];

/// What the design says of one control.
#[derive(Debug, Clone, Copy)]
pub struct Designed {
    /// The control that holds it, by its number; `None` is the form.
    pub parent: Option<usize>,
    pub bounds: Box4,
    /// The edges of its parent it keeps its distance to.
    pub anchors: Anchors,
}

/// Where the controls of a form were last seen.
#[derive(Debug, Default)]
pub struct Bounds {
    last: Vec<Box4>,
    grown: (f32, f32),
    applied: (f32, f32),
}

impl Bounds {
    /// The form is now this much larger than it was designed.
    pub fn form_grew(&mut self, grown: DVec2) {
        self.grown = (grown.x as f32, grown.y as f32);
    }

    /// Where the control of this number was last seen.
    pub fn last(&self, index: usize, designed: &[Designed]) -> Box4 {
        let seen = self.last.get(index).copied();
        seen.unwrap_or(designed[index].bounds)
    }

    /// Moves in `boxes` what follows its parent, and says which boxes are not
    /// where they were last time. A parent comes before what it holds. A box
    /// the user's code changed since then stays as it says.
    pub fn follow(&mut self, boxes: &mut [Box4], designed: &[Designed]) -> Vec<usize> {
        if self.last.len() != designed.len() {
            self.last = designed.iter().map(|one| one.bounds).collect();
        }
        let form = (self.grown.0 - self.applied.0, self.grown.1 - self.applied.1);
        self.applied = self.grown;
        for (index, one) in designed.iter().enumerate() {
            if boxes[index] != self.last[index] {
                continue;
            }
            let (dw, dh) = one.parent.map_or(form, |parent| {
                let (now, was) = (boxes[parent], self.last[parent]);
                (now[2] - was[2], now[3] - was[3])
            });
            let [x, y, w, h] = boxes[index];
            let (x, y, w, h) =
                crawrad_component::pieces::anchors::anchored(x, y, w, h, one.anchors, dw, dh);
            boxes[index] = [x, y, w, h];
        }
        let moved = (0..designed.len()).filter(|i| boxes[*i] != self.last[*i]);
        let moved = moved.collect();
        self.last.copy_from_slice(boxes);
        moved
    }
}

/// Draws `widget` in the box. A size is never under one pixel, and the box
/// keeps what it says, so growing back gives the same place.
pub fn place(cx: &mut Cx, widget: &WidgetRef, [x, y, w, h]: Box4) {
    let (x, y) = (f64::from(x), f64::from(y));
    let (w, h) = (f64::from(w.max(1.0)), f64::from(h.max(1.0)));
    widget.apply_over(
        cx,
        live! { margin: { left: (x), top: (y) }, width: (w), height: (h) },
    );
}

/// Draws the picture of a button whose box is `button`: beside its caption, or
/// `centred` when it has none.
pub fn place_glyph(cx: &mut Cx, glyph: &WidgetRef, button: Box4, centred: bool) {
    let [x, y, w, h] = button.map(f64::from);
    let (left, top) = crate::anchors::glyph_origin((x, y, w, h), centred);
    glyph.apply_over(cx, live! { margin: { left: (left), top: (top) } });
}

#[cfg(test)]
#[path = "test/bounds/test.rs"]
mod tests;
