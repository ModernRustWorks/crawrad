//! The schema of a REAL PostgreSQL server, read the way the IDE's probe reads it. Ignored
//! by default: it needs `PORTADB_POSTGRES_URL`.

#![cfg(feature = "sqlx-postgres")]

use portadb::{ConnectOptions, DataType, Engine, SchemaInspector, params};

#[tokio::test]
#[ignore = "needs a PostgreSQL server: set PORTADB_POSTGRES_URL"]
async fn a_real_postgres_schema_lists_its_tables_and_columns() {
    let Ok(url) = std::env::var("PORTADB_POSTGRES_URL") else {
        return;
    };
    let engine = Engine::connect(&ConnectOptions::new(&url))
        .await
        .expect("connect");
    let id = std::process::id();
    let (table, mood) = (format!("schema_probe_{id}"), format!("mood_{id}"));
    for sql in [
        format!("CREATE TYPE {mood} AS ENUM ('calm', 'glad')"),
        format!(
            "CREATE TABLE {table} (id INT PRIMARY KEY, name VARCHAR(40) NOT NULL, \
             price NUMERIC(10,2), mood {mood}, stay INTERVAL, at TIMESTAMPTZ, tags TEXT[])"
        ),
    ] {
        engine.execute(&sql, &params![]).await.expect("make");
    }

    let tables = SchemaInspector::inspect_tables(&engine).await;
    let schema = SchemaInspector::inspect_table_schema(&engine, &table).await;
    for sql in [format!("DROP TABLE {table}"), format!("DROP TYPE {mood}")] {
        engine.execute(&sql, &params![]).await.expect("drop");
    }

    assert!(tables.expect("tables").contains(&table));
    let schema = schema.expect("columns");
    let found: Vec<(&str, DataType, &str)> = schema
        .columns()
        .iter()
        .map(|c| (c.name.as_str(), c.data_type, c.declared.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            ("id", DataType::Integer, "integer"),
            ("name", DataType::Text, "character varying"),
            ("price", DataType::Real, "numeric"),
            ("mood", DataType::Text, mood.as_str()),
            ("stay", DataType::Text, "interval"),
            ("at", DataType::Text, "timestamp with time zone"),
            ("tags", DataType::Text, "ARRAY"),
        ]
    );
}
