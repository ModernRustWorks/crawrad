//! What the screen does with the two that count, with no screen: the place that is shown,
//! who draws it, and how long each one took.

use std::time::{Duration, Instant};

use super::compute::{Card, View, processor};

/// Where the dive goes: a place where the figure repeats itself.
const DEEP: (f32, f32) = (-0.743_643_9, 0.131_825_9);
/// How much closer each step of the dive is.
const STEP: f32 = 1.02;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Who {
    #[default]
    Processor,
    Card,
}

#[derive(Default)]
pub struct Lab {
    pub card: Option<Card>,
    /// Who draws during the dive. At rest both count, and are compared.
    pub who: Who,
    pub view: Option<View>,
    pub processor_took: Option<Duration>,
    pub card_took: Option<Duration>,
    /// Whether the two gave the same number for every point, when both counted.
    pub same: Option<bool>,
}

impl Lab {
    /// Shows the whole figure in a picture of this size.
    pub fn whole(&mut self, width: u32, height: u32, limit: u32) {
        self.view = Some(View::whole(width, height, limit));
    }

    /// Goes `times` closer to the point at `x`, `y` of the picture.
    pub fn go(&mut self, x: f32, y: f32, times: f32) {
        self.view = self.view.map(|view| view.closer(x, y, times));
    }

    /// One step of the dive. When it can go no deeper it starts again.
    pub fn dive(&mut self) {
        let Some(view) = self.view else { return };
        self.view = Some(if view.is_finest() {
            View::whole(view.width, view.height, view.limit)
        } else {
            // The middle moves a little to the place at each step, and is there soon.
            let near = view.closer(view.width as f32 / 2.0, view.height as f32 / 2.0, STEP);
            let middle = |start: f32, points: u32| start + near.step * points as f32 / 2.0;
            View {
                left: near.left + (DEEP.0 - middle(near.left, near.width)) * 0.1,
                top: near.top + (DEEP.1 - middle(near.top, near.height)) * 0.1,
                ..near
            }
        });
    }

    /// Both count, one after the other. Gives the picture.
    pub fn compare(&mut self) -> Result<Vec<u32>, String> {
        let Some(view) = self.view else {
            return Ok(Vec::new());
        };
        let start = Instant::now();
        let turns = processor::count(view);
        self.processor_took = Some(start.elapsed());
        (self.card_took, self.same) = (None, None);
        if let Some(card) = &self.card {
            let start = Instant::now();
            let on_card = card.count(view)?;
            self.card_took = Some(start.elapsed());
            self.same = Some(turns == on_card);
        }
        Ok(colours(&turns, view.limit))
    }

    /// Only the one who was chosen counts. Gives the picture.
    pub fn draw(&mut self) -> Result<Vec<u32>, String> {
        let Some(view) = self.view else {
            return Ok(Vec::new());
        };
        self.same = None;
        let start = Instant::now();
        let turns = match (&self.card, self.who) {
            (Some(card), Who::Card) => {
                let turns = card.count(view)?;
                self.card_took = Some(start.elapsed());
                turns
            }
            _ => {
                let turns = processor::count(view);
                self.processor_took = Some(start.elapsed());
                turns
            }
        };
        Ok(colours(&turns, view.limit))
    }

    /// How many times faster the card was, when both have counted.
    pub fn times_faster(&self) -> Option<f64> {
        let (processor, card) = (self.processor_took?, self.card_took?);
        Some(processor.as_secs_f64() / card.as_secs_f64().max(1.0e-9))
    }
}

/// A colour for each number of turns, as `0xAARRGGBB`. The points that never escaped are dark.
fn colours(turns: &[u32], limit: u32) -> Vec<u32> {
    let table: Vec<u32> = (0..=limit)
        .map(|turn| {
            if turn == limit {
                return 0xFF0B_1020;
            }
            let place = (turn as f32).sqrt() * 0.9;
            let part = |shift: f32| ((0.5 - 0.5 * (place + shift).cos()) * 255.0) as u32;
            0xFF00_0000 | part(-0.9) << 16 | part(-0.3) << 8 | part(0.5)
        })
        .collect();
    turns.iter().map(|&turn| table[turn as usize]).collect()
}

#[cfg(test)]
#[path = "../test/lab/test.rs"]
mod tests;
