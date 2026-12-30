//! A grid over a real server: the columns, the order, the filters and the totals are the
//! ones of a SQLite grid, and what is changed is saved on the server.
//!
//! Each test needs the address of a server: `PORTADB_POSTGRES_URL`, `PORTADB_MYSQL_URL`,
//! `PORTADB_MSSQL_URL` or `PORTADB_FIREBIRD_URL`. Without it, it does nothing.

use datagrid::LookupSource;
use datagrid::filter::{Filter, Owned};
use datagrid::group::{Aggregate, Total};
use datagrid::query::Query;
use datagrid::sort::{Nulls, Order, SortKey};
use datagrid::source::{ColumnKind, RowSource};
use datagrid_sql::{SqlLookup, SqlSource};
use portadb::{ConnectOptions, Connection, NamedParams, Value};

const TABLE: &str = "grid_proof";

/// The address, after making the table `make` with three rows. `None` without a server.
fn made(variable: &str, make: &str) -> Option<String> {
    let url = std::env::var(variable).ok()?;
    if variable == "PORTADB_FIREBIRD_URL" {
        // Firebird 5 has no `IF EXISTS`: on a new database there is nothing to drop.
        let _ = tried(&url, &format!("DROP TABLE {TABLE}"));
    } else {
        run(&url, &format!("DROP TABLE IF EXISTS {TABLE}"));
    }
    run(&url, make);
    for (name, city, credit, active) in [
        ("Ana", "'São Paulo'", "1250.50", 1),
        ("Bento", "NULL", "90.25", 0),
        ("Célia", "'Belém'", "300.00", 1),
    ] {
        let active = match (variable, active) {
            ("PORTADB_POSTGRES_URL" | "PORTADB_FIREBIRD_URL", 1) => "true".to_string(),
            ("PORTADB_POSTGRES_URL" | "PORTADB_FIREBIRD_URL", _) => "false".to_string(),
            (_, n) => n.to_string(),
        };
        let prefix = if variable == "PORTADB_MSSQL_URL" {
            "N"
        } else {
            ""
        };
        let city = if city == "NULL" {
            city.to_string()
        } else {
            format!("{prefix}{city}")
        };
        run(
            &url,
            &format!(
                "INSERT INTO {TABLE} (name, city, credit, active, since) \
                 VALUES ({prefix}'{name}', {city}, {credit}, {active}, '2026-12-30')"
            ),
        );
    }
    Some(url)
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime")
}

fn read(url: &str, sql: &str) -> Vec<Vec<Value>> {
    let rt = runtime();
    rt.block_on(async {
        let mut conn = Connection::connect(&ConnectOptions::new(url)).await?;
        conn.query(sql, &NamedParams::new()).await
    })
    .expect(sql)
    .iter()
    .map(|row| row.values().to_vec())
    .collect()
}

fn tried(url: &str, sql: &str) -> Result<(), String> {
    let rt = runtime();
    rt.block_on(async {
        let mut conn = Connection::connect(&ConnectOptions::new(url)).await?;
        conn.execute(sql, &NamedParams::new()).await
    })
    .map(|_| ())
    .map_err(|e| e.to_string())
}

fn run(url: &str, sql: &str) {
    tried(url, sql).expect(sql);
}

fn names(source: &SqlSource, query: &Query) -> Vec<Owned> {
    let rows = source.fetch(query, 0..100).expect("the rows");
    (0..rows.len)
        .filter_map(|i| match rows.columns[1].get(i) {
            datagrid::Value::Text(name) => Some(text(name)),
            _ => None,
        })
        .collect()
}

fn text(value: &str) -> Owned {
    Owned::Text(value.to_string())
}

