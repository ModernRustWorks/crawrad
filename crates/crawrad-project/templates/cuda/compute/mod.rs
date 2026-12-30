//! The same picture, counted by the processor and by the graphics card.
//!
//! Read the files in this order:
//!
//! 1. `processor.rs`: the count, in plain Rust, shared among the cores.
//! 2. `kernel.cu`: the same count as the card runs it, one point for each of its threads.
//! 3. `card.rs`: how a Rust program sends that to the card and brings the answer back.

pub mod card;
pub mod processor;

pub use card::Card;

/// The part of the plane that is shown. `repr(C)`: the card reads it as it is in memory.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub left: f32,
    pub top: f32,
    /// From one point to the next.
    pub step: f32,
    pub width: u32,
    pub height: u32,
    /// How many turns a point is given to escape.
    pub limit: u32,
}

/// Below this, two points that are side by side are the same number to an `f32`.
const FINEST: f32 = 4.0e-7;

impl View {
    /// The whole figure.
    pub fn whole(width: u32, height: u32, limit: u32) -> Self {
        let step = 2.6 / height as f32;
        View {
            left: -0.7 - step * width as f32 / 2.0,
            top: -step * height as f32 / 2.0,
            step,
            width,
            height,
            limit,
        }
    }

    /// `times` closer, with the point at `x`, `y` still in its place.
    pub fn closer(self, x: f32, y: f32, times: f32) -> Self {
        let step = (self.step / times).max(FINEST);
        View {
            left: self.left + x * (self.step - step),
            top: self.top + y * (self.step - step),
            step,
            ..self
        }
    }

    /// The same place in a picture of another size, with the same middle.
    pub fn sized(self, width: u32, height: u32) -> Self {
        let half = |new: u32, old: u32| (new as f32 - old as f32) / 2.0 * self.step;
        View {
            left: self.left - half(width, self.width),
            top: self.top - half(height, self.height),
            width,
            height,
            ..self
        }
    }

    /// Whether going closer would change nothing.
    pub fn is_finest(&self) -> bool {
        self.step <= FINEST
    }

    pub fn points(&self) -> usize {
        self.width as usize * self.height as usize
    }
}

#[cfg(test)]
#[path = "../../test/compute/test.rs"]
mod tests;
