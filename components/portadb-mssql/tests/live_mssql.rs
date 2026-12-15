use portadb_core::driver::{Driver, DriverConnection};
use portadb_core::options::ConnectOptions;
use portadb_core::params::NamedParams;
use portadb_core::value::Value;
use portadb_mssql::MsSqlDriver;

#[tokio::test]
#[ignore = "needs a SQL Server: set PORTADB_MSSQL_URL"]
async fn live_mssql_roundtrip_and_rollback() {
    let Ok(url) = std::env::var("PORTADB_MSSQL_URL") else {
        return;
    };
    if url.trim().is_empty() {
        return;
    }

    let driver = MsSqlDriver::new();
    let options = ConnectOptions::new(url);
    let mut conn = driver
        .connect(&options)
        .await
        .expect("connect to sql server");

    let table_name = format!("portadb_live_test_{}", std::process::id());
    let create_sql = format!(
        "CREATE TABLE [{table_name}] (
            id INT PRIMARY KEY,
            name NVARCHAR(80) NOT NULL,
            amount DECIMAL(10, 2) NOT NULL,
            created_at DATETIME2 NOT NULL,
            note NVARCHAR(255) NULL
        )"
    );
    conn.execute(&create_sql, &NamedParams::new())
        .await
        .expect("create table");

    let insert_sql = format!(
        "INSERT INTO [{table_name}] (id, name, amount, created_at, note)
         VALUES (:id, :name, :amount, :created_at, :note)"
    );
    let mut insert_params = NamedParams::new();
    insert_params.insert("id", Value::Integer(1));
    insert_params.insert("name", Value::Text("Alice".to_string()));
    insert_params.insert("amount", Value::Text("123.45".to_string()));
    insert_params.insert("created_at", Value::Text("2026-12-15 10:20:30".to_string()));
    insert_params.insert("note", Value::Null);

    let affected = conn
        .execute(&insert_sql, &insert_params)
        .await
        .expect("insert row");
    assert_eq!(affected, 1);

    let select_sql =
        format!("SELECT id, name, amount, created_at, note FROM [{table_name}] WHERE id = :id");
    let mut select_params = NamedParams::new();
    select_params.insert("id", Value::Integer(1));
    let rows = conn
        .query(&select_sql, &select_params)
        .await
        .expect("query inserted row");
    assert_eq!(rows.len(), 1);

    let row = &rows[0];
    assert_eq!(row.get::<i64>("id").expect("id"), 1);
    assert_eq!(row.get::<String>("name").expect("name"), "Alice");
    assert_eq!(row.get::<String>("amount").expect("amount"), "123.45");
    assert!(
        row.get::<String>("created_at")
            .expect("created_at")
            .starts_with("2026-12-15 10:20:30")
    );
    assert_eq!(row.get::<Option<String>>("note").expect("note"), None);

    // Run a transaction that is rolled back and verify the row is not persisted.
    // The transaction borrows the connection: it ends in its own block.
    {
        let mut tx = conn.begin_transaction().await.expect("begin transaction");
        let mut tx_params = NamedParams::new();
        tx_params.insert("id", Value::Integer(2));
        tx_params.insert("name", Value::Text("Bob".to_string()));
        tx_params.insert("amount", Value::Text("99.99".to_string()));
        tx_params.insert("created_at", Value::Text("2026-12-15 11:00:00".to_string()));
        tx_params.insert("note", Value::Text("rolled back".to_string()));
        tx.execute(&insert_sql, &tx_params)
            .await
            .expect("insert inside tx");
        tx.rollback().await.expect("rollback tx");
    }

    let mut check_params = NamedParams::new();
    check_params.insert("id", Value::Integer(2));
    let rolled_back_rows = conn
        .query(&select_sql, &check_params)
        .await
        .expect("query after rollback");
    assert!(rolled_back_rows.is_empty());

    let drop_sql = format!("DROP TABLE IF EXISTS [{table_name}]");
    conn.execute(&drop_sql, &NamedParams::new())
        .await
        .expect("drop table");
    conn.close().await.expect("close connection");
}
