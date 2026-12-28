# Dusk Drive

An original arcade race: four regions, one road, and a clock. The whole game was
made inside CrawRAD, from **New Project** to the installer.

![The four regions: sunset coast, snow, desert dawn and neon night](dusk_drive.jpg)

There is no picture and no sound file in it. The road, the cars and the sky are
shapes drawn from code in every frame, and the sounds are tones made while it plays.

## Run it

You need [Rust](https://rustup.rs) 1.88 or newer. The game uses the CrawRAD crates
of this repository, so clone all of it and not only this folder:

```sh
git clone https://github.com/ModernRustWorks/crawrad
cd crawrad
cargo run --release --manifest-path examples/games/dusk_drive/Cargo.toml
```

The first build takes a few minutes; the next ones take seconds.

- **Windows** also needs the Visual Studio C++ Build Tools (the linker and the Windows SDK).
- **Linux** also needs a few system libraries. On Ubuntu or Debian:

  ```sh
  sudo apt-get install build-essential pkg-config libasound2-dev libpulse-dev \
      libx11-dev libxcursor-dev libxrandr-dev libxi-dev libxkbcommon-dev \
      libwayland-dev libgl1-mesa-dev
  ```

- **macOS** also needs the command line tools: `xcode-select --install`.

### In the IDE

**File › Open Project…**, choose `examples/games/dusk_drive`, and press **Run**. The
first time it asks for the platform: **Desktop**.
Double-click `dusk_drive.crawflow` to see the scenes on the canvas. To make an
installer of it, use **Project › Publish for Other Computers**.

## Play

| Key | What it does |
|---|---|
| Space | Starts the race, goes on after a pause, and leaves the result |
| Arrows, or W A S D | Accelerate, brake and steer |
| Escape | Pauses; while paused, goes back to the title |

Each region adds time to the clock and brings more traffic. On the snow the car
slides. The best result is kept from one day to another.

## Where things are

| File | What is there |
|---|---|
| `dusk_drive.crawflow` | The flow: five scenes and what leads from one to another |
| `src/game/flow.rs`, `mod.rs`, `src/main.rs` | Written by CrawRAD from the flow |
| `src/game/title.rs`, `driving.rs`, `paused.rs`, `finish.rs`, `out_of_time.rs` | The handlers, one file for each scene |
| `src/game/state/race.rs` | The rules: speed, grip, traffic, points and the clock |
| `src/game/state/road.rs`, `regions.rs` | The curves of the road, and what each region looks and feels like |
| `src/game/state/view.rs`, `scenery.rs`, `art.rs`, `hud.rs` | What is drawn |
| `src/test/` | Tests, one of them a whole race played with the keys |

```sh
cargo test --manifest-path examples/games/dusk_drive/Cargo.toml
```

The guide [Make a game](../../../docs/src/how-to/games.md) explains how a flow and its
handlers work.
