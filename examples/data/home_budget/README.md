# Home budget

A small data program, finished: what came into the house and what went out,
month by month. It was made in CrawRAD from **New Project** to the installer.

![The month of December in Home budget](home_budget.jpg)

## Run it

Open this folder with **File › Open Project…** and press **Run**, or:

```sh
cargo run --release --manifest-path examples/data/home_budget/Cargo.toml
```

There is no database to install. The first start creates `home_budget.db`, with
two accounts and seven categories, in the data folder of the user: on Windows it
is `%LOCALAPPDATA%\Home Budget`. Delete the file to start again.

## Use it

- **New entry**, fill in the card, **Save**. An amount may be typed `152.40` or
  `152,40`.
- Click a row to see it in the card, change it there and **Save**, or delete it.
- `<` and `>` go to another month. The search looks at the description and at
  the category.
- **Accounts and categories** opens the lists the drop-downs offer. Click
  the name chosen, or type over it, to change it; Enter saves.

## What it shows

| In the form | What it teaches |
|---|---|
| `ds_entries` | A Dataset of a table, with a Filter that has parameters (`:start`, `:end`, `:search`) and Fields that say the label and the format of each column |
| The Entry card | Edit, ComboBox and DateTimePicker bound to the fields of a record |
| `ds_totals`, `ds_spent` | Datasets of a query: the sums of the month |
| `pnt_spent` | A chart drawn in `OnPaint` |
| `dlg_delete` | A question before a record is deleted |
| `form_lists` | A second form, opened over the first |

The code is short, and each file does one thing:

| File | What it has |
|---|---|
| `form_main.rs`, `form_lists.rs` | The events, one call each |
| `form_main/view.rs`, `form_lists/view.rs` | What the screens show and do |
| `form_main/budget.rs` | Months and money, with their tests in `test/budget/` |
| `form_main/store.rs` | The database: where it is and how it is created |
