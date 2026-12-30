# fluentsql

SQL written as Rust. The tables and columns are names the compiler and the editor know, the values are always parameters, and one query is written for every database.

```rust
use fluentsql::prelude::*;

mod schema {
    fluentsql::schema!(); // the tables of the project's schema snapshot
}
use schema::{customers, orders};

let (c, o) = (customers(), orders());
let owing = select((c.name, o.total))
    .from(o)
    .join(c, c.id.eq(o.customer_id))
    .filter(!o.paid)
    .filter(o.total.gt(100))
    .order_by(o.total.desc())
    .limit(20);

let statement = owing.to_sql(Dialect::Postgres)?; // `sql` and `params`
```

- **A wrong name does not compile**, and neither does a text against a number.
- **No value is written in the SQL** of a query or a change. Each one is a parameter, whoever typed it. Only what makes a table has its defaults and checks in the text, for no database takes a parameter there.
- **An empty field filters nothing**: `filter` takes an `Option`, so a search form is a list of `filter`s.
- **What a database cannot do is an error that says so**, never SQL that is almost right.
- **It writes SQL and nothing else**, and depends on no driver: the text and the parameters go to the library you already use.

## Running it

`to_sql` takes the database and gives the text it reads, with the values in the order of the placeholders. With `rusqlite`, for one:

```rust
let statement = owing.to_sql(Dialect::Sqlite)?;
let values = statement.params.iter().map(|value| match value {
    Value::Integer(v) => rusqlite::types::Value::from(*v),
    Value::Real(v) => (*v).into(),
    Value::Text(v) => v.clone().into(),
    Value::Bool(v) => (*v).into(),
    Value::Bytes(v) => v.clone().into(),
});
let mut query = connection.prepare(&statement.sql)?;
let mut rows = query.query(rusqlite::params_from_iter(values))?;
```

SQLite, PostgreSQL, MySQL, SQL Server and Firebird 3 or newer (proven on 5). The tests run the same queries on the five and expect the same answers.

## The tables

`schema!()` reads `fluentsql-schema.json`, beside `Cargo.toml`, so no database is needed to compile:

```json
{
  "version": 1,
  "dialect": "postgres",
  "tables": {
    "customers": { "columns": [{ "name": "id", "type": "integer" }, { "name": "name", "type": "text" }] }
  }
}
```

The dialect is `sqlite`, `postgres`, `mysql`, `mssql` or `firebird`. The [CrawRAD](https://github.com/ModernRustWorks/crawrad) IDE takes the snapshot from the database.

Without one, the tables are declared by hand:

```rust
fluentsql::table! {
    customers { id: Integer, name: Text, birth: Date }
}
```

## Making the tables

`create_table`, `create_index`, `create_view` and the changes to a table use the same columns, so what is made is what the queries are checked against:

```rust
create_table(o)
    .if_absent()
    .column(o.id.define().numbered())
    .column(o.total.define().digits(12, 2).required())
    .column(o.paid.define().required().default(false))
    .check(o.total.ge(0));
```

`insert_into(..).or_update(key, columns)` changes a row that is there already, and `or_ignore(key)` leaves it.

## Totals, choices and queries inside others

```rust
let late = with("late", select((o.customer_id, o.total.sum().alias("total")))
    .from(o)
    .filter(!o.paid)
    .group_by(o.customer_id)
    .having(count_rows().ge(2)));
let total = late.column::<Decimal>("total");

select((c.name.upper(), total, case::<Text>().when(total.ge(1000), "call").otherwise("write")))
    .from(c)
    .join(&late, late.column::<Integer>("customer_id").eq(c.id))
    .filter(exists(select(o.id).from(o).filter(o.customer_id.eq(c.id))));
```

A query of one column is a value: compare with it, look in it with `is_in`, or select it with `value()`. `union`, `union_all`, `intersect` and `except` put queries together, in the order they are written. The functions say the same thing in every database: `length` counts characters, `avg` of whole numbers has its decimals, `year` works where there is no `YEAR`.

A tree, a chain, a list of parts made of parts: `with_recursive` begins with the rows of a query, and finds the next ones from those it found last.

```rust
let team = with_recursive(
    "team",
    select((p.id, constant::<Integer>(0).alias("level"))).from(p).filter(p.boss_id.is_null()),
    |team| {
        let level = team.column::<Integer>("level");
        select((p.id, level + 1))
            .from(p)
            .join(team, team.column::<Integer>("id").eq(p.boss_id))
            .filter(level.lt(20))
    },
);
```

The columns have the names and the types of the first query, down to the size of a text in SQL Server. A circle has no end: say yours, as the level does here. MySQL stops by itself after 1000 rounds and SQL Server after 100, with an error.

## Changing rows

```rust
insert_into(c).rows(people.iter().map(|p| (c.name.to(&p.name), c.city.to(p.city.as_deref()))));
update(c).set(c.city.to("Recife")).filter(c.id.eq(7));
delete_from(c).filter(c.city.is_null());
```

An `update` or a `delete_from` with no filter is refused: the one that is meant to reach every row says `all_rows()`. An insert of more rows than the database takes at once is split by `to_batches`: run them in one transaction.

## Licence

MIT or Apache-2.0, as you choose.
