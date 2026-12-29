# Time sheet

A small data program, finished: a clock for the work being done, the entries of
the week, and what each project took of the hours planned for it. It was made in
CrawRAD from **New Project** to the installer.

![A week in Time sheet](time_sheet.jpg)

## Run it

Open this folder with **File › Open Project…** and press **Run**, or:

```sh
cargo run --release --manifest-path examples/data/time_sheet/Cargo.toml
```

There is no database to install. The first start creates `time_sheet.db`, with
three projects, in the data folder of the user: on Windows it is
`%LOCALAPPDATA%\Time Sheet`. Delete the file to start again.

## Use it

- Say what you are working on, choose the project and press **Start**. **Stop**
  saves the time as an entry. The clock goes on if the program is closed.
- **New entry** writes one by hand. The time may be typed `1:30`, `1.5` or `45m`.
- `<` and `>` go to another week, and the list on the right shows one project.
- **Projects** in the menu opens the projects: their names, their colours and the
  hours planned for a week. A new name is followed by the entries that had the old.
- **File › Export the week** writes a CSV file for a spreadsheet.

## What it shows

| In the form | What it teaches |
|---|---|
| `ds_entries` | A Dataset of a query with parameters (`:start`, `:end`, `:project`) that is also edited, inserted and deleted |
| The field `minutes` | `OnGetText`, `OnSetText` and `OnValidate`: minutes in the database, `1:30` on the screen, and a reason when the text is no time |
| `acl1` and the menu | Actions with shortcuts that a menu and a button share |
| `tmr_clock` | A Timer that is only on while the clock runs |
| `pbx_days` | A chart drawn in `OnPaint` |
| `dlg_delete`, `dlg_export`, `toast1` | A question, the window that saves a file, and a short message |
| `form_projects` | A second form over the first, and `OnActivate` when it closes |

The code is short, and each file does one thing:

| File | What it has |
|---|---|
| `form_main.rs`, `form_projects.rs` | The events, one call each |
| `form_main/view.rs`, `form_projects/view.rs` | What the screens show and do |
| `form_main/sheet.rs` | Weeks, times and the CSV, with their tests in `test/sheet/` |
| `form_main/store.rs` | The database: where it is, how it is created and the clock that runs |
