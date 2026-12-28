use super::flow::World;
use super::state::race::{CHECKPOINT_TIME, Happening, Outcome, Race, TOP_SPEED, Wheel};
use super::state::regions::REGIONS;
use super::state::{State, hud, record, view};
use crawrad_runtime_makepad::game::{Ctx, Key, Sound, Tone, Wave};

pub fn driving_on_enter(_world: &mut World, state: &mut State, _ctx: &Ctx) {
    // Coming from Paused, the race that was waiting goes on
    if !std::mem::take(&mut state.paused) {
        // How far the car behind the title went is never the same
        state.race = Race::with_seed(state.race.position.to_bits());
    }
}

pub fn driving_on_update(world: &mut World, state: &mut State, ctx: &Ctx) {
    let side = |one, other| ctx.down(one) || ctx.down(other);
    let turn = f64::from(side(Key::Right, Key::D)) - f64::from(side(Key::Left, Key::A));
    let wheel = Wheel {
        faster: side(Key::Up, Key::W),
        brake: side(Key::Down, Key::S),
        turn,
    };
    for happening in state.race.step(wheel, ctx.dt) {
        tell(&mut state.race, &mut world.sound, happening);
    }
    engine(&mut world.sound, &state.race);
    view::draw(&mut world.sketch, &state.race, world.time_in_scene);
    hud::driving(&mut world.sketch, &state.race, world.time_in_scene);
    hud::notice(&mut world.sketch, &state.race);
}

pub fn driving_on_exit(_world: &mut World, state: &mut State, _ctx: &Ctx) {
    if state.race.outcome == Outcome::Racing {
        state.paused = true;
        return;
    }
    let points = state.race.points();
    state.is_record = points > state.best;
    if state.is_record {
        state.best = points;
        if let Some(place) = record::place() {
            record::keep(&place, points);
        }
    }
}

pub fn arrived(_world: &World, state: &State, _ctx: &Ctx) -> bool {
    state.race.outcome == Outcome::Arrived
}

pub fn out_of_time(_world: &World, state: &State, _ctx: &Ctx) -> bool {
    state.race.outcome == Outcome::OutOfTime
}

/// What is heard, and written, when something happens.
fn tell(race: &mut Race, sound: &mut Sound, happening: Happening) {
    match happening {
        Happening::Bump => {
            sound.play(
                Tone::new(Wave::Noise, 900.0, 0.35)
                    .sliding_to(120.0)
                    .volume(0.6),
            );
            sound.play(
                Tone::new(Wave::Saw, 140.0, 0.25)
                    .sliding_to(50.0)
                    .volume(0.4),
            );
        }
        Happening::Passed => {
            sound.play(
                Tone::new(Wave::Noise, 500.0, 0.22)
                    .sliding_to(1_600.0)
                    .volume(0.10),
            );
        }
        Happening::Checkpoint(region) => {
            let name = REGIONS[region].name;
            race.notice = (format!("{name}   +{CHECKPOINT_TIME:.0} s"), 3.0);
            sound.play(
                Tone::new(Wave::Square, 660.0, 0.35)
                    .sliding_to(1_320.0)
                    .volume(0.22),
            );
            sound.play(Tone::new(Wave::Sine, 990.0, 0.5).volume(0.25));
        }
        // Each of these has a scene, with a melody of its own
        Happening::Arrived | Happening::OutOfTime => {}
    }
}

/// The motor, higher the faster it turns in each of five gears.
fn engine(sound: &mut Sound, race: &Race) {
    let part = race.speed / TOP_SPEED;
    let turns = 0.45 + 0.55 * (part * 5.0).fract();
    let deep = if part > 0.99 { 1.0 } else { turns };
    let hertz = 46.0 + 62.0 * deep + 50.0 * part;
    let loud = if race.wheel.faster { 0.15 } else { 0.09 };
    sound.hold("engine", Tone::new(Wave::Saw, hertz, 0.2).volume(loud));
    sound.hold(
        "engine low",
        Tone::new(Wave::Square, hertz * 0.5, 0.2).volume(loud * 0.6),
    );
    let rough = race.off_road() && race.speed > 500.0;
    let wind = if rough { 0.16 } else { 0.05 * part };
    let pitch = if rough { 260.0 } else { 500.0 + 900.0 * part };
    sound.hold("wind", Tone::new(Wave::Noise, pitch, 0.2).volume(wind));
}

// crawrad:handlers
