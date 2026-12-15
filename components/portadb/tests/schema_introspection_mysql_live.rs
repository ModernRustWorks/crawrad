//! The schema of a REAL MySQL server, read the way the IDE's probe reads it
//! (#154). Ignored by default: it needs `PORTADB_MYSQL_URL`.
//!
//! It exists because MySQL 8 names `information_schema`'s columns in capitals
//! and sends them as binary strings: reading them as `table_name` text failed
//! on every row, silently, and the snapshot came back with no table at all.

#![cfg(feature = "sqlx-mysql")]

use portadb::{ConnectOptions, DataType, Engine, SchemaInspector, params};

#[tokio::test]
#[ignore = "needs a MySQL server: set PORTADB_MYSQL_URL"]
async fn a_real_mysql_schema_lists_its_tables_and_columns() {
    let Ok(url) = std::env::var("PORTADB_MYSQL_URL") else {
        return;
    };
    let engine = Engine::connect(&ConnectOptions::new(&url))
        .await
        .expect("connect");
    let table = format!("schema_probe_{}", std::process::id());
    engine
        .execute(
            &format!(
                "CREATE TABLE `{table}` (id INT PRIMARY KEY, name VARCHAR(40) NOT NULL, price DECIMAL(10,2))"
            ),
            &params![],
        )
        .await
        .expect("create table");

    let tables = SchemaInspector::inspect_tables(&engine)
        .await
        .expect("tables");
    let schema = SchemaInspector::inspect_table_schema(&engine, &table)
        .await
        .expect("columns");
    engine
        .execute(&format!("DROP TABLE `{table}`"), &params![])
        .await
        .expect("drop table");

    assert!(tables.contains(&table), "the table is listed: {tables:?}");
    let columns: Vec<(&str, DataType, bool, bool)> = schema
        .columns()
        .iter()
        .map(|c| (c.name.as_str(), c.data_type, c.nullable, c.primary_key))
        .collect();
    assert_eq!(columns.len(), 3, "{columns:?}");
    assert_eq!(columns[0].0, "id");
    assert!(columns[0].3, "MySQL says which column is the key");
    assert_eq!((columns[1].0, columns[1].2), ("name", false));
    assert_eq!((columns[2].0, columns[2].2), ("price", true));
}
