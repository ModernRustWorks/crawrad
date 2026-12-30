# Work with the records of a Dataset

The tutorial [A form that edits a database](../tutorials/a-form-that-edits-a-database.md)
shows a form that needs no code. This page is for what comes next: other
controls over a field, only some of the rows, and what your code can ask of a
Dataset. All of it is for Makepad projects.

## Show a field in a control

In the control's **Data** category set **Dataset** and **Field**:

| Control | Shows the field in | Good for |
|---|---|---|
| Edit | its text | texts and numbers |
| CheckBox | its check | yes or no |
| ComboBox | the item chosen | one of a list |
| DateTimePicker | its date | a date kept as `YYYY-MM-DD` |

To show the records themselves, give the **Dataset** to a Grid. With Fields in
the Dataset, the columns are its visible ones, with their **DisplayLabel** and
**DisplayFormat**: `#,##0.00` for an amount, `dd/mm/yyyy` for a date.

What the person types in a control, or in a cell of the Grid, starts changing
the record: the actions with the **Post** and **Cancel** operations become
available, and a Grid saves the row on Enter. Set **AutoEdit** of the Dataset to
False when a record may only be changed after `edit()`, and **ReadOnly** of a
control that only shows.

## Show only some rows

With **Table** set, the Dataset has two more properties, and the rows can
still be changed:

- **Filter**: a condition, as SQL writes it after `WHERE`;
- **OrderBy**: the columns that give the order, as after `ORDER BY`.

A `:name` in the Filter or in the **SQL** is a value your code gives:

```rust,ignore
// Filter: day >= :start AND description LIKE :search
self.dst1.set_param("start", "2026-12-01");
self.dst1.set_param("search", format!("%{}%", self.edt_search.text));
```

The rows on screen follow the value. When your code writes to the database by
itself, call `self.dst1.refresh()` to read them again.

## Read a database server

The same form works on PostgreSQL, MySQL, SQL Server and Firebird. Place the provider of
the server, set it as the **Provider** of the Connection, and write the address
in **Url**: `postgres://user@host:5432/shop`, `mysql://user@host:3306/shop`,
`mssql://user@host:1433/shop` or `firebird://user@host:3050/shop.fdb`. **Generate** adds the driver to the project.

- The rows are read once, and the Grid sorts, filters and adds up its own copy:
  for a table with very many rows, use **Filter** or **SQL** to bring what the
  person needs. `refresh()` reads them again.
- A change is saved on the server at once, in the row with that primary key. A
  table with no primary key can be read, and not changed.
- In a **SQL** of PostgreSQL, MySQL or SQL Server an exact decimal
  (`numeric(10,2)`) comes as text, with all its digits. Convert it in the query,
  as in `CAST(total AS double precision)`, for the Grid to sort it and add it up
  as a number.

- Firebird keeps the names of tables and columns in capitals, unless they were
  created in quotes: write `NAME`, and not `name`, in **Table** and in the
  bindings.

## Name the fields

Click the **···** button of the Dataset's **Fields** and add the fields you
use. Your code then reads and writes them by name:

```rust,ignore
let who = self.dst1.name.text();
self.dst1.city.set_text("Lyon")?;
```

Three events of each field change its text on the way:

- **OnGetText**, from the database to the screen;
- **OnSetText**, from the screen to the database, so `12,50` can become `12.50`;
- **OnValidate**, which refuses a value with a reason. `self.dst1.city.error()`
  gives the reason while the field is refused, to show it beside the control.

`self.dst1.state()` says whether the record is only read (`DatasetState::Browse`), edited
(`Edit`) or a new one (`Insert`), for a button that makes sense in one of them only.

`self.dst1.rows()` gives every record, for a chart or a sum:

```rust,ignore
for row in self.dst2.rows() {
    println!("{} {}", row["category"], row["total"]);
}
```

## Insert, save and delete from your code

`insert()`, `edit()`, `post()`, `cancel()` and `delete()` do what an action with
the same **Dataset Operation** does. The work is done when your event ends, so
a question comes first with a **MessageDialog**:

```rust,ignore
fn btn_delete_click(&mut self) {
    self.dlg_delete.execute();
}

fn dlg_delete_close(&mut self) {
    if self.dlg_delete.modal_result == ModalResult::Yes {
        self.dst1.delete();
    }
}
```

## Know what happened

| Event of the Dataset | When |
|---|---|
| **OnNewRecord** | a new record started: fill what it starts with |
| **OnDataChange** | the rows were read, or another record or value is shown |
| **OnAfterPost** | a record was saved |
| **OnAfterDelete** | a record was deleted |
| **OnError** | the database refused, with its message. Without this event the message is shown in a box |

## Create the tables

An installed program finds no database on the computer of who installed it.
Create it in the form's **OnCreate**, in a folder where that person may write:

```rust,ignore
use crawrad_binding::PortaDbBridge;
use crawrad_runtime::data_dir::data_dir;

const STEPS: [(&str, &str); 1] = [(
    "contacts",
    "CREATE TABLE contacts (id INTEGER PRIMARY KEY, name TEXT NOT NULL)",
)];

fn form_main_create(&mut self) {
    let file = data_dir("My Contacts").join("contacts.db");
    self.conn1.url = format!("sqlite:{}", file.display());
    if let Err(why) = PortaDbBridge::migrate(&self.conn1.url, &STEPS) {
        self.lbl_error.text = why;
    }
}
```

Each step runs once in each database. For the next version of the program, add
a step at the end of the list and leave the others as they are.