/// What every server must do alike. `named` writes a name as the server keeps it: Firebird
/// has the unquoted ones in capitals.
fn a_grid_works(url: &str, named: fn(&str) -> String) {
    let table = named(TABLE);
    let none = NamedParams::new();
    let source = SqlSource::open_table(url, &table).expect("the table opens");
    let columns: Vec<(&str, ColumnKind)> = source
        .schema()
        .iter()
        .map(|c| (c.name.as_str(), c.kind))
        .collect();
    assert_eq!(columns.len(), 6, "{columns:?}");
    assert_eq!(columns[0], (named("id").as_str(), ColumnKind::Int));
    assert_eq!(columns[1], (named("name").as_str(), ColumnKind::Text));
    assert_eq!(
        columns[3],
        (named("credit").as_str(), ColumnKind::Float),
        "a decimal adds up"
    );
    assert_eq!(columns[5], (named("since").as_str(), ColumnKind::Text));
    let all = Query::default();
    assert_eq!(source.count(&all).expect("a count"), 3);
    assert_eq!(
        names(&source, &all),
        [text("Ana"), text("Bento"), text("Célia")]
    );

    // Sorted as a number (90 before 300 before 1250), filtered, and added up.
    let by_credit = Query {
        sort: vec![SortKey {
            column: named("credit"),
            order: Order::Asc,
            nulls: Nulls::Last,
        }],
        ..Query::default()
    };
    assert_eq!(
        names(&source, &by_credit),
        [text("Bento"), text("Célia"), text("Ana")]
    );
    let with_city = Query {
        filter: Some(Filter::Not(Box::new(Filter::IsNull(named("city"))))),
        ..Query::default()
    };
    assert_eq!(names(&source, &with_city), [text("Ana"), text("Célia")]);
    let total = Query {
        summary: vec![Total {
            column: named("credit"),
            aggregate: Aggregate::Sum,
        }],
        ..Query::default()
    };
    assert_eq!(source.summary(&total).expect("a total"), [Some(1640.75)]);

    // Saved on the server, which gives the key of a new row.
    assert!(source.can_write());
    assert_eq!(source.key_column(), Some(named("id").as_str()));
    let change = |column: &str, value: Owned| (named(column), Some(value));
    let changes = [
        change("city", text("Olinda")),
        change("credit", Owned::Float(91.5)),
    ];
    source.update(2, &changes).expect("the change is saved");
    let id = source
        .insert(&[
            change("name", text("Davi")),
            change("credit", Owned::Float(10.0)),
        ])
        .expect("the row is added");
    assert_eq!(id, 4);
    source
        .update(id, &[change("name", text("Davi Luís"))])
        .expect("the new row is changed");
    assert!(source.update(99, &changes).is_err(), "no such row");
    let expected = [text("Ana"), text("Bento"), text("Célia"), text("Davi Luís")];
    assert_eq!(names(&source, &all), expected);
    let kept = read(url, &format!("SELECT name, city FROM {TABLE} ORDER BY id"));
    let value = |v: &str| Value::Text(v.to_string());
    assert_eq!(kept[1], [value("Bento"), value("Olinda")]);
    assert_eq!(kept[3], [value("Davi Luís"), Value::Null]);
    let again = SqlSource::open_table(url, &table).expect("it opens again");
    assert_eq!(names(&again, &all), expected);

    // Some rows of the table, which can be changed, and the rows of a query, which cannot.
    let mut least = NamedParams::new();
    least.insert("least", 100i64);
    let some = SqlSource::open_dataset(url, &table, "", "credit > :least", "name DESC", &least)
        .expect("the filter");
    assert_eq!(names(&some, &all), [text("Célia"), text("Ana")]);
    some.update(2, &[change("credit", Owned::Float(1251.0))])
        .expect("a row of the filter is saved");
    let ana = read(
        url,
        &format!("SELECT name FROM {TABLE} WHERE credit = 1251"),
    );
    assert_eq!(ana, [[value("Ana")]]);
    let sql = format!("SELECT id, name, id FROM {TABLE} WHERE credit > :least ORDER BY name;");
    let query = SqlSource::open_dataset(url, "", &sql, "", "", &least).expect("the query");
    assert_eq!(names(&query, &all), [text("Ana"), text("Célia")]);
    assert_eq!(query.schema().len(), 3, "a repeated name is kept apart");
    assert!(!query.can_write());

    let lookup =
        SqlLookup::open(url, &table, "", named("id"), [named("name").as_str()]).expect("a lookup");
    assert!(!lookup.is_connected());
    let labels = lookup.labels(&[Owned::Int(3)]).expect("the label");
    assert_eq!(labels, [(Owned::Int(3), vec!["Célia".to_string()])]);
    assert_eq!(lookup.search("Dav", 5).expect("a search").len(), 1);

    let missing = SqlSource::open_dataset(url, "not_there", "", "", "", &none);
    let said = missing.err().expect("no such table").to_string();
    assert!(said.contains("not_there"), "{said}");
}

#[test]
fn postgres() {
    let make = format!(
        "CREATE TABLE {TABLE} (id serial PRIMARY KEY, name varchar(40) NOT NULL, \
         city varchar(40), credit numeric(10,2), active boolean, since date)"
    );
    if let Some(url) = made("PORTADB_POSTGRES_URL", &make) {
        a_grid_works(&url, str::to_string);
    }
}

#[test]
fn mysql() {
    let make = format!(
        "CREATE TABLE {TABLE} (id int AUTO_INCREMENT PRIMARY KEY, name varchar(40) NOT NULL, \
         city varchar(40), credit decimal(10,2), active tinyint, since date)"
    );
    if let Some(url) = made("PORTADB_MYSQL_URL", &make) {
        a_grid_works(&url, str::to_string);
    }
}

#[test]
fn sql_server() {
    let make = format!(
        "CREATE TABLE {TABLE} (id int IDENTITY PRIMARY KEY, name nvarchar(40) NOT NULL, \
         city nvarchar(40), credit decimal(10,2), active bit, since date)"
    );
    if let Some(url) = made("PORTADB_MSSQL_URL", &make) {
        a_grid_works(&url, str::to_string);
    }
}

#[test]
fn firebird() {
    let make = format!(
        "CREATE TABLE {TABLE} (id integer GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY, \
         name varchar(40) NOT NULL, city varchar(40), credit decimal(10,2), active boolean, \
         since date)"
    );
    if let Some(url) = made("PORTADB_FIREBIRD_URL", &make) {
        a_grid_works(&url, str::to_uppercase);
    }
}

/// With nobody at the address, the grid says so.
#[test]
fn a_server_that_is_not_there_is_an_error() {
    let url = "postgres://nobody@127.0.0.1:1/nothing";
    let said = SqlSource::open_table(url, TABLE)
        .err()
        .expect("nobody answers");
    assert!(said.to_string().contains("connection"), "{said}");
}
