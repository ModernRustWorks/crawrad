# Changelog

Notable changes to CrawRAD. Each entry links the issue that tracks it.

## 0.1.4 — the icons, and the check that was missing

0.1.3 was built and never published: it has everything below, and two icon
defects that have been public since v0.1.0. Finding them one hour before
publishing is what this version is about.

- **The AppImage shipped with no icon.** `installer/linux/package.sh` copied a
  `crawrad.png` that has never existed in the repository, and the failure was
  swallowed by `2>/dev/null ||` — so the build printed `warning: no crawrad.png
  icon` in the middle of a forty-minute log and reported success. The icon is
  now derived from `crates/crawrad-ide/crawrad.ico`, the only icon of record,
  and a missing one is fatal. Proved in a Linux container, in the finished
  artifact: the AppImage carries a `.DirIcon` that is a 256x256 PNG
  ([#147](https://github.com/ModernRustWorks/crawrad/issues/147)).
- **The macOS app had no icon at all, and nothing could say so.**
  `Contents/Resources` was created and left empty, and the generated
  `Info.plist` named no icon — so there was no step that could fail. The
  `.icns` is now built from the same `.ico`, with the retina slots that keep an
  icon from looking soft, and macOS's own `sips` reads the container back
  before the disk image is made
  ([#173](https://github.com/ModernRustWorks/crawrad/issues/173)).
- **The release now checks what it built.** On a tag, every package the
  platform owes must be present and over a 1 MiB floor, the AppDir must carry
  its `.DirIcon`, and the `.app` must name an icon that is really in
  `Resources`. Both defects above shipped twice under a green pipeline; this
  refuses the upload instead of writing a line in a log
  ([#174](https://github.com/ModernRustWorks/crawrad/issues/174)).

Nothing else changed for users: the IDE in 0.1.4 is the IDE that 0.1.3 built.

### Still not proved, and said here rather than found later

The suite proves the `.icns` container; what proves the icon **draws** on a Mac
is a human looking at a Mac. The `.dmg` is not signed or notarized, so macOS
refuses to open it until the user allows it by hand. The Windows zip has never
had a smoke test. These live in `engineering/PORTOES-HUMANOS.md`, section 0.

## 0.1.3 — the release that actually ships

0.1.2 was tagged and never published: all three installer jobs died in the
`Bundle` step, so no draft was ever created. This version carries everything
listed under 0.1.2 below — nothing in it was lost — plus the fixes to the
release pipeline itself, and one thing that is new to users.

- **A Microsoft Store package.** The release now builds
  `CrawRAD-<version>-windows-x64.msix` beside the installers. The script that
  assembles it was already written and complete; nothing ever ran it
  ([#149](https://github.com/ModernRustWorks/crawrad/pull/149)).
- **The third-party notice listed packages CrawRAD does not ship.** It was
  built from the whole resolved dependency graph, which `cargo metadata`
  populates with dev-dependencies, so it declared crates that only the test
  suite pulls in — and stopped on a GPL crate reached through a
  dev-dependency, which is what killed the 0.1.2 bundle. It now walks only the
  graph the shipped binaries are built from
  ([#146](https://github.com/ModernRustWorks/crawrad/pull/146)).
- **The Slint gate failed on a restored CI cache**, not on anything in the
  code: the style the gate resolved to depended on what the cache happened to
  hold. It is now pinned
  ([#148](https://github.com/ModernRustWorks/crawrad/pull/148)).

## 0.1.2 — the beta catches up

110 commits since 0.1.1. The published build predates the single tab strip, so
this release is mostly about the IDE behaving the way it looks like it should.

- **One tab per form.** The strip shows a form once, with its loose files after
  it, instead of a separate tab for the designer and the code
  ([#13](https://github.com/ModernRustWorks/crawrad/issues/13)).
- **File › Recent**, the submenu of recent projects
  ([#14](https://github.com/ModernRustWorks/crawrad/issues/14)).
- **Visible, Enabled and ReadOnly actually reach the screen.** They were
  partly decorative: a disabled control still took clicks and still accepted
  the call, a disabled text input was emitted as read-only so it kept focus,
  and ReadOnly was conflated with Disabled — it now keeps the caret and refuses
  the edit instead of greying the control out. A bound control is read-only in
  Browse and writable only in Edit or Insert
  ([#41](https://github.com/ModernRustWorks/crawrad/issues/41),
  [#46](https://github.com/ModernRustWorks/crawrad/issues/46),
  [#67](https://github.com/ModernRustWorks/crawrad/issues/67),
  [#82](https://github.com/ModernRustWorks/crawrad/issues/82),
  [#127](https://github.com/ModernRustWorks/crawrad/issues/127),
  [#130](https://github.com/ModernRustWorks/crawrad/issues/130)).
- **The Stop button stops what Run started.** It could start something it could
  not then stop.
- **The designer shows itself.** Placing a component from the catalogue left
  the designer hidden.
- **The splash shows a version you can read** — the splash itself never
  appeared.
- **Addons install from a catalogue**, each one verified by sha256 before it is
  trusted ([#122](https://github.com/ModernRustWorks/crawrad/issues/122)), and
  the `/` palette now finds commands you wrote on disk rather than only those
  compiled into the binary
  ([#121](https://github.com/ModernRustWorks/crawrad/issues/121)).
- **Editor.** Completion after `self` offers the form's own components
  ([#31](https://github.com/ModernRustWorks/crawrad/issues/31)); a completion
  that times out no longer leaves the IDE waiting
  ([#28](https://github.com/ModernRustWorks/crawrad/issues/28)); renaming an
  event handler renames it in your unit and opens the editor there
  ([#113](https://github.com/ModernRustWorks/crawrad/issues/113)).
- **Object Inspector** offers Slint's own properties
  ([#17](https://github.com/ModernRustWorks/crawrad/issues/17)), shows a text
  cursor on editable fields, and drops the splitter cursor when the pointer
  leaves ([#115](https://github.com/ModernRustWorks/crawrad/issues/115)).
- **Components.** One control is one surface again — the ColorBox was drawing
  as two colours; Pagination was showing four of its seven buttons; a ListView
  given items drew an empty box because nothing gave it columns
  ([#85](https://github.com/ModernRustWorks/crawrad/issues/85)); a RadioGroup
  squeezed into half its height stacked its options
  ([#70](https://github.com/ModernRustWorks/crawrad/issues/70)); the SpinEdit's
  two arrows sit side by side; the date field stopped being a box inside a box
  ([#86](https://github.com/ModernRustWorks/crawrad/issues/86)).
- **The IDE opens on a machine with no GPU.** Where Direct3D 11 hardware is
  unavailable it falls back to WARP, the software rasterizer built into
  Windows. A machine reporting no display adapter at all -- a headless VM, a
  container, a server with the GPU disabled -- used to die before reaching
  that fallback ([#90](https://github.com/ModernRustWorks/crawrad/issues/90)).
- **The project you get is yours.** A generated project no longer links the
  runtime of the IDE that created it
  ([#45](https://github.com/ModernRustWorks/crawrad/issues/45)), and it states
  which generator wrote it.
- **Datasets grew a typed field model** — each field has a type and says
  whether it admits NULL, and that type now reaches the IDE instead of only
  the column's name ([#126](https://github.com/ModernRustWorks/crawrad/issues/126)).

### Not at parity yet

Makepad is the reference target. Slint and Egui generate code that compiles and
passes the project's own gates, but their runtimes are not at Makepad's level —
Slint's especially. Work concentrates on one target at a time from here.

## 0.1.1 — fixes

- **First start:** the buttons of the Environment Check (install, cancel) answer the mouse again — in 0.1.0 they ignored clicks, so the check could not be completed. The same fix reaches the Form Check and Notes dialogs.
- **macOS:** the file watcher ignores `target/` also under the real path of a temporary or symlinked folder (`/private/var/...`), so build output no longer floods the IDE.
- **Keymap:** the default scheme is "Modern" everywhere, and keyboard shortcuts use the platform's primary key (Cmd on macOS).

## 0.1.0 — first public release (beta)

CrawRAD's first public release: a visual RAD IDE for Rust. Design a form, write
its events, and get an ordinary Rust project you own. The full list is in
[ROADMAP.md](ROADMAP.md) under **Today**. The highlights:

- **Visual designer.**
  - Form Designer and Object Inspector with typed property editors.
  - Visual form inheritance.
  - A form checker with one-click fixes.
  - The Sizes and Translations tabs.
- **51 components.** A Data Grid bound to a real table at design time, a Dataset on CrawRAD's own data engine, and your own components with no restart.
- **Code editor.**
  - rust-analyzer: completion, hover, code actions and diagnostics.
  - Code templates.
  - Local file history with diff and restore.
  - Notes kept outside the source.
- **Build, run and test.**
  - A build window with a real Cancel.
  - Desktop and WebAssembly runs.
  - Your app's panics in the Problems panel.
  - A Tests panel.
  - Seven project templates.
- **AI and automation.** An MCP server that drives the whole IDE, and a chat that sees the form and the selection.
- **The user manual:** [isaquepinheiro.com.br/crawrad/manual](https://isaquepinheiro.com.br/crawrad/manual/).

## Planned — after the beta

These features are decided and tracked, and they are scheduled for after the beta.

- **Game projects** ([#161](https://github.com/ModernRustWorks/crawrad/issues/161)).
  - **File › New › Game**: design the game's flow (scenes, states, the loop, events) on a canvas.
  - CrawRAD generates readable Rust game code from that flow.
- **Python with Rust** ([#166](https://github.com/ModernRustWorks/crawrad/issues/166)).
  - A project template for Python extensions written in Rust (PyO3 + maturin).
  - Python as a first-class language in the editor, with project environments through `uv`.
  - A `PythonScript` component. A build option chooses whether the app ships its own Python.
- **An open code editor** ([#165](https://github.com/ModernRustWorks/crawrad/issues/165)).
  - Any language that has a language server, through installable **language packages**: the server, highlighting, formatter and snippets.
  - Rust becomes the first package, then Python, HTML/CSS/JS for WebAssembly projects, TOML and Markdown.
- **Editor colour schemes** ([#164](https://github.com/ModernRustWorks/crawrad/issues/164)).
  - Ready-made schemes, chosen like the keymap schemes.
  - Colours grouped by token type, overridable per language.
  - Schemes can be edited, exported and imported.
- **Git inside the IDE** ([#153](https://github.com/ModernRustWorks/crawrad/issues/153)).
  - A source control panel (stage, commit, amend) and changed lines marked in the editor's gutter.
  - Branches, fetch/pull/push, history and blame, and conflict resolution in the editor.
  - The chat agent can do all of it through MCP.
- **A docked terminal** ([#168](https://github.com/ModernRustWorks/crawrad/issues/168)).
  - The human's terminal panel inside the IDE, on `alacritty_terminal`, drawn by CrawRAD itself.
  - Several tabs, a shell chosen in the options, and drivable by the chat agent.
- **Installable project templates** ([#160](https://github.com/ModernRustWorks/crawrad/issues/160)).
  - **New Project › Other…** lists every template in a category tree, with a folder-structure preview.
  - A template is a package with metadata and wizard options. It can be installed from a Git URL, crates.io or a folder, and an open project can be saved as a template.
  - A public gallery offers ready skeletons, e.g. Axum MVC or MVVM, desktop MVC, CLI.
- **Code Quality: custom lints** ([#167](https://github.com/ModernRustWorks/crawrad/issues/167)).
  - One page for Rust and Clippy lints, written to the `[lints]` table of `Cargo.toml` so `cargo` and CI obey the same settings.
  - Custom rules from the team, a company or a component package: declarative patterns, or analyzers in their own process.
  - Findings in the editor and the Problems panel with quick fixes, a baseline for old projects, profiles, and `crawrad lint` for CI.
