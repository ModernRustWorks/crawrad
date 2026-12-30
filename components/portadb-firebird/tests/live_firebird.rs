//! What goes to a server and comes back. It needs the address of one.

use portadb_core::driver::{Driver as _, DriverConnection as _};
use portadb_core::error::Error;
use portadb_core::options::ConnectOptions;
use portadb_core::params::NamedParams;
use portadb_core::value::Value;
use portadb_firebird::{Connection, Driver};

fn params(values: &[(&str, Value)]) -> NamedParams {
    let mut params = NamedParams::new();
    for (name, value) in values {
        params.insert(*name, value.clone());
    }
    params
}

async fn run(on: &mut Connection, sql: &str, values: &[(&str, Value)]) -> Result<u64, Error> {
    on.execute(sql, &params(values)).await
}

async fn count(on: &mut Connection) -> i64 {
    let sql = "SELECT COUNT(*) AS \"n\" FROM portadb_live";
    let rows = on.query(sql, &NamedParams::new()).await.expect("counted");
    rows[0].get("n").expect("a number")
}

#[tokio::test]
#[ignore = "needs a Firebird: set PORTADB_FIREBIRD_URL"]
async fn values_go_and_come_and_a_transaction_holds() {
    let Ok(url) = std::env::var("PORTADB_FIREBIRD_URL") else {
        return;
    };
    let options = ConnectOptions::new(url);
    let on = &mut Driver::new().connect(&options).await.expect("connected");
    on.ping().await.expect("it answers");
    drop(run(on, "DROP TABLE portadb_live", &[]).await);
    let sql = "CREATE TABLE portadb_live (id INTEGER PRIMARY KEY, name VARCHAR(40), \
        price DECIMAL(12, 2), weight DOUBLE PRECISION, born DATE, wakes TIME, made TIMESTAMP, \
        done BOOLEAN, note BLOB SUB_TYPE TEXT, photo BLOB, code CHAR(3), \
        other INTEGER REFERENCES portadb_live)";
    run(on, sql, &[]).await.expect("made");

    let text = |text: &str| Value::Text(text.to_string());
    let note = "São Paulo, 日本 ".repeat(9_000);
    let row = [
        ("id", Value::Integer(1)),
        ("name", text("it's São :id ? 日本")),
        ("price", text("-1234.50")),
        ("weight", Value::Real(61.5)),
        ("day", text("2026-12-30")),
        ("hour", text("23:59:58")),
        ("made", text("2026-12-30 23:59:58.25")),
        ("done", Value::Boolean(true)),
        ("note", Value::Text(note)),
        (
            "photo",
            Value::Blob((0..=255).cycle().take(70_000).collect()),
        ),
        ("code", text("abc")),
        ("other", Value::Null),
    ];
    let insert = "INSERT INTO portadb_live VALUES (:id, :name, :price, :weight, :day, :hour, \
        :made, :done, :note, :photo, :code, :other)";
    assert_eq!(run(on, insert, &row).await.expect("inserted"), 1);
    let all = "SELECT * FROM portadb_live WHERE name = :name";
    let rows = on.query(all, &params(&row[1..2])).await.expect("read");
    let sent: Vec<Value> = row.iter().map(|(_, value)| value.clone()).collect();
    let got = rows[0].values();
    assert_eq!(got[6], text("2026-12-30 23:59:58.250"));
    for (i, value) in sent.iter().enumerate().filter(|(i, _)| *i != 6) {
        assert!(got[i] == *value, "{} comes back as another", row[i].0);
    }

    let again = run(on, insert, &row).await;
    assert!(
        matches!(again, Err(Error::UniqueViolation { .. })),
        "{again:?}"
    );
    let sql = "INSERT INTO portadb_live (id, other) VALUES (:id, :other)";
    let two = |other: i64| [("id", Value::Integer(2)), ("other", Value::Integer(other))];
    let alone = run(on, sql, &two(9)).await;
    assert!(
        matches!(alone, Err(Error::ForeignKeyViolation { .. })),
        "{alone:?}"
    );
    let wrong = run(on, "SELECT nothing", &[]).await;
    assert!(matches!(wrong, Err(Error::QueryError(_))), "{wrong:?}");

    let gives = "INSERT INTO portadb_live (id) VALUES (3) RETURNING id AS \"id\"";
    let rows = on.query(gives, &NamedParams::new()).await.expect("given");
    assert_eq!(rows[0].get::<i64>("id").expect("id"), 3);
    assert_eq!(count(on).await, 2, "it is kept");

    let two = params(&two(1));
    let mut change = on.begin_transaction().await.expect("begun");
    change.execute(sql, &two).await.expect("inserted");
    change.rollback().await.expect("undone");
    let after = change.execute(sql, &two).await;
    assert!(matches!(after, Err(Error::TransactionAlreadyClosed)));
    drop(change);
    assert_eq!(count(on).await, 2);

    let mut change = on.begin_transaction().await.expect("begun");
    change.execute(sql, &two).await.expect("inserted");
    drop(change);
    assert_eq!(count(on).await, 2, "dropped is undone");

    let mut change = on.begin_transaction().await.expect("begun");
    change.execute(sql, &two).await.expect("inserted");
    change.commit().await.expect("kept");
    drop(change);
    assert_eq!(count(on).await, 3);

    // Another connection that has read the table lets this one change it.
    let other = &mut Driver::new().connect(&options).await.expect("connected");
    assert_eq!(count(other).await, 3);
    let gone = run(on, "DROP TABLE portadb_live", &[]);
    let gone = tokio::time::timeout(std::time::Duration::from_secs(20), gone);
    gone.await.expect("it waits for no one").expect("gone");
    on.close().await.expect("closed");
    assert!(matches!(on.ping().await, Err(Error::ConnectionLost(_))));
}
