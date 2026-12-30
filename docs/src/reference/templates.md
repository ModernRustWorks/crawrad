# Project templates

This page is generated from the project template catalogue: every template File > New Project offers.

## GUI Application

Creates a new Rust application with a graphical user interface using the Makepad framework. It starts with a blank form, open in the Designer, and the code generated from it.

Platforms: Windows, Linux, macOS.

Files created for a project named `my_app` (a Cargo workspace with the project inside it):

```text
my_app/
├── Cargo.toml   (workspace)
├── .gitignore
└── my_app/
    ├── app.rc
    ├── build.rs
    ├── Cargo.toml
    ├── icon.ico
    ├── icon.png
    └── src/
        ├── form_main.designer.rs
        ├── form_main.crawform
        ├── form_main.rs
        └── main.rs
```

## Console Application

Creates a lightweight Rust command-line tool with clean argument parsing, error handling, and terminal output. No UI dependencies or GPU overhead.

Platforms: Windows, Linux, macOS.

Files created for a project named `my_app` (a Cargo workspace with the project inside it):

```text
my_app/
├── Cargo.toml   (workspace)
├── .gitignore
└── my_app/
    ├── Cargo.toml
    └── src/
        └── main.rs
```

## Library Crate

Creates a reusable Rust crate structured for sharing components, models, and business logic across projects. Includes crawrad.toml manifest and unit tests.

Platforms: Windows, Linux, macOS.

Files created for a project named `my_app` (a Cargo workspace with the project inside it):

```text
my_app/
├── Cargo.toml   (workspace)
├── .gitignore
└── my_app/
    ├── Cargo.toml
    ├── crawrad.toml
    └── src/
        └── lib.rs
```

## Web App (WASM)

Compiles directly to WebAssembly and runs in any modern browser via Makepad WebGL/WebGPU backend. Zero client installation required.

Platforms: WebAssembly (Browser).

Files created for a project named `my_app` (a Cargo workspace with the project inside it):

```text
my_app/
├── Cargo.toml   (workspace)
├── .gitignore
└── my_app/
    ├── Cargo.toml
    └── src/
        ├── form_main.designer.rs
        ├── form_main.crawform
        ├── form_main.rs
        └── main.rs
```

## Cross-platform App

One project and one codebase that builds either as a desktop window or as WebAssembly in the browser. Run and Build ask which one, and remember the answer.

Platforms: Windows, Linux, macOS, WebAssembly.

Files created for a project named `my_app` (a Cargo workspace with the project inside it):

```text
my_app/
├── Cargo.toml   (workspace)
├── .gitignore
└── my_app/
    ├── app.rc
    ├── build.rs
    ├── Cargo.toml
    ├── icon.ico
    ├── icon.png
    └── src/
        ├── form_main.designer.rs
        ├── form_main.crawform
        ├── form_main.rs
        └── main.rs
```

## Mobile App

Cross-platform mobile application targeting Android and iOS with native touch gestures, responsive layout, and mobile window management.

Platforms: Android, iOS.

Files created for a project named `my_app` (a Cargo workspace with the project inside it):

```text
my_app/
├── Cargo.toml   (workspace)
├── .gitignore
└── my_app/
    ├── Cargo.toml
    └── src/
        ├── form_main.designer.rs
        ├── form_main.crawform
        ├── form_main.rs
        ├── lib.rs
        └── main.rs
```

## Multi-window Desktop

Advanced desktop application with support for multiple native OS windows, dockable viewports, RAD forms, and custom window chrome.

Platforms: Windows, Linux, macOS.

Files created for a project named `my_app` (a Cargo workspace with the project inside it):

```text
my_app/
├── Cargo.toml   (workspace)
├── .gitignore
└── my_app/
    ├── app.rc
    ├── build.rs
    ├── Cargo.toml
    ├── forms/
    │   └── main.crawform
    ├── icon.ico
    ├── icon.png
    └── src/
        ├── app.rs
        └── main.rs
```

## Package / Plugin

Extends CrawRAD IDE with custom component palettes, visual inspectors, code generator backends, and tooling integrations.

Platforms: Windows, Linux, macOS.

Files created for a project named `my_app` (a Cargo workspace with the project inside it):

```text
my_app/
├── Cargo.toml   (workspace)
├── .gitignore
└── my_app/
    ├── Cargo.toml
    ├── plugin.toml
    └── src/
        └── lib.rs
```

## Custom Template

Start from an empty or custom template scaffold with flexible Cargo configuration and customizable project directory layout.

Platforms: Windows, Linux, macOS, WASM.

Files created for a project named `my_app` (a Cargo workspace with the project inside it):

```text
my_app/
├── Cargo.toml   (workspace)
├── .gitignore
└── my_app/
    ├── app.rc
    ├── build.rs
    ├── Cargo.toml
    ├── icon.ico
    ├── icon.png
    └── src/
        ├── app.rs
        └── main.rs
```

## Game

Starts a game as a flow of scenes: Title, Playing and Game Over. Each scene holds entities drawn by Makepad; the keys and the game rules are Rust you write in one file per scene.

Platforms: Windows, Linux, macOS, WebAssembly.

Files created for a project named `my_app` (a Cargo workspace with the project inside it):

```text
my_app/
├── Cargo.toml   (workspace)
├── .gitignore
└── my_app/
    ├── app.rc
    ├── build.rs
    ├── Cargo.toml
    ├── icon.ico
    ├── icon.png
    ├── my_app.crawflow
    └── src/
        ├── game/
        │   ├── flow.rs
        │   ├── mod.rs
        │   ├── playing.rs
        │   └── state.rs
        └── main.rs
```

## Pong

