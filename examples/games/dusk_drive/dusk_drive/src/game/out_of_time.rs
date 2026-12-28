use super::flow::World;
use super::state::regions::rgb;
use super::state::{State, hud, view};
use crawrad_runtime_makepad::game::{Ctx, Tone, Wave};

pub fn out_of_time_on_enter(world: &mut World, _state: &mut State, _ctx: &Ctx) {
    world.sound.play(
        Tone::new(Wave::Square, 420.0, 0.9)
            .sliding_to(90.0)
            .volume(0.2),
    );
    world.sound.play(
        Tone::new(Wave::Sine, 210.0, 1.1)
            .sliding_to(45.0)
            .volume(0.3),
    );
}

pub fn out_of_time_on_update(world: &mut World, state: &mut State, _ctx: &Ctx) {
    let sketch = &mut world.sketch;
    view::draw(sketch, &state.race, 0.0);
    hud::plate(sketch, (220.0, 110.0), (360.0, 370.0), 0.8);
    hud::title(sketch, (400.0, 132.0), "OUT OF TIME", 34.0, rgb(0xff8a9a));
    hud::title(
        sketch,
        (400.0, 196.0),
        "The clock won this one. Try again.",
        11.5,
        rgb(0xd7dcf5),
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

// crawrad:handlers
