use super::flow::World;
use super::state::regions::rgb;
use super::state::{State, hud, view};
use crawrad_runtime_makepad::game::Ctx;

pub fn paused_on_update(world: &mut World, state: &mut State, _ctx: &Ctx) {
    let sketch = &mut world.sketch;
    view::draw(sketch, &state.race, 0.0);
    hud::driving(sketch, &state.race, 0.0);
    hud::plate(sketch, (0.0, 0.0), (800.0, 600.0), 0.55);
    hud::title(sketch, (400.0, 220.0), "PAUSED", 44.0, rgb(0xffffff));
    hud::title(
        sketch,
        (400.0, 306.0),
        "SPACE TO RESUME",
        18.0,
        rgb(0xffd166),
    );
    hud::title(
        sketch,
        (400.0, 340.0),
        "Escape leaves the race",
        13.0,
        rgb(0xd7dcf5),
    );
}

// crawrad:handlers
