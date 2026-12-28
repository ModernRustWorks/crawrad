use super::flow::World;
use super::state::race::Race;
use super::state::regions::rgb;
use super::state::{State, hud, record, view};
use crawrad_runtime_makepad::game::Ctx;

pub fn title_on_enter(_world: &mut World, state: &mut State, _ctx: &Ctx) {
    state.race = Race::on_show();
    state.paused = false;
    state.best = record::place().map_or(0, |place| record::read(&place));
}

pub fn title_on_update(world: &mut World, state: &mut State, ctx: &Ctx) {
    state.race.stroll(ctx.dt);
    let sketch = &mut world.sketch;
    view::draw(sketch, &state.race, world.time_in_scene);
    hud::title(sketch, (400.0, 96.0), "DUSK DRIVE", 64.0, rgb(0xffffff));
    hud::title(
        sketch,
        (400.0, 188.0),
        "Four regions. One road. Beat the clock.",
        15.0,
        rgb(0xffe6f0),
    );
    if world.time_in_scene.fract() < 0.65 {
        hud::title(
            sketch,
            (400.0, 306.0),
            "PRESS SPACE TO DRIVE",
            22.0,
            rgb(0xffd166),
        );
    }
    if state.best > 0 {
        let best = format!("Best: {}", hud::thousands(state.best));
        hud::title(sketch, (400.0, 344.0), &best, 14.0, rgb(0xffffff));
    }
    hud::plate(sketch, (0.0, 566.0), (800.0, 34.0), 0.55);
    let keys = "Arrows or W A S D drive     Escape pauses";
    sketch.text_aligned((400.0, 574.0), 0.5, keys, 12.0, rgb(0xd7dcf5));
}

// crawrad:handlers
