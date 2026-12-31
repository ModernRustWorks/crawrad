//! What is left after something fails: a server that hangs up, a transaction let go in the
//! middle, a record that was written before the answer was lost.
//!
//! The tests of the servers need an address each: `PORTADB_POSTGRES_URL`,
//! `PORTADB_MYSQL_URL`, `PORTADB_MSSQL_URL` or `PORTADB_FIREBIRD_URL`.
#![cfg(all(feature = "pool", any(feature = "rusqlite", feature = "sqlx-sqlite")))]

use portadb::{ConnectOptions, Engine, NamedParams, Value};

/// An engine with one connection, so that who comes next gets the same one.
async fn one_connection(url: &str) -> Engine {
    // `<url> <engine>`, for a database that has more than one
    let (url, engine) = url.split_once(' ').unwrap_or((url, ""));
    let mut options = ConnectOptions::new(url);
    if !engine.is_empty() {
        options = options.with_engine(engine);
    }
    options.max_connections = Some(1);
    Engine::connect(&options).await.expect("connected")
}

async fn run(engine: &Engine, sql: &str) {
    engine.execute(sql, &NamedParams::new()).await.expect(sql);
}

async fn number(engine: &Engine, sql: &str) -> i64 {
    let rows = engine.query(sql, &NamedParams::new()).await.expect(sql);
    match rows[0].values()[0] {
        Value::Integer(n) => n,
        ref other => panic!("{sql}: {other:?}"),
    }
}

/// What a transaction let go left must not hold the work of who comes next.
async fn a_transaction_let_go(url: &str) {
    let engine = one_connection(url).await;
    let watcher = one_connection(url).await;
    // Not every database has `IF EXISTS`
    let _ = engine
        .execute("DROP TABLE left_over", &NamedParams::new())
        .await;
    run(
        &engine,
        "CREATE TABLE left_over (id INTEGER NOT NULL PRIMARY KEY)",
    )
    .await;
    let none = NamedParams::new();
    {
        let mut conn = engine.acquire().await.expect("acquired");
        let mut tx = conn.begin().await.expect("begun");
        tx.execute("INSERT INTO left_over (id) VALUES (1)", &none)
            .await
            .expect("written");
        let twice = tx.execute("INSERT INTO left_over (id) VALUES (1)", &none);
        assert!(twice.await.is_err(), "the same key again");
    }
    run(&engine, "INSERT INTO left_over (id) VALUES (2)").await;
    let seen = number(&watcher, "SELECT COUNT(*) FROM left_over WHERE id = 2").await;
    assert_eq!(seen, 1, "what was saved after is there for the others");
    let undone = number(&watcher, "SELECT COUNT(*) FROM left_over WHERE id = 1").await;
    assert_eq!(undone, 0, "what was let go is not");
    run(&engine, "DROP TABLE left_over").await;
}

/// The server hangs up on a connection that waits in the pool, as when it is started again.
async fn a_server_that_hangs_up(url: &str, who: &str, hang_up: &str) {
    let engine = one_connection(url).await;
    let other = one_connection(url).await;
    let session = number(&engine, who).await;
    run(&other, &hang_up.replace("{}", &session.to_string())).await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    // The first may fail, and says that the connection was lost
    let first = engine.query(who, &NamedParams::new()).await;
    if let Err(why) = first {
        assert!(why.is_connection_lost(), "{why:?}");
    }
    // The next one finds the server again
    let again = engine.query(who, &NamedParams::new()).await;
    assert!(again.is_ok(), "{again:?}");
}

async fn sqlite_undoes_a_transaction_let_go(engine: &str) {
    let file = std::env::temp_dir().join(format!("portadb-{engine}-{}.db", std::process::id()));
    std::fs::write(&file, "").expect("an empty database");
    let path = file.display().to_string().replace('\\', "/");
    a_transaction_let_go(&format!("sqlite://{path} {engine}")).await;
    let _ = std::fs::remove_file(&file);
}

#[cfg(feature = "rusqlite")]
#[tokio::test]
async fn rusqlite_undoes_a_transaction_let_go() {
    sqlite_undoes_a_transaction_let_go("rusqlite").await;
}

#[cfg(feature = "sqlx-sqlite")]
#[tokio::test]
async fn sqlx_undoes_a_transaction_let_go() {
    sqlite_undoes_a_transaction_let_go("sqlx").await;
}

macro_rules! servers {
    ($($feature:literal $variable:literal $let_go:ident $hangs_up:ident $who:literal $hang_up:literal;)*) => {$(
        #[cfg(feature = $feature)]
        #[tokio::test]
        #[ignore = "needs a server: set its address"]
        async fn $let_go() {
            if let Ok(url) = std::env::var($variable) {
                a_transaction_let_go(&url).await;
            }
        }

        #[cfg(feature = $feature)]
        #[tokio::test]
        #[ignore = "needs a server: set its address"]
        async fn $hangs_up() {
            if let Ok(url) = std::env::var($variable) {
                a_server_that_hangs_up(&url, $who, $hang_up).await;
            }
        }
    )*};
}

servers! {
    "sqlx-postgres" "PORTADB_POSTGRES_URL" postgres_undoes_a_transaction_let_go postgres_hangs_up
        "SELECT pg_backend_pid()" "SELECT pg_terminate_backend({})";
    "sqlx-mysql" "PORTADB_MYSQL_URL" mysql_undoes_a_transaction_let_go mysql_hangs_up
        "SELECT CONNECTION_ID()" "KILL {}";
    "mssql" "PORTADB_MSSQL_URL" mssql_undoes_a_transaction_let_go mssql_hangs_up
        "SELECT CAST(@@SPID AS INT)" "KILL {}";
    "firebird" "PORTADB_FIREBIRD_URL" firebird_undoes_a_transaction_let_go firebird_hangs_up
        "SELECT CURRENT_CONNECTION FROM RDB$DATABASE"
        "DELETE FROM MON$ATTACHMENTS WHERE MON$ATTACHMENT_ID = {}";
}
