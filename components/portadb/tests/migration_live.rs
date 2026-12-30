//! Migrations in the servers that write a table and a page their own way. Each test needs the
//! address of its server and passes without one.

#![cfg(any(feature = "mssql", feature = "firebird"))]

use portadb::{ConnectOptions, Engine, Migration, Migrator, params};

fn migrator() -> Migrator {
    Migrator::new()
        .add(Migration::new(
            1,
            "make",
            "CREATE TABLE migrated (id INT NOT NULL)",
            "DROP TABLE migrated",
        ))
        .add(Migration::new(
            2,
            "fill",
            "INSERT INTO migrated (id) VALUES (7)",
            "DELETE FROM migrated",
        ))
}

async fn prove(variable: &str) {
    let Ok(url) = std::env::var(variable) else {
        return;
    };
    let engine = Engine::connect(&ConnectOptions::new(url))
        .await
        .expect("connected");
    let migrator = migrator();
    assert_eq!(migrator.run(&engine).await.expect("applied"), 2);
    assert_eq!(migrator.run(&engine).await.expect("nothing to do"), 0);
    let rows = engine
        .query("SELECT id FROM migrated", &params![])
        .await
        .expect("rows");
    assert_eq!(rows.len(), 1);
    for version in [Some(2), Some(1), None] {
        let undone = migrator.rollback_last(&engine).await;
        assert_eq!(undone.expect("undone"), version);
    }
    let gone = engine.query("SELECT id FROM migrated", &params![]).await;
    assert!(gone.is_err());
}

#[cfg(feature = "mssql")]
#[tokio::test]
#[ignore = "needs a SQL Server: set PORTADB_MSSQL_URL"]
async fn sql_server() {
    prove("PORTADB_MSSQL_URL").await;
}

#[cfg(feature = "firebird")]
#[tokio::test]
#[ignore = "needs a Firebird server: set PORTADB_FIREBIRD_URL"]
async fn firebird() {
    prove("PORTADB_FIREBIRD_URL").await;
}
