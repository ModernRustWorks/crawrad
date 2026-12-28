# Make a game

A game project has a **flow** and its **handlers**. The flow (`my_game.crawflow`) is drawn: the scenes, what is in each one, and what leads from one to another. CrawRAD writes `src/game/flow.rs` from it and never touches your handlers, one file for each scene.

A handler receives three things:

- `world`: what is on the screen, by scene and by name (`world.playing.ball`);
- `state`: the struct of `src/game/state.rs`, which is yours;
- `ctx`: this frame, with its time (`ctx.dt`) and its keys (`ctx.down(Key::Left)`, `ctx.pressed(Key::Space)`).

The field is 800 by 600 whatever the size of the window.

## Drawing from code

What changes too much to be placed in the flow is drawn in every frame with `world.sketch`, from the back to the front. It starts each frame empty.

```rust,ignore
world.sketch.rect(0.0, 300.0, 800.0, 300.0, parse_hex_color("#1d5c4a"));
```

## Sound

Sounds are made from numbers, so there are no audio files to ship. Say it once for an effect:

```rust,ignore
world.sound.play(Tone::new(Wave::Noise, 900.0, 0.35).sliding_to(120.0));
```

Ask in every frame for a sound that goes on, with the pitch and the volume of that moment. The first frame that does not ask ends it, so a sound never stays behind when the scene changes:

```rust,ignore
world.sound.hold("engine", Tone::new(Wave::Saw, 48.0 + speed, 0.0).volume(0.2));
```

`Wave` is `Sine` (bells), `Square` (the first consoles), `Saw` (engines) or `Noise` (bumps, wind). A game that asks for no sound never opens the sound card.

## Ready games

**Pong** and **Road Racer** are in New Project, with their choices explained: see [the templates](../reference/templates.md).
