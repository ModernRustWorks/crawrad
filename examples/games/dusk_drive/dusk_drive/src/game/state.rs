//! What the game remembers from one frame to the next, and the parts it is made of.

pub mod art;
pub mod hud;
pub mod race;
pub mod record;
pub mod regions;
pub mod road;
pub mod scenery;
pub mod view;

use race::Race;

#[derive(Default)]
pub struct State {
    pub race: Race,
    /// The race is waiting in Paused: Driving goes on with it, and does not begin another.
    pub paused: bool,
    /// The most points of a race, from one day to another.
    pub best: u64,
    /// Whether the last race made more points than any before.
    pub is_record: bool,
    /// The notes still to be played of the melody of the end.
    pub notes: usize,
}
