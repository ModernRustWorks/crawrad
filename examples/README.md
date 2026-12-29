# Examples

Real projects made in CrawRAD: the forms were laid out in the Designer and the
handlers written in Rust. They are grouped by what they teach, not by platform,
because one CrawRAD project runs on several. Open a project folder with **File ›
Open Project…**, or build it from the command line:

```sh
cargo run --manifest-path examples/getting-started/calculator/Cargo.toml
```

## Getting started

| Example | What it shows |
|---|---|
| [calculator](getting-started/calculator/) | 16 buttons wired to click handlers. The display holds the expression, which is evaluated with `*` and `/` before `+` and `-`. |

## Data

| Example | What it shows |
|---|---|
| [contacts](data/contacts/) | A Grid bound to a `Dataset` (an SQL query) on a `Connection` and a `SqliteProvider`. It lists the contacts of the shipped `contacts.db` in name order. There is no code: the form is the whole app. The tutorial [A form that reads a database](../docs/src/tutorials/a-form-that-reads-a-database.md) builds it step by step. |
| [contacts-edit](data/contacts-edit/) | The same contacts table opened in table mode. Click a row and three Edits bound to its fields show it. Insert, Save, Delete and Cancel buttons run dataset actions that write to `contacts.db`. There is no code. The tutorial [A form that edits a database](../docs/src/tutorials/a-form-that-edits-a-database.md) builds it step by step. |
| [home_budget](data/home_budget/) | A finished program: what came into the house and what went out, month by month, with accounts, categories, totals and a chart. It was made in CrawRAD from **New Project** to the installer. Its [README](data/home_budget/README.md) says how to use it and what each part teaches. |
| [time_sheet](data/time_sheet/) | A finished program: a clock for the work being done, the entries of the week and the hours of each project, with a chart, a menu and an export to CSV. It was made in CrawRAD from **New Project** to the installer. Its [README](data/time_sheet/README.md) says how to use it and what each part teaches. |

## Web

| Example | What it shows |
|---|---|
| [web-greeter](web/web-greeter/) | A Web App (WASM) project with one form: type a name, click Greet, and a label greets you. **Run** builds it to WebAssembly and opens it in the browser. The tutorial [Publishing your app for the web](../docs/src/tutorials/publishing-your-app-for-the-web.md) builds it step by step and shows how to serve the page. |

## Games

| Example | What it shows |
|---|---|
| [pong](games/pong/) | A game as a flow of scenes (`pong.crawflow`): Title, Playing and Game Over. Two paddles read the keys every frame, OnCollide bounces the ball, and the condition `someone_won` ends the match. Open the `.crawflow` to see the scenes on the canvas. The Pong template in **New Project** builds the same game from your answers. |
| [dusk_drive](games/dusk_drive/) | A finished game: an arcade race through four regions, with traffic, weather, points, pause and sound. Everything is drawn and heard from code, with no picture or sound file. It was made in CrawRAD from **New Project** to the installer. Its [README](games/dusk_drive/README.md) says how to build and play it. |

## Components

| Example | What it shows |
|---|---|
| [state-properties-makepad](components/state-properties-makepad/) | One form carrying every component that has `enabled`, `visible` or `readonly`, with three buttons that flip each property on all of them at once. If a component does not change when you press one, that is a defect. Its [README](components/state-properties-makepad/README.md) carries the checklist of which of the three each component should honour. |
| [state-properties-egui](components/state-properties-egui/) · [state-properties-slint](components/state-properties-slint/) | The same form for the other two frameworks, because each honours these properties differently. |

## Extensions

| Example | What it shows |
|---|---|
| [formatter](extensions/formatter/) | A reference extension: one `manifest.json` adds a menu entry, a shortcut, an MCP tool and a project template, with no code inside the IDE. |

![The Calculator in the Designer, with the running app beside it](../docs/src/images/examples/calculator-hero.png)

![The Contacts form in the Designer showing design-time rows, with the running app beside it](../docs/src/images/examples/contacts-hero.png)

Every example is checked by `gate.ps1` (clippy, with warnings as errors).
