use portadb_core::capability::Capabilities;
use portadb_core::database::Database;
use portadb_core::driver::Driver;

use crate::{MsSqlDriver, is_definition, parse_mssql_url, parse_mssql_url_parts};

#[test]
fn driver_name_is_mssql() {
    let driver = MsSqlDriver::new();
    assert_eq!(driver.name(), "mssql");
}

#[test]
fn supports_only_sqlserver_database() {
    let driver = MsSqlDriver::new();
    assert!(driver.supports_database(Database::SqlServer));
    assert!(!driver.supports_database(Database::MySql));
    assert!(!driver.supports_database(Database::Postgres));
    assert!(!driver.supports_database(Database::Sqlite));
    assert!(!driver.supports_database(Database::Redis));
}

#[test]
fn capabilities_match_sqlserver() {
    let driver = MsSqlDriver::new();
    assert_eq!(driver.capabilities(), Capabilities::sqlserver());
    assert!(driver.capabilities().transactions);
    assert!(driver.capabilities().savepoints);
    assert!(driver.capabilities().relational_ddl);
    assert!(driver.capabilities().joins);
    assert!(driver.capabilities().sql_queries);
    assert!(driver.capabilities().prepared_statements);
    assert!(!driver.capabilities().returning);
    assert!(!driver.capabilities().key_value);
}

#[test]
fn parse_url_decodes_user_and_password_with_percent40() {
    let parsed = parse_mssql_url_parts("mssql://sa%40corp:p%40ss%2Fword@db.internal:1435/app_db")
        .expect("valid url");
    assert_eq!(parsed.host, "db.internal");
    assert_eq!(parsed.port, 1435);
    assert_eq!(parsed.database.as_deref(), Some("app_db"));
    assert_eq!(parsed.user.as_deref(), Some("sa@corp"));
    assert_eq!(parsed.password.as_deref(), Some("p@ss/word"));
    assert!(!parsed.trust_server_certificate);
    assert_eq!(parsed.encrypt, None);

    let config = parse_mssql_url("mssql://sa%40corp:p%40ss%2Fword@db.internal:1435/app_db")
        .expect("builds tiberius config");
    assert_eq!(config.get_addr(), "db.internal:1435");
}

#[test]
fn parse_url_uses_default_port_1433() {
    let parsed = parse_mssql_url_parts("mssql://sa:secret@localhost/mydb").expect("valid url");
    assert_eq!(parsed.host, "localhost");
    assert_eq!(parsed.port, 1433);
    assert_eq!(parsed.database.as_deref(), Some("mydb"));

    let config = parse_mssql_url("mssql://sa:secret@localhost/mydb").expect("builds config");
    assert_eq!(config.get_addr(), "localhost:1433");
}

#[test]
fn parse_url_handles_trust_server_certificate_and_encrypt() {
    let parsed = parse_mssql_url_parts(
        "mssql://sa:secret@127.0.0.1:1433/app?trust_server_certificate=true&encrypt=false",
    )
    .expect("valid url");
    assert!(parsed.trust_server_certificate);
    assert_eq!(parsed.encrypt, Some(false));

    let config = parse_mssql_url(
        "mssql://sa:secret@127.0.0.1:1433/app?trust_server_certificate=true&encrypt=false",
    )
    .expect("builds config");
    assert_eq!(config.get_addr(), "127.0.0.1:1433");
}

#[test]
fn parse_url_accepts_sqlserver_scheme() {
    let parsed =
        parse_mssql_url_parts("sqlserver://admin:pw@sql.example.com:1433/prod").expect("valid url");
    assert_eq!(parsed.host, "sql.example.com");
    assert_eq!(parsed.port, 1433);
    assert_eq!(parsed.database.as_deref(), Some("prod"));
    assert_eq!(parsed.user.as_deref(), Some("admin"));
    assert_eq!(parsed.password.as_deref(), Some("pw"));
}

#[test]
fn parse_url_allows_missing_database() {
    let parsed = parse_mssql_url_parts("mssql://sa:secret@localhost").expect("valid url");
    assert_eq!(parsed.host, "localhost");
    assert_eq!(parsed.port, 1433);
    assert_eq!(parsed.database, None);

    let trailing_slash =
        parse_mssql_url_parts("sqlserver://sa:secret@localhost:1434/").expect("valid url");
    assert_eq!(trailing_slash.host, "localhost");
    assert_eq!(trailing_slash.port, 1434);
    assert_eq!(trailing_slash.database, None);
}

#[test]
fn what_makes_a_thing_is_told_by_its_first_word() {
    for sql in [
        "CREATE VIEW v AS SELECT 1 AS a",
        "\n  create or alter procedure p as select 1",
        "ALTER TABLE t ADD c INT",
        "-- a note\n/* and\nanother */ CREATE SCHEMA s",
    ] {
        assert!(is_definition(sql), "{sql}");
    }
    for sql in [
        "INSERT INTO created VALUES (1)",
        "SELECT 'CREATE VIEW'",
        "creation",
        "-- CREATE VIEW v",
        "/* CREATE",
        "",
    ] {
        assert!(!is_definition(sql), "{sql}");
    }
}
