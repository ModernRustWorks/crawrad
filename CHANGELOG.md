# Changelog

Notable changes to CrawRAD. Each entry links the issue that tracks it.

## Unreleased

- **FluentSQL**: queries, changes, tables, indexes and views written as Rust, with the tables
  and columns known to the compiler, and the values apart from the SQL. One text in the
  program for SQLite, PostgreSQL, MySQL, SQL Server and Firebird. See *Write SQL as Rust* in the
  manual (#299).
- FluentSQL is a package of its own, with no driver and nothing of CrawRAD in it; the crate
  `fluentsql-portadb` runs its queries through PortaDB (#299).
- PortaDB refuses the address of a database it does not know, which it took for a file of SQLite.
- PortaDB opens **Firebird**, with the feature `firebird` and no library of Firebird on the
  machine. It is proven on Firebird 5 (#299).
- **Firebird in the IDE**: in *Connect to a database*, in the Data Explorer and as *Firebird
  Provider* in the palette. The Grid and the bound controls of a program read and save on it
  (#299).
- A query tab runs `CREATE TABLE` and `CREATE VIEW`, which were refused because the table was
  not there yet, and the tree shows the new table. The first query of a tab, the sample of a
  table and the migrations of PortaDB are now right on SQL Server, which has no `LIMIT` (#299).
- PortaDB runs `CREATE VIEW`, `PROCEDURE`, `FUNCTION`, `TRIGGER` and `SCHEMA` on SQL Server,
  which refused them.

## 1.0.0 — draw the screen, write the Rust, publish the program

The first version meant for real work. Before it was called 1.0, finished programs
were made with it from beginning to end: a house budget, a time sheet for the desktop
and one for the phone, a racing game, Pong, and a video studio. What each of them
showed was fixed here. Five are open source in
[crawrad-demos](https://github.com/ModernRustWorks/crawrad-demos).

### Where a program runs

- **Android**: run on a device or an emulator, with the device's log in the IDE, touch,
  the phone's keyboard, screens that follow the size, and **Publish for Android**, an
  `.apk` with the icon and the version of the program.
- **Web**: the page reloads when the project is saved, builds show their steps, and a
  project is published as a plain folder.
- **Desktop**: **Publish** gathers the program and everything it needs in a folder that
  runs on another computer, and on Windows makes an installer too. The SQLite file a form
  opens goes with it, and a new version keeps the rows of the person. One project can build
  for the desktop and for the web.
- **Run** of a console program shows it in the Terminal, where it also reads what is typed;
  what it wrote appeared nowhere. Under the debugger, with a breakpoint set, its last lines
  are in the **Run and Debug** panel. Off Windows a new terminal opens with `bash`.
  The first terminal can be closed, as the others, and a click in one selects nothing.
- **Run** on the web: the page no longer stays blank when the browser sends its request in
  pieces, or with many cookies of this address.
- The first **Run** of a program with a database no longer stops the window while the crates of
  CrawRAD are downloaded: that is now part of the build, with its progress.
- The palette, the Object Inspector and the sizes follow the platform chosen.
- A publish that fails in the middle leaves the last one whole, and the next goes in.

### Designing

- After a crash the IDE offers back the forms that were not saved, as it does with the code.
- The report of a crash keeps the first failure, which holds the cause, and not only the one
  that came right after it.
  An agent is told when a form waits to be saved.
- The designer draws the components as the program does, with one palette for both.
- Every box has the same outline, in the designer and in the program: the line of a text
  field came out a third as strong as the one of a list.
- Forms inside a panel, forms with no frame, panels and cards with their own border,
  pictures, live drawing on a `PaintBox`, menus edited in place, popup menus.
- Every boxed field has a floating label. Fonts have faces. Every icon is drawn by
  CrawRAD, so none can go missing.
- Forms and the texts of the code are translated, and the program changes language.
- A program remembers its window; controls follow their panel and can move at run time.

### Data

- **Data Explorer**: connections, tables, a query tab, and cells edited in place.
- A dataset keeps its typed fields in the form, with labels, formats, masks and events.
- PostgreSQL, MySQL / MariaDB, SQL Server and SQLite, with SQL checked at compile time
  against a snapshot of the schema.
- PostgreSQL over TLS, as the servers in the cloud ask for.
- A Grid and the bound controls read and save on any of them. **Generate** adds the driver
  that the provider on the form needs.
- What a form shows of a record follows the row picked in the Grid at once, by the mouse or
  by the arrow keys, and a cell saved with Enter shows its new text.
- A text with accents written inside a statement reaches the database as it was typed,
  and a colon inside a quoted name is not taken for a parameter.
- Every type of column is read, in a row and in a typed row alike: in PostgreSQL,
  `numeric` with all its digits, dates and times, `uuid`, `json`, `interval` and
  enumerations; in MySQL, `json`, and a `decimal` of any size.
  An exact decimal can be asked for as `f64`.
- A query can run in a task of its own, which a web server needs.
- When the server hangs up or is started again, the program finds it again by itself.
- What is saved after a transaction that failed is saved: it could go into the one that
  was never confirmed.
- A record that was saved, on a line cut before the answer, is not saved twice.

### Games

- **Game**, **Pong** and **Road Racer** in New Project. Scenes and transitions are drawn
  on a canvas, scenes are edited with the mouse and in the Object Inspector, and there
  is sound.

### Code, build and debugger

- **Source control**: changes, commit, branches, push and pull, history with its graph,
  who last touched a line, and conflicts settled in the editor.
- **A terminal** with several shells and a split.
- **The debugger comes with the IDE** on the three systems, and shows texts, lists and
  variables of programs built with the newest Rust.
- The `[lints]` table, a Fix on each finding, rules of a team, SARIF analyzers, and
  `crawrad lint` with a baseline for CI.
- Templates of your own and a public gallery, whose list stays when there is no network.
  Colour schemes for the editor, with a light one.
- A panic's trace shows your frames first.
- Quick Open says the folder of two files of the same name.
- In a project of many forms the IDE answers at once: each time the Explorer was drawn, the
  code of every form was written again. Saving and generating are four times faster there.
- An error mended in another file leaves the Problems panel, also when the tab was left and
  opened again.
- A form, a source or a `Cargo.toml` is written whole or stays as it was, also when the
  disk is full or the computer stops.
- **Cancel** always ends a build or a clone, with every program it started: a child born at
  that moment could keep it in *Stopping...*.
- The IDE no longer stops when the text under the pointer is changed by an agent, or by the
  file read again, before the pointer's card opens.

### Agents

- An agent sees the IDE's window on the three systems
  ([#564](https://github.com/ModernRustWorks/crawrad/issues/564)).
- The MCP server reaches the designer, the code, the data, the games, source control
  and publishing, and an answer says what the IDE shows.
- An agent reads and presses the rows of the lists in every dialog: what to recover, the
  files of Quick Open, the pages of the options, templates, images and actions.
- To an agent, the diagnostics of a build say each error once and where it is; a new file
  under `src` goes into the project, and one that is refused leaves nothing behind.
- The chat works with any agent that speaks ACP.

### Known limits

- The Windows installer is not signed yet, so Windows asks for a confirmation.
- iOS is in the list of targets, and no program was proved on it yet. It needs a Mac with
  Xcode; there is no Run nor Publish for it.
- Android was proved on emulators of a phone and of a tablet.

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

## What comes next

The plan is in [ROADMAP.md](ROADMAP.md).
