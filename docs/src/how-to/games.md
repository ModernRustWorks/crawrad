# Make a game

A game project has a **flow** and its **handlers**. The flow (`my_game.crawflow`) is drawn: the scenes, what is in each one, and what leads from one to another. CrawRAD writes `src/game/flow.rs` from it and never touches your handlers, one file for each scene.

A handler receives three things:

- `world`: what is on the screen, by scene and by name (`world.playing.ball`);
- `state`: the struct of `src/game/state.rs`, which is yours;
- `ctx`: this frame, with its time (`ctx.dt`) and its keys (`ctx.down(Key::Left)`, `ctx.pressed(Key::Space)`).

The field is 800 by 600 whatever the size of the window.

## The flow on the screen

Click a scene, or the label of a transition: the **Inspector** shows its name, its events or when it goes. Double-click an event there to open its code. Drag from the dot of a scene to another scene to connect them.

A large game does not fit at its own size. `Ctrl` and the mouse wheel zoom where the mouse is, dragging the background moves, and **Fit** shows all of it. The same is in **View > Zoom**.

A game has no forms: its screens are the scenes, so New Form is not offered in it.

## Drawing from code

What changes too much to be placed in the flow is drawn in every frame with `world.sketch`, from the back to the front. It starts each frame empty.

```rust,ignore
world.sketch.rect(0.0, 300.0, 800.0, 300.0, parse_hex_color("#1d5c4a"));
```

A text goes over every shape. `text` starts at its place; `text_aligned` ends there, or has its middle there:

```rust,ignore
world.sketch.text_aligned((400.0, 200.0), 0.5, "PAUSED", 32.0, white);
```

## Files of your own

`src/game/mod.rs` lists the scenes and is rewritten. A module that is yours is declared in `state.rs`, which never is: `pub mod road;` there is the file `src/game/state/road.rs`.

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

**Dusk Drive** is a finished one, with its source in [`examples/games/dusk_drive`](https://github.com/ModernRustWorks/crawrad/tree/main/examples/games/dusk_drive): four regions, traffic, a clock, a pause, sound and a best score that is kept. It was made in CrawRAD from New Project to the installer.
