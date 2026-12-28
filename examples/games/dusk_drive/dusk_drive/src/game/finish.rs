use super::flow::World;
use super::state::regions::{Colours, REGIONS, rgb};
use super::state::{State, hud, view};
use crawrad_runtime_makepad::game::{Ctx, Tone, Wave};

/// The melody of arriving: how high each note is, and how long.
const MELODY: [(f64, f64); 7] = [
    (523.0, 0.14),
    (659.0, 0.14),
    (784.0, 0.14),
    (1_047.0, 0.28),
    (784.0, 0.14),
    (1_047.0, 0.22),
    (1_319.0, 0.60),
];

pub fn finish_on_enter(_world: &mut World, state: &mut State, _ctx: &Ctx) {
    state.notes = 0;
}

pub fn finish_on_update(world: &mut World, state: &mut State, _ctx: &Ctx) {
    let due: f64 = MELODY[..state.notes].iter().map(|note| note.1).sum();
    if state.notes < MELODY.len() && world.time_in_scene >= due {
        let (hertz, seconds) = MELODY[state.notes];
        world
            .sound
            .play(Tone::new(Wave::Square, hertz, seconds * 1.4).volume(0.16));
        world
            .sound
            .play(Tone::new(Wave::Sine, hertz / 2.0, seconds * 1.6).volume(0.25));
        state.notes += 1;
    }
    let sketch = &mut world.sketch;
    view::draw(sketch, &state.race, world.time_in_scene);
    confetti(sketch, world.time_in_scene);
    hud::plate(sketch, (220.0, 110.0), (360.0, 370.0), 0.8);
    hud::title(sketch, (400.0, 132.0), "YOU ARRIVED", 34.0, rgb(0xffffff));
    hud::title(
        sketch,
        (400.0, 196.0),
        "Four regions, and the clock is still running.",
        11.5,
        rgb(0xffe6f0),
    );
    hud::results(sketch, &state.race, state.best, state.is_record);
    hud::title(
        sketch,
        (400.0, 446.0),
        "SPACE TO CONTINUE",
        13.0,
        rgb(0xffd166),
    );
}

/// Paper of the colours of the four regions, falling.
fn confetti(sketch: &mut crawrad_runtime_makepad::game::Sketch, clock: f64) {
    for paper in 0..90_u32 {
        let seed = f64::from(paper);
        let Colours { border, .. } = REGIONS[paper as usize % REGIONS.len()].colours;
        let fall = 90.0 + (seed * 37.0) % 120.0;
        let y = ((seed * 71.0) % 640.0 + clock * fall) % 640.0 - 20.0;
        let x = (seed * 131.0) % 800.0 + (clock * 2.0 + seed).sin() * 18.0;
        let wide = 3.0 + 6.0 * (clock * 5.0 + seed).cos().abs();
        sketch.rect(x, y, wide, 9.0, border[0]);
    }
}

// crawrad:handlers
