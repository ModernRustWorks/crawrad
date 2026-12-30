# Write SQL as Rust

A **Dataset** needs no code to show and edit rows. This page is for the other
queries: a report, a search with many fields, an import. **FluentSQL** writes
them with the tables and columns as Rust names, so a wrong name does not
compile, and one query works in SQLite, PostgreSQL, MySQL, SQL Server and Firebird.

## Add it to the project

In the `Cargo.toml` of the project, with the same `rev` as the other CrawRAD
crates there:

```toml
fluentsql = { git = "https://github.com/ModernRustWorks/crawrad", rev = "..." }
fluentsql-portadb = { git = "https://github.com/ModernRustWorks/crawrad", rev = "..." }
```

The tables come from the snapshot of the schema that CrawRAD keeps in the
project:

```rust,ignore
mod schema {
    fluentsql::schema!();
}
```

Without a snapshot, declare the ones you use:

```rust,ignore
mod schema {
    fluentsql::table! { customers { id: Integer, name: Text, city: Text } }
    fluentsql::table! { orders { id: Integer, customer_id: Integer, total: Decimal, paid: Bool } }
}
```

## Ask for rows

```rust,ignore
use fluentsql::prelude::*;
use fluentsql_portadb::Run;
use schema::{customers, orders};

let (c, o) = (customers(), orders());
let owing: Vec<(String, f64)> = select((c.name, o.total))
    .from(o)
    .join(c, c.id.eq(o.customer_id))
    .filter(!o.paid)
    .filter(o.total.gt(100))
    .order_by(o.total.desc())
    .fetch(&engine)
    .await?;
```

The rows come as the types you ask for. Every value is a parameter, so what a
person types is never read as SQL.

`filter` takes an `Option`, and `None` filters nothing. A search form with empty
fields needs no `if`:

```rust,ignore
let city = (!typed.is_empty()).then(|| c.city.contains(typed));
let found = select((c.id, c.name)).from(c).filter(city);
```

## Totals

```rust,ignore
select((c.name, count_rows(), o.total.sum()))
    .from(o)
    .join(c, c.id.eq(o.customer_id))
    .group_by((c.id, c.name))
    .having(o.total.sum().gt(1000));
```

There are also `case`, `exists`, `union` and `with`, and a query of one column can
be used as a value.

## Change rows

```rust,ignore
insert_into(c).row((c.name.to("Ana"), c.city.to(None::<&str>))).run(&engine).await?;
update(c).set(c.city.to("Recife")).filter(c.id.eq(7)).run(&engine).await?;
delete_from(c).filter(c.city.is_null()).run(&engine).await?;
```

An `update` or a `delete_from` without a `filter` is refused. When every row is what
you mean, say `all_rows()`.

To import many rows, `run_batches` splits them as the database needs, inside a
transaction, so all go in or none does:

```rust,ignore
let mut connection = engine.acquire().await?;
let mut change = connection.begin().await?;
insert_into(c)
    .rows(lines.iter().map(|line| (c.name.to(&line.name), c.city.to(&line.city))))
    .run_batches(&mut change)
    .await?;
change.commit().await?;
```

When the row may be there already, say what tells one from another, and what the new
one changes. `or_ignore` leaves the old one as it is:

```rust,ignore
insert_into(p)
    .rows(lines.iter().map(|line| (p.code.to(&line.code), p.price.to(line.price))))
    .or_update(p.code, p.price)
    .run(&engine)
    .await?;
```

The key has to be the primary key or a `unique` of the table.

## Make the tables

A program that brings its own database can make it with the same columns the queries
use:

```rust,ignore
create_table(c)
    .if_absent()
    .column(c.id.define().numbered())
    .column(c.name.define().size(60).required())
    .run(&engine)
    .await?;

create_table(o)
    .if_absent()
    .column(o.id.define().numbered())
    .column(o.customer_id.define().required().refers(c, c.id).when_gone(Gone::Delete))
    .column(o.total.define().digits(12, 2).required())
    .column(o.paid.define().required().default(false))
    .check(o.total.ge(0))
    .run(&engine)
    .await?;

create_index("orders_by_customer", o).on(o.customer_id).if_absent().run(&engine).await?;
```

A column may be `NULL` until it is `required()`. MySQL has no `if_absent` for an index.

When a new version of the program needs another column, `add_column` adds it to a table
that has rows, and there are `change_column`, `rename_column`, `drop_column`,
`rename_table`, `create_view`, `drop_table`, `drop_index` and `drop_view`.

## With Firebird

It is the feature `firebird` of `portadb`, and the address is
`firebird://user:password@host/database`, with an alias of the server or the path of a
file. It is written for Firebird 3 or
newer and proven on Firebird 5, with no `fbclient.dll` on the machine.

Firebird has no `intersect` nor `except`, renames no table, and its indexes go all up or all
down. FluentSQL says so in the error, before the statement leaves the program. A name in the
query is written between quotes, so a table made with `CREATE TABLE CUSTOMERS` is
`CUSTOMERS` in the declaration too; in Rust it may have another name:

```rust,ignore
fluentsql::table! {
    #[name = "CUSTOMERS"]
    customers { #[name = "ID"] id: Integer, #[name = "NAME"] name: Text }
}
```

## See the SQL

```rust,ignore
let statement = query.to_sql(Dialect::Postgres)?;
println!("{} {:?}", statement.sql, statement.params);
```

What a database cannot do is an error that says so, such as a `FULL JOIN` in MySQL.
