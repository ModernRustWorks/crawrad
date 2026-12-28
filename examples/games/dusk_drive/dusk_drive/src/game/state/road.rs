//! The shape of the road, and where each point of it is on the screen.
//!
//! The bends and the hills are sums of waves, so where the road goes is known at any
//! distance without adding up the pieces before it.

use super::race::CAR_AHEAD;

/// The middle of the screen, across.
pub const MIDDLE: f64 = 400.0;
/// Where the horizon is with no hills.
pub const HORIZON: f64 = 290.0;
/// Half of the road, in its units.
pub const HALF: f64 = 1_000.0;
/// The nearest that is seen, and the farthest.
pub const NEAREST: f64 = 185.0;
pub const FARTHEST: f64 = 36_000.0;

const EYE_HEIGHT: f64 = 1_000.0;
const LENS: f64 = 62.0;

/// How much, and how often, each wave bends the road.
const BENDS: [(f64, f64); 3] = [(0.36, 0.000_16), (0.27, 0.000_41), (0.16, 0.000_093)];
/// How high, and how often, each wave of hills is.
const HILLS: [(f64, f64); 3] = [(900.0, 0.000_11), (420.0, 0.000_27), (160.0, 0.000_61)];
/// What a bend of 1 turns the road in each unit.
const TURN: f64 = 0.001;

/// How much the road bends at `z`: to the right when it is more than zero.
pub fn bend(z: f64) -> f64 {
    BENDS
        .iter()
        .map(|(much, often)| much * (z * often).sin())
        .sum()
}

/// Where the road is headed at `z`: the sum of the bends until there.
pub fn heading(z: f64) -> f64 {
    let sum = |(much, often): &(f64, f64)| -much / often * (z * often).cos();
    TURN * BENDS.iter().map(sum).sum::<f64>()
}

/// Where the road is across, at `z`: the sum of the headings until there.
fn across(z: f64) -> f64 {
    let sum = |(much, often): &(f64, f64)| -much / (often * often) * (z * often).sin();
    TURN * BENDS.iter().map(sum).sum::<f64>()
}

pub fn height(z: f64) -> f64 {
    HILLS
        .iter()
        .map(|(much, often)| much * (z * often).sin())
        .sum()
}

/// A point of the road on the screen, and how many pixels a unit of road has there.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
}

/// The eye that follows the car.
pub struct Eye {
    pub z: f64,
    x: f64,
    y: f64,
}

impl Eye {
    /// Behind a car that is at `x` across the road.
    pub fn behind(z: f64, x: f64) -> Self {
        Self {
            z,
            x: x * HALF,
            y: height(z + CAR_AHEAD) + EYE_HEIGHT,
        }
    }

    /// Where the point at `z`, and `side` across the road, is seen.
    pub fn see(&self, z: f64, side: f64) -> Spot {
        let ahead = (z - self.z).max(1.0);
        let scale = LENS / ahead;
        let aside = across(z) - across(self.z) - heading(self.z) * ahead;
        Spot {
            x: MIDDLE + scale * (aside - self.x + side * HALF),
            y: HORIZON + scale * (self.y - height(z)),
            scale,
        }
    }

    /// The pieces of road that are seen, from far to near: where each begins and ends, and
    /// whether it is of the first of two colours that take turns. Those far away are
    /// longer and of no colour in particular, or they would flicker.
    pub fn pieces(&self) -> Vec<(f64, f64, Option<bool>)> {
        let mut all = Vec::new();
        let mut from = self.z + NEAREST;
        while from < self.z + FARTHEST {
            let long = match from - self.z {
                near if near < 9_000.0 => 200.0,
                near if near < 18_000.0 => 400.0,
                _ => 800.0,
            };
            let to = ((from / long).floor() + 1.0) * long;
            let first = (from / 400.0).floor() % 2.0 == 0.0;
            all.push((from, to, (long < 300.0).then_some(first)));
            from = to;
        }
        all.reverse();
        all
    }
}

#[cfg(test)]
#[path = "../../test/road/test.rs"]
mod tests;
