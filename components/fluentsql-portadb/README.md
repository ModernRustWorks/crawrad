# fluentsql-portadb

Runs the queries of [`fluentsql`](https://crates.io/crates/fluentsql) through [`portadb`](https://crates.io/crates/portadb). The connection says which database it is, and the query is written for it:

```rust
use fluentsql::prelude::*;
use fluentsql_portadb::Run;

let c = customers();
let here: Vec<(i64, String)> = select((c.id, c.name))
    .from(c)
    .filter(c.city.eq("Recife"))
    .fetch(&engine)
    .await?;
```

It runs on an engine, a connection or a transaction. `run` makes a change and counts the rows, and `run_batches` splits an insert of any size as the database needs.

## Licence

MIT or Apache-2.0, as you choose.