A complete Pong to read and change: Title, Playing and Game Over scenes. Each choice explains the idea behind it — keys read every frame, collisions, the state you own and the condition that ends the match.

Platforms: Windows, Linux, macOS, WebAssembly.

Options (`options` of `project.create`; the default in bold):

- **Players** (`players`): **`two`** Two players, one keyboard (W/S and ↑/↓) · `computer` You against the computer (W/S or ↑/↓). Every frame, OnUpdate asks which keys are held down (ctx.down) and moves the paddles. Against the computer, the right paddle follows the ball itself — a little slower than the ball, so it can be beaten.
- **Points to win** (`win_score`): `3` 3 points · **`5`** 5 points · `7` 7 points · `11` 11 points. The score lives in State, the struct you own. The transition "If someone_won" leaves Playing for Game Over on the frame that function answers true.
- **Ball speed** (`ball_speed`): `slow` Slow · **`normal`** Normal · `fast` Fast. Speeds are constants at the top of playing.rs, ready to change by hand. OnCollide ball × paddle bounces the ball and makes it 5% faster on every hit.

Files created for a project named `my_app` (a Cargo workspace with the project inside it):

```text
my_app/
├── Cargo.toml   (workspace)
├── .gitignore
└── my_app/
    ├── app.rc
    ├── build.rs
    ├── Cargo.toml
    ├── icon.ico
    ├── icon.png
    ├── my_app.crawflow
    └── src/
        ├── game/
        │   ├── flow.rs
        │   ├── game_over.rs
        │   ├── mod.rs
        │   ├── playing.rs
        │   └── state.rs
        └── main.rs
```

## Road Racer

A road racer to read and change: the road is drawn every frame from a few numbers (curve, distance, camera), the traffic is a list you update, and every checkpoint buys time and opens a new region: dusk, ice, desert and night. Each choice explains the idea behind it.

Platforms: Windows, Linux, macOS, WebAssembly.

Options (`options` of `project.create`; the default in bold):

- **Traffic** (`traffic`): `light` Light: a car every few seconds · **`normal`** Normal · `heavy` Heavy: weave through it. The traffic is a Vec of cars in State. Each frame they move forward, the ones you passed are dropped, and new ones are added far ahead. This choice is just how often a new one appears.
- **Time** (`start_time`): **`60`** 60 seconds · `90` 90 seconds · `120` 120 seconds. The clock is a number in State that OnUpdate lowers by ctx.dt every frame. Each checkpoint adds seconds; when it reaches zero, the transition "If time_up" leaves Driving for Finish.

Files created for a project named `my_app` (a Cargo workspace with the project inside it):

```text
my_app/
├── Cargo.toml   (workspace)
├── .gitignore
└── my_app/
    ├── app.rc
    ├── build.rs
    ├── Cargo.toml
    ├── icon.ico
    ├── icon.png
    ├── my_app.crawflow
    └── src/
        ├── game/
        │   ├── driving.rs
        │   ├── finish.rs
        │   ├── flow.rs
        │   ├── mod.rs
        │   └── state.rs
        └── main.rs
```

## Blockchain

A blockchain to learn from, small enough to read in one sitting: wallets that sign, transfers, blocks tied by their fingerprints and the work that finds them. On its screen you mine, pay, and then cheat, to see how the chain finds out. It has no network, and nothing in it is money.

Platforms: Windows, Linux, macOS.

Options (`options` of `project.create`; the default in bold):

- **Work** (`work`): `light` Light: a block in the blink of an eye · **`normal`** Normal: about a second · `heavy` Heavy: long enough to watch it search. A block is accepted when its fingerprint begins with enough zero bits, and the only way to find one is to try numbers. Each bit more is twice the work. That work is what makes it so hard to rewrite an old block.

Files created for a project named `my_app` (a Cargo workspace with the project inside it):

```text
my_app/
├── Cargo.toml   (workspace)
├── .gitignore
└── my_app/
    ├── app.rc
    ├── build.rs
    ├── Cargo.toml
    ├── icon.ico
    ├── icon.png
    └── src/
        ├── form_main/
        │   ├── chain/
        │   │   ├── block.rs
        │   │   ├── hash.rs
        │   │   ├── ledger.rs
        │   │   ├── mod.rs
        │   │   └── wallet.rs
        │   ├── lab.rs
        │   └── view.rs
        ├── form_main.crawform
        ├── form_main.designer.rs
        ├── form_main.rs
        ├── main.rs
        └── test/
            ├── chain/
            │   └── test.rs
            └── lab/
                └── test.rs
```

## GPU with CUDA

A program that uses an NVIDIA card: it draws the Mandelbrot figure with all the cores of the processor and with the card, compares the two point by point, and shows the time each one took. You write the part of the card in a short kernel.cu. With the CUDA Toolkit your changes are translated when the program runs; with only the driver, the translation that comes with it runs; with no card, the processor does it all.

Platforms: Windows, Linux.

Files created for a project named `my_app` (a Cargo workspace with the project inside it):

```text
my_app/
├── Cargo.toml   (workspace)
├── .gitignore
└── my_app/
    ├── app.rc
    ├── build.rs
    ├── Cargo.toml
    ├── icon.ico
    ├── icon.png
    └── src/
        ├── form_main/
        │   ├── compute/
        │   │   ├── card.rs
        │   │   ├── kernel.cu
        │   │   ├── kernel.ptx
        │   │   ├── mod.rs
        │   │   └── processor.rs
        │   ├── lab.rs
        │   └── view.rs
        ├── form_main.crawform
        ├── form_main.designer.rs
        ├── form_main.rs
        ├── main.rs
        └── test/
            ├── compute/
            │   └── test.rs
            └── lab/
                └── test.rs
```
