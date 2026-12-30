//! Every type of column, on the servers themselves: a row and a typed row give the same
//! value, as the number or the text it is.
//!
//! Each test needs the address of a server: `PORTADB_POSTGRES_URL`, `PORTADB_MYSQL_URL` or
//! `PORTADB_MSSQL_URL`.
#![cfg(any(feature = "sqlx-postgres", feature = "sqlx-mysql", feature = "mssql"))]

use portadb::{ConnectOptions, Connection, NamedParams, Value};

/// `None` when the machine has no address for this server.
async fn connected(variable: &str) -> Option<Connection> {
    let url = std::env::var(variable).ok()?;
    let conn = Connection::connect(&ConnectOptions::new(url)).await;
    Some(conn.expect("connected"))
}

fn text(value: &str) -> Value {
    Value::Text(value.to_string())
}

async fn reads(conn: &mut Connection, cases: &[(&str, Value)]) {
    let none = NamedParams::new();
    for (expression, expected) in cases {
        let sql = format!("SELECT {expression} AS x");
        let rows = conn.query(&sql, &none).await.expect(expression);
        assert_eq!(&rows[0].values()[0], expected, "{expression}");
        let typed: Vec<(Value,)> = conn.query_as(&sql, &none).await.expect(expression);
        assert_eq!(&typed[0].0, expected, "{expression}, typed");
        if let Value::Text(expected) = expected {
            let typed: Vec<(String,)> = conn.query_as(&sql, &none).await.expect(expression);
            assert_eq!(&typed[0].0, expected, "{expression}, as a String");
        }
    }
}

#[cfg(feature = "sqlx-postgres")]
#[tokio::test]
#[ignore = "needs a PostgreSQL server: set PORTADB_POSTGRES_URL"]
async fn postgres() {
    let Some(mut conn) = connected("PORTADB_POSTGRES_URL").await else {
        return;
    };
    let none = NamedParams::new();
    conn.execute("DROP TYPE IF EXISTS portadb_mood", &none)
        .await
        .expect("dropped");
    conn.execute("CREATE TYPE portadb_mood AS ENUM ('calm', 'só')", &none)
        .await
        .expect("made");
    let cases = [
        ("1234.50::numeric(10,2)", text("1234.50")),
        ("1.10::numeric + 2.20::numeric", text("3.30")),
        ("DATE '2026-12-31'", text("2026-12-31")),
        ("DATE 'infinity'", text("infinity")),
        ("TIMESTAMP '-infinity'", text("-infinity")),
        ("TIME '08:30'", text("08:30:00")),
        (
            "TIMESTAMP '2026-12-31 08:30:15.25'",
            text("2026-12-31 08:30:15.250"),
        ),
        (
            "TIMESTAMPTZ '2026-12-31 08:30:00-03'",
            text("2026-12-31 11:30:00 UTC"),
        ),
        (
            "'00112233-4455-6677-8899-aabbccddeeff'::uuid",
            text("00112233-4455-6677-8899-aabbccddeeff"),
        ),
        ("'{\"a\": 1}'::json", text("{\"a\": 1}")),
        ("'{\"a\":1}'::jsonb", text("{\"a\": 1}")),
        ("'só'::portadb_mood", text("só")),
        ("'x'::char(3)", text("x  ")),
        ("INTERVAL '-1 month 2 days'", text("-1 mons 2 days")),
        ("NULL::numeric", Value::Null),
        ("7::smallint", Value::Integer(7)),
        ("true", Value::Boolean(true)),
    ];
    // Numbers of every size, against the text the server itself makes of them.
    let numbers = [
        "0",
        "0.00",
        "-0.5",
        "9999.9999",
        "10000",
        "10000.0001",
        "-123456789012345678901234567890.12345",
        "0.00000000000000000000000000000000001",
        "1e40",
        "100000000.10",
        "NaN",
    ];
    for number in numbers {
        let sql = format!("SELECT '{number}'::numeric AS x, '{number}'::numeric::text AS y");
        let rows = conn.query(&sql, &none).await.expect(number);
        assert_eq!(rows[0].values()[0], rows[0].values()[1], "{number}");
    }
    reads(&mut conn, &cases).await;

    // What it does not read says so, and is no value.
    let rows = conn
        .query("SELECT ARRAY[1, 2] AS x", &none)
        .await
        .expect("a row");
    assert_eq!(rows[0].values()[0], text("<unsupported pg type: INT4[]>"));
    let typed: Result<Vec<(Value,)>, _> = conn.query_as("SELECT ARRAY[1, 2] AS x", &none).await;
    assert!(matches!(typed, Err(portadb::Error::TypeMismatch { .. })));
    conn.execute("DROP TYPE portadb_mood", &none)
        .await
        .expect("dropped");
}

#[cfg(feature = "sqlx-mysql")]
#[tokio::test]
#[ignore = "needs a MySQL server: set PORTADB_MYSQL_URL"]
async fn mysql() {
    let Some(mut conn) = connected("PORTADB_MYSQL_URL").await else {
        return;
    };
    let cases = [
        ("CAST(1234.5 AS DECIMAL(10,2))", text("1234.50")),
        (
            "CAST('12345678901234567890123456789012345.12345' AS DECIMAL(40,5))",
            text("12345678901234567890123456789012345.12345"),
        ),
        ("DATE '2026-12-31'", text("2026-12-31")),
        ("TIME '08:30:00'", text("08:30:00")),
        ("TIME '-30:15:00'", text("-30:15:00")),
        (
            "TIMESTAMP '2026-12-31 08:30:00'",
            text("2026-12-31 08:30:00"),
        ),
        ("CAST('{\"a\": 1}' AS JSON)", text("{\"a\": 1}")),
        (
            "CAST(18446744073709551615 AS UNSIGNED)",
            text("18446744073709551615"),
        ),
        ("CAST(5 AS UNSIGNED)", Value::Integer(5)),
        ("CAST(NULL AS DECIMAL(5,2))", Value::Null),
    ];
    reads(&mut conn, &cases).await;
}

#[cfg(feature = "mssql")]
#[tokio::test]
#[ignore = "needs a SQL Server: set PORTADB_MSSQL_URL"]
async fn sqlserver() {
    let Some(mut conn) = connected("PORTADB_MSSQL_URL").await else {
        return;
    };
    let cases = [
        ("CAST(1234.5 AS decimal(10,2))", text("1234.50")),
        ("CAST('2026-12-31' AS date)", text("2026-12-31")),
        ("CAST('08:30' AS time)", text("08:30:00")),
        (
            "CAST('2026-12-31T08:30:00' AS datetime2)",
            text("2026-12-31 08:30:00"),
        ),
        (
            "CAST('2026-12-31T08:30:00-03:00' AS datetimeoffset)",
            text("2026-12-31 08:30:00 -03:00"),
        ),
        (
            "CAST('00112233-4455-6677-8899-AABBCCDDEEFF' AS uniqueidentifier)",
            text("00112233-4455-6677-8899-aabbccddeeff"),
        ),
        ("CAST(NULL AS date)", Value::Null),
        ("CAST(7 AS bigint)", Value::Integer(7)),
    ];
    reads(&mut conn, &cases).await;
}
