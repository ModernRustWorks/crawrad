use super::{Address, address, places};

fn read(url: &str) -> Address {
    address(url).expect("a good address")
}

#[test]
fn the_url_says_where_the_database_is() {
    let all = read("firebird://SYSDBA:p%40ss%3A%25@db.example:3051/sales");
    assert_eq!(
        all,
        Address {
            host: "db.example".to_string(),
            port: 3051,
            database: "sales".to_string(),
            user: "SYSDBA".to_string(),
            password: "p@ss:%".to_string(),
        }
    );
    assert_eq!(read("firebird://a:b@localhost/sales").port, 3050);
    for (path, database) in [
        ("C:/data/S%C3%A3o%20Paulo.fdb", "C:/data/São Paulo.fdb"),
        ("var/lib/sales.fdb", "/var/lib/sales.fdb"),
        ("/var/lib/sales.fdb", "/var/lib/sales.fdb"),
    ] {
        let url = format!("firebird://a:b@localhost/{path}");
        assert_eq!(read(&url).database, database);
    }
    assert_eq!(read("firebird://a:b@[::1]/sales").host, "::1");
}

#[test]
fn a_wrong_url_is_refused_and_not_repeated() {
    for url in [
        "firebird://SYSDBA:secret@localhost",
        "firebird://SYSDBA:secret@localhost/",
        "postgres://SYSDBA:secret@localhost/sales",
        "firebird://SYSDBA:secret@localhost:port/sales",
        "firebird:SYSDBA:secret",
    ] {
        let error = address(url).expect_err(url).to_string();
        assert!(!error.contains("secret"), "{error}");
    }
}

#[test]
fn the_address_of_version_4_is_tried_first() {
    let found = places("localhost", 3050).expect("this machine");
    let six = found.iter().position(std::net::IpAddr::is_ipv6);
    let four = found.iter().rposition(std::net::IpAddr::is_ipv4);
    assert!(
        four.is_none_or(|four| six.is_none_or(|six| four < six)),
        "{found:?}"
    );
    assert_eq!(places("::1", 3050).expect("as it is").len(), 1);
}
