# Write SQL as Rust

A **Dataset** needs no code to show and edit rows. This page is for the other
queries: a report, a search with many fields, an import. **FluentSQL** writes
them with the tables and columns as Rust names, so a wrong name does not
compile, and one query works in SQLite, PostgreSQL, MySQL and SQL Server.

## Add it to the project

In the `Cargo.toml` of the project, with the same `rev` as the other CrawRAD
crates there:

```toml
fluentsql = { git = "https://github.com/ModernRustWorks/crawrad", rev = "...", features = ["portadb"] }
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
use fluentsql::portadb::Run;
use fluentsql::prelude::*;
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

## See the SQL

```rust,ignore
let statement = query.to_sql(Dialect::Postgres)?;
println!("{} {:?}", statement.sql, statement.params);
```

What a database cannot do is an error that says so, such as a `FULL JOIN` in MySQL.
