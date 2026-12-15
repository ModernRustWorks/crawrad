//! The schema of a real SQL Server instance, read the way the IDE's probe reads it.
//! Ignored by default: it needs `PORTADB_MSSQL_URL`.

#![cfg(feature = "mssql")]

use portadb::{ConnectOptions, DataType, Engine, SchemaInspector, params};

#[tokio::test]
#[ignore = "needs a SQL Server: set PORTADB_MSSQL_URL"]
async fn a_real_sqlserver_schema_lists_its_tables_and_columns() {
    let Ok(url) = std::env::var("PORTADB_MSSQL_URL") else {
        return;
    };
    if url.trim().is_empty() {
        return;
    }

    let engine = Engine::connect(&ConnectOptions::new(&url))
        .await
        .expect("connect");
    let table = format!("schema_probe_{}", std::process::id());
    engine
        .execute(
            &format!(
                "CREATE TABLE [{table}] (id INT PRIMARY KEY, name NVARCHAR(40) NOT NULL, price DECIMAL(10,2) NULL)"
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
        .execute(&format!("DROP TABLE [{table}]"), &params![])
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
    assert!(columns[0].3, "SQL Server says which column is the key");
    assert_eq!((columns[1].0, columns[1].2), ("name", false));
    assert_eq!((columns[2].0, columns[2].2), ("price", true));
}
