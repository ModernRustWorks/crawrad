use std::borrow::Cow;

use portadb_core::capability::Capabilities;
use portadb_core::database::Database;
use portadb_core::driver::Driver;

use crate::{SqlxMySqlDriver, normalize_mysql_url};

#[test]
fn driver_name_is_sqlx_mysql() {
    let driver = SqlxMySqlDriver::new();
    assert_eq!(driver.name(), "sqlx-mysql");
}

#[test]
fn supports_only_mysql_database() {
    let driver = SqlxMySqlDriver::new();
    assert!(driver.supports_database(Database::MySql));
    assert!(!driver.supports_database(Database::Postgres));
    assert!(!driver.supports_database(Database::Sqlite));
    assert!(!driver.supports_database(Database::SqlServer));
    assert!(!driver.supports_database(Database::Redis));
}

#[test]
fn capabilities_match_mysql() {
    let driver = SqlxMySqlDriver::new();
    assert_eq!(driver.capabilities(), Capabilities::mysql());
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
fn normalize_url_rewrites_mariadb_scheme_to_mysql() {
    let rewritten = normalize_mysql_url("mariadb://user:pass@localhost:3306/app");
    assert_eq!(rewritten, "mysql://user:pass@localhost:3306/app");

    let upper = normalize_mysql_url("MariaDB://root@127.0.0.1/test?ssl-mode=disabled");
    assert_eq!(upper, "mysql://root@127.0.0.1/test?ssl-mode=disabled");
}

#[test]
fn normalize_url_borrows_non_mariadb_urls_unchanged() {
    let unchanged = normalize_mysql_url("mysql://user:pass@localhost:3306/app");
    assert!(matches!(unchanged, Cow::Borrowed(_)));
    assert_eq!(unchanged, "mysql://user:pass@localhost:3306/app");

    let short = normalize_mysql_url("mariadb:");
    assert!(matches!(short, Cow::Borrowed(_)));
    assert_eq!(short, "mariadb:");
}
