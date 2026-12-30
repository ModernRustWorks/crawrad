//! The same queries on the five databases, with the same answers.
//!
//! SQLite is always there. The others are run with `--ignored`, and each needs the
//! address of a server where the test may make tables: `PORTADB_POSTGRES_URL`,
//! `PORTADB_MYSQL_URL`, `PORTADB_MSSQL_URL` and `PORTADB_FIREBIRD_URL`.

use fluentsql::prelude::*;
use fluentsql::types::{Decimal, Integer, Text};
use fluentsql::{Selection, now, output, today};
use fluentsql_portadb::{Run, RunBatches};
use portadb::{ConnectOptions, Engine, NamedParams};

mod schema {
    fluentsql::table! {
        fluent_people {
            id: Integer,
            name: Text,
            city: Text,
            birth: Date,
            since: DateTime,
            wakes: Time,
            credit: Decimal,
            weight: Real,
            active: Bool,
            code: Uuid,
            boss_id: Integer,
        }
        fluent_orders {
            id: Integer,
            person_id: Integer,
            #[sql_type = "fluent_state"]
            state: Other,
            total: Decimal,
        }
        #[name = "fluent_orders"]
        untyped_orders { id: Integer, state: Other }
    }
}
use schema::{fluent_orders, fluent_people, untyped_orders};

/// The tables, in the types of each database.
fn tables(dialect: Dialect) -> Vec<String> {
    let [text, moment, real, truth, code] = match dialect {
        Dialect::Postgres => [
            "VARCHAR(40)",
            "TIMESTAMP",
            "DOUBLE PRECISION",
            "BOOLEAN",
            "UUID",
        ],
        Dialect::MySql => ["VARCHAR(40)", "DATETIME", "DOUBLE", "BOOLEAN", "CHAR(36)"],
        Dialect::SqlServer => [
            "NVARCHAR(40)",
            "DATETIME2",
            "FLOAT",
            "BIT",
            "UNIQUEIDENTIFIER",
        ],
        Dialect::Firebird => [
            "VARCHAR(40)",
            "TIMESTAMP",
            "DOUBLE PRECISION",
            "BOOLEAN",
            "CHAR(36)",
        ],
        _ => ["TEXT", "TEXT", "REAL", "BOOLEAN", "TEXT"],
    };
    let state = match dialect {
        Dialect::Postgres => "fluent_state",
        Dialect::MySql => "ENUM('new', 'sent')",
        _ => "VARCHAR(10)",
    };
    let made = [
        format!(
            "CREATE TABLE fluent_people (id INTEGER PRIMARY KEY, name {text} NOT NULL, \
             city {text}, birth DATE, since {moment}, wakes TIME, credit DECIMAL(10, 2), \
             weight {real}, active {truth}, code {code}, boss_id INTEGER)"
        ),
        format!(
            "CREATE TABLE fluent_orders (id INTEGER PRIMARY KEY, person_id INTEGER, \
             state {state}, total DECIMAL(10, 2))"
        ),
    ];
    made.into_iter()
        .map(|sql| as_written(dialect, sql))
        .collect()
}

/// `sql` with its names between quotes in Firebird, which puts the others in capitals.
fn as_written(dialect: Dialect, sql: String) -> String {
    if dialect != Dialect::Firebird {
        return sql;
    }
    sql.split_inclusive(|c: char| !(c.is_ascii_lowercase() || c == '_'))
        .map(|word| {
            let name = word.trim_end_matches(|c: char| !(c.is_ascii_lowercase() || c == '_'));
            match name.is_empty() {
                true => word.to_string(),
                false => format!("\"{name}\"{}", &word[name.len()..]),
            }
        })
        .collect()
}

/// The rows, and in SQL Server the `N` that keeps every letter.
fn fill(dialect: Dialect) -> Vec<String> {
    let n = if dialect == Dialect::SqlServer {
        "N"
    } else {
        ""
    };
    let (yes, no) = if matches!(dialect, Dialect::Postgres | Dialect::Firebird) {
        ("TRUE", "FALSE")
    } else {
        ("1", "0")
    };
    let code = "00000000-0000-0000-0000-00000000000";
    let rows = [
        format!(
            "INSERT INTO fluent_people VALUES \
             (1, {n}'Ana', {n}'São Paulo', '1990-01-31', '2020-05-01 08:30:00', '06:00:00', 100.50, 61.5, {yes}, '{code}1', NULL), \
             (2, {n}'Bruno', {n}'Recife', '1985-12-25', '2021-07-10 09:00:00', '07:30:00', 99.90, 80, {no}, '{code}2', 1), \
             (3, {n}'Célia', {n}'São Paulo', NULL, '2026-12-31 23:59:59', '05:15:00', 250, 55.25, {yes}, '{code}3', 1), \
             (4, {n}'50%_[x]!', NULL, '2001-02-03', NULL, NULL, NULL, NULL, {no}, NULL, 2)"
        ),
        "INSERT INTO fluent_orders VALUES (1, 1, 'new', 10), (2, 1, 'sent', 20.25), \
         (3, 2, 'new', 30), (4, 9, 'sent', 40)"
            .to_string(),
    ];
    if dialect != Dialect::Firebird {
        return rows.into();
    }
    // One row in each statement.
    rows.iter()
        .flat_map(|sql| {
            let (into, rows) = sql.split_once(" VALUES ").expect("an insert");
            let into = as_written(dialect, into.to_string());
            rows.split("), (")
                .map(move |row| format!("{into} VALUES ({})", row.trim_matches(['(', ')'])))
                .collect::<Vec<_>>()
        })
        .collect()
}

async fn rows(engine: &Engine, dialect: Dialect, query: &impl Query) -> Vec<portadb::Row> {
    match query.fetch(engine).await {
        Ok(rows) => rows,
        Err(error) => panic!("{dialect}: {error}\n{:?}", query.to_sql(dialect)),
    }
}

/// How many rows a change reached.
async fn run(engine: &Engine, dialect: Dialect, query: &impl Query) -> u64 {
    match query.run(engine).await {
        Ok(count) => count,
        Err(error) => panic!("{dialect}: {error}\n{:?}", query.to_sql(dialect)),
    }
}

async fn prove(dialect: Dialect, url: &str) {
    let engine = Engine::connect(&ConnectOptions::new(url))
        .await
        .expect("a server to test on");
    let none = NamedParams::new();
    let clean = async || {
        run(&engine, dialect, &drop_table(fluent_people()).if_exists()).await;
        run(&engine, dialect, &drop_table(fluent_orders()).if_exists()).await;
        if dialect == Dialect::Postgres {
            let own = "DROP TYPE IF EXISTS fluent_state";
            engine.execute(own, &none).await.expect("clean");
        }
    };
    clean().await;
    if dialect == Dialect::Postgres {
        let own = "CREATE TYPE fluent_state AS ENUM ('new', 'sent')";
        engine.execute(own, &none).await.expect("type");
    }
    for sql in tables(dialect).iter().chain(&fill(dialect)) {
        engine.execute(sql, &none).await.expect(sql);
    }

    filters(&engine, dialect).await;
    joins_and_pages(&engine, dialect).await;
    totals(&engine, dialect).await;
    queries_inside_others(&engine, dialect).await;
    rows_that_are_there(&engine, dialect).await;
    changes(&engine, dialect).await;

    clean().await;
}

async fn filters(engine: &Engine, dialect: Dialect) {
    let p = fluent_people();
    for (condition, expected) in [
        (p.city.eq("São Paulo"), &[1, 3][..]),
        (p.city.ne("São Paulo"), &[2]),
        (p.city.is_null(), &[4]),
        (!p.city.is_null(), &[1, 2, 3]),
        (p.id.between(2, 3), &[2, 3]),
        (p.id.is_in([1, 4, 9]), &[1, 4]),
        (p.id.is_in(Vec::<i64>::new()), &[]),
        (!p.id.is_in(Vec::<i64>::new()), &[1, 2, 3, 4]),
        (p.birth.eq("1990-01-31"), &[1]),
        (p.birth.lt("1990-01-31"), &[2]),
        (p.since.ge("2021-07-10 09:00:00"), &[2, 3]),
        (p.wakes.lt("06:30:00"), &[1, 3]),
        (p.credit.eq("100.50"), &[1]),
        (p.credit.eq(99.9), &[2]),
        (p.credit.gt("99.901"), &[1, 3]),
        (p.credit.ge(100), &[1, 3]),
        (p.weight.gt(61), &[1, 2]),
        (p.weight.le(p.credit), &[1, 2, 3]),
        (p.active.eq(true), &[1, 3]),
        (p.active.eq(true).and(p.credit.gt(200)), &[3]),
        (!p.active.eq(true).or(p.id.eq(4)), &[2]),
        (p.code.eq("00000000-0000-0000-0000-000000000002"), &[2]),
        (p.name.contains("%_[x]"), &[4]),
        (p.name.contains("_n"), &[]),
        (p.name.starts_with("50%"), &[4]),
        (p.name.ends_with("]!"), &[4]),
        (p.name.starts_with("Cé"), &[3]),
        (p.name.like("_na"), &[1]),
        (p.name.eq("x' OR '1'='1"), &[]),
    ] {
        let what = format!("{condition:?}");
        let query = select(p.id).from(p).filter(condition).order_by(p.id);
        let found = ids(&rows(engine, dialect, &query).await);
        assert_eq!(found, expected, "{dialect}: {what}");
    }

    for (query, expected) in [
        (select(p.id).from(p).filter(p.active), [1, 3]),
        (select(p.id).from(p).filter(!p.active), [2, 4]),
    ] {
        assert_eq!(
            ids(&rows(engine, dialect, &query.order_by(p.id)).await),
            expected
        );
    }

    let o = fluent_orders();
    let query = select(o.id)
        .from(o)
        .filter(o.state.eq("sent"))
        .order_by(o.id);
    assert_eq!(ids(&rows(engine, dialect, &query).await), [2, 4]);
    let u = untyped_orders();
    let query = select(u.id)
        .from(u)
        .filter(u.state.is_in(["new"]))
        .order_by(u.id);
    assert_eq!(ids(&rows(engine, dialect, &query).await), [1, 3]);
}

/// One value of the first row, as text, so that the five can be compared: a database gives
/// a number as it likes.
async fn one(engine: &Engine, dialect: Dialect, column: impl Selection, id: i64) -> String {
    let p = fluent_people();
    let query = select(column).from(p).filter(p.id.eq(id));
    let rows = rows(engine, dialect, &query).await;
    plain(&rows[0].values()[0])
}

fn plain(value: &portadb::Value) -> String {
    let text = value.to_string();
    match text.parse::<f64>() {
        Ok(number) => ((number * 1e6).round() / 1e6).to_string(),
        Err(_) => text,
    }
}

async fn totals(engine: &Engine, dialect: Dialect) {
    let (p, o) = (fluent_people(), fluent_orders());
    macro_rules! gives {
        ($($id:literal: $column:expr => $expected:literal;)*) => {$(
            let found = one(engine, dialect, $column, $id).await;
            assert_eq!(found, $expected, "{dialect}: {}", stringify!($column));
        )*};
    }
    gives! {
        1: p.name.upper() => "ANA";
        3: p.name.lower() => "célia";
        3: p.name.length() => "5";
        3: p.name.concat(" / ").concat(p.city) => "Célia / São Paulo";
        4: p.name.concat(p.city) => "NULL";
        1: p.name.concat("  ").length() => "5";
        3: p.name.substring(2, 3) => "éli";
        2: p.name.replace("uno", "una") => "Bruna";
        4: p.city.coalesce("-") => "-";
        2: (p.credit - 100).abs() => "0.1";
        2: p.credit.round(0) => "100";
        3: p.weight.round(0) => "55";
        2: p.credit * 2 + 0.2 => "200";
        2: p.weight / 32 => "2.5";
        2: (p.id + 1) * p.id => "6";
        2: p.birth.year() => "1985";
        2: p.birth.month() => "12";
        2: p.since.day() => "10";
        1: case::<Text>().when(p.active, "on").otherwise("off") => "on";
        2: case::<Text>().when(p.active, "on").otherwise("off") => "off";
        2: case::<Integer>().when(p.id.gt(5), 1).or_null() => "NULL";
    }

    let all = select((
        count_rows().alias("n"),
        p.city.count().alias("cities"),
        p.city.count_distinct().alias("different"),
        p.id.sum().alias("ids"),
        p.id.avg().alias("middle"),
        p.credit.sum().alias("credit"),
        p.credit.avg().round(2).alias("mean"),
        p.name.min().alias("first"),
        p.weight.max().alias("heaviest"),
    ))
    .from(p);
    let found = rows(engine, dialect, &all).await;
    let found: Vec<String> = found[0].values().iter().map(plain).collect();
    let first = if dialect == Dialect::Sqlite || found[7] == "50%_[x]!" {
        "50%_[x]!"
    } else {
        "Ana"
    };
    assert_eq!(
        found,
        ["4", "3", "2", "10", "2.5", "450.4", "150.13", first, "80"],
        "{dialect}"
    );

    let place = p.city.coalesce("none");
    let groups = select((place.clone().alias("place"), count_rows().alias("n")))
        .from(p)
        .group_by(place.clone())
        .having(count_rows().ge(1))
        .order_by((count_rows().desc(), place));
    let found: Vec<(String, i64)> = rows(engine, dialect, &groups)
        .await
        .iter()
        .map(|row| (row.get("place").expect("place"), row.get("n").expect("n")))
        .collect();
    assert_eq!(found[0], ("São Paulo".to_string(), 2), "{dialect}");
    assert_eq!(found.len(), 3);

    let credit: Vec<(String, Option<f64>)> = select((p.name, p.credit))
        .from(p)
        .order_by(p.id)
        .limit(2)
        .fetch(engine)
        .await
        .expect("typed rows");
    assert_eq!(
        credit,
        [("Ana".into(), Some(100.5)), ("Bruno".into(), Some(99.9))]
    );

    let spent = select((o.person_id, o.total.sum().alias("total")))
        .from(o)
        .group_by(o.person_id)
        .having(o.total.sum().gt("30.1"))
        .order_by(o.total.sum());
    let found = rows(engine, dialect, &spent).await;
    let who: Vec<i64> = found
        .iter()
        .map(|row| row.get("person_id").expect("person"))
        .collect();
    assert_eq!(who, [1, 9], "{dialect}");

    let clock = select(p.id)
        .from(p)
        .filter(now().ge(today()).and(p.birth.lt(today())).and(p.id.lt(3)))
        .order_by(p.id);
    assert_eq!(ids(&rows(engine, dialect, &clock).await), [1, 2]);
}

async fn queries_inside_others(engine: &Engine, dialect: Dialect) {
    let (p, o) = (fluent_people(), fluent_orders());
    let orders_of = || select(o.id).from(o).filter(o.person_id.eq(p.id));
    let everyone = select(p.id).from(p).order_by(p.id);
    let mean = select(p.credit.avg()).from(p);
    let buyers = select(o.person_id).from(o);
    let last = buyers.clone().order_by(o.id.desc()).limit(2);
    for (query, expected) in [
        (everyone.clone().filter(exists(orders_of())), &[1, 2][..]),
        (everyone.clone().filter(!exists(orders_of())), &[3, 4]),
        (everyone.clone().filter(p.id.is_in(buyers.clone())), &[1, 2]),
        (everyone.clone().filter(p.id.is_in(last)), &[2]),
        (everyone.clone().filter(p.credit.gt(mean)), &[3]),
    ] {
        assert_eq!(
            ids(&rows(engine, dialect, &query).await),
            expected,
            "{dialect}"
        );
    }

    let most = select(o.total.max()).from(o).filter(o.person_id.eq(p.id));
    let query = select((p.id, most.value().alias("most")))
        .from(p)
        .order_by(p.id);
    let found = rows(engine, dialect, &query).await;
    let found: Vec<String> = found.iter().map(|row| plain(&row.values()[1])).collect();
    assert_eq!(found, ["20.25", "30", "NULL", "NULL"], "{dialect}");

    let people = select(p.id).from(p);
    let numbers = async |query: fluentsql::Compound| {
        ids(&rows(engine, dialect, &query.order_by(output("id"))).await)
    };
    let who = select(o.person_id.alias("id")).from(o);
    assert_eq!(numbers(people.union(who.clone())).await, [1, 2, 3, 4, 9]);
    assert_eq!(numbers(people.union_all(who.clone())).await.len(), 8);
    if dialect != Dialect::Firebird {
        assert_eq!(numbers(people.intersect(who.clone())).await, [1, 2]);
        assert_eq!(numbers(people.except(who.clone())).await, [3, 4]);
        let both = people.union(who.clone()).intersect(people.clone());
        assert_eq!(numbers(both).await, [1, 2, 3, 4]);
    }
    assert_eq!(numbers(who.union(people.clone()).limit(2)).await, [1, 2]);
    assert_eq!(
        numbers(people.union(who.clone()).limit(2).offset(2)).await,
        [3, 4]
    );
    let top = people.clone().order_by(p.id.desc()).limit(1);
    assert_eq!(numbers(top.union(who.clone())).await, [1, 2, 4, 9]);

    let spent = with(
        "spent",
        select((o.person_id, o.total.sum().alias("total")))
            .from(o)
            .filter(o.total.gt(5))
            .group_by(o.person_id),
    );
    let total = spent.column::<Decimal>("total");
    let query = select((p.id, total))
        .from(p)
        .join(&spent, spent.column::<Integer>("person_id").eq(p.id))
        .filter(total.gt(5))
        .order_by(total.desc());
    let found = rows(engine, dialect, &query).await;
    assert_eq!(ids(&found), [1, 2], "{dialect}");
    assert_eq!(plain(&found[0].values()[1]), "30.25");

    // Who answers to whom, from the top down.
    let team = with_recursive(
        "team",
        select((p.id, constant::<Integer>(0).alias("level")))
            .from(p)
            .filter(p.boss_id.is_null()),
        |team| {
            let level = team.column::<Integer>("level");
            select((p.id, level + 1))
                .from(p)
                .join(team, team.column::<Integer>("id").eq(p.boss_id))
                .filter(level.lt(9))
        },
    );
    let (id, level) = (
        team.column::<Integer>("id"),
        team.column::<Integer>("level"),
    );
    let query = select((id, level)).from(&team).order_by((level, id));
    let found = rows(engine, dialect, &query).await;
    let found: Vec<String> = found
        .iter()
        .map(|row| format!("{}:{}", plain(&row.values()[0]), plain(&row.values()[1])))
        .collect();
    assert_eq!(found, ["1:0", "2:1", "3:1", "4:2"], "{dialect}");

    let copy = insert_into(o).from_query(
        (o.id, o.total),
        select((spent.column::<Integer>("person_id") + 500, total)).from(&spent),
    );
    assert_eq!(run(engine, dialect, &copy).await, 3);
    let copied = o.id.gt(500);
    assert_eq!(
        run(engine, dialect, &delete_from(o).filter(copied)).await,
        3
    );
}

async fn changes(engine: &Engine, dialect: Dialect) {
    let (p, o) = (fluent_people(), fluent_orders());
    let new = insert_into(p).row((
        p.id.to(10),
        p.name.to("Zoë"),
        p.city.to(None::<&str>),
        p.birth.to("2000-02-29"),
        p.since.to(Some("2026-01-02 03:04:05")),
        p.wakes.to("08:00:00"),
        p.credit.to("1234.56"),
        p.weight.to(70),
        p.active.to(true),
        p.code.to("00000000-0000-0000-0000-000000000010"),
        p.boss_id.to(Some(1)),
    ));
    assert_eq!(run(engine, dialect, &new).await, 1);
    let same = p
        .birth
        .eq("2000-02-29")
        .and(p.since.eq("2026-01-02 03:04:05"))
        .and(p.wakes.eq("08:00:00"))
        .and(p.credit.eq("1234.56"))
        .and(p.weight.eq(70))
        .and(p.active)
        .and(p.city.is_null())
        .and(p.code.eq("00000000-0000-0000-0000-000000000010"));
    let found = select((p.id, p.name)).from(p).filter(same);
    let found = rows(engine, dialect, &found).await;
    assert_eq!(ids(&found), [10]);
    assert_eq!(found[0].get::<String>("name").expect("name"), "Zoë");

    let numbers =
        insert_into(o).rows((100..103).map(|id| (o.id.to(id), o.state.to("new"), o.total.to(0.5))));
    if dialect == Dialect::MySql {
        assert_eq!(run(engine, dialect, &numbers).await, 3);
    } else {
        let back = numbers.returning((o.id, o.total));
        let mut back = ids(&rows(engine, dialect, &back).await);
        back.sort_unstable();
        assert_eq!(back, [100, 101, 102]);
    }

    let x = o.alias("x");
    let sent = update(x)
        .set((
            x.state.to("sent"),
            x.total.to(x.id),
            x.person_id.to(None::<i64>),
        ))
        .filter(x.id.ge(101));
    assert_eq!(run(engine, dialect, &sent).await, 2);
    let query = select(o.id).from(o).filter(
        o.state
            .eq("sent")
            .and(o.total.eq(102))
            .and(o.person_id.is_null()),
    );
    assert_eq!(ids(&rows(engine, dialect, &query).await), [102]);

    let gone = delete_from(x).filter(x.id.between(100, 101));
    assert_eq!(run(engine, dialect, &gone).await, 2);
    assert_eq!(run(engine, dialect, &delete_from(o).all_rows()).await, 5);

    // More rows than one statement takes, in SQL Server.
    let many = insert_into(o).rows((0..2500).map(|id| (o.id.to(id), o.state.to("new"))));
    let mut connection = engine.acquire().await.expect("a connection");
    let all = select(count_rows()).from(o);
    for keep in [false, true] {
        let mut change = connection.begin().await.expect("a transaction");
        assert_eq!(many.run_batches(&mut change).await.expect("inserted"), 2500);
        let inside: Option<(i64,)> = all.first(&mut change).await.expect("counted");
        assert_eq!(inside, Some((2500,)), "{dialect}");
        if keep {
            change.commit().await.expect("kept");
        } else {
            change.rollback().await.expect("undone");
        }
        let after: Vec<(i64,)> = all.fetch(&mut connection).await.expect("counted");
        assert_eq!(after, [(if keep { 2500 } else { 0 },)], "{dialect}");
    }
    let wrong: Result<Vec<(String,)>, _> = all.fetch(engine).await;
    assert!(matches!(wrong, Err(portadb::Error::TypeMismatch { .. })));
    let refused = update(o).set(o.state.to("sent")).run(engine).await;
    assert!(refused.is_err_and(|error| error.to_string().contains("every row")));
}

async fn rows_that_are_there(engine: &Engine, dialect: Dialect) {
    let o = fluent_orders();
    let count = async || {
        let all = select(count_rows()).from(o);
        let all: Vec<(i64,)> = all.fetch(engine).await.expect("counted");
        all[0].0
    };
    let total = async |id: i64| {
        let query = select((o.total, o.state)).from(o).filter(o.id.eq(id));
        let row = &rows(engine, dialect, &query).await[0];
        (plain(&row.values()[0]), plain(&row.values()[1]))
    };
    let before = count().await;
    let new = |id: i64, total: &str| (o.id.to(id), o.state.to("new"), o.total.to(total));
    let first = insert_into(o).rows([new(9001, "1.25"), new(9002, "2.25")]);
    run(engine, dialect, &first.clone().or_ignore(o.id)).await;
    let again = insert_into(o).rows([new(9002, "7.25"), new(9003, "3.25")]);
    run(engine, dialect, &again.clone().or_ignore(o.id)).await;
    assert_eq!(count().await, before + 3, "{dialect}");
    assert_eq!(total(9002).await.0, "2.25", "{dialect}: it stays");

    let sent = insert_into(o).row((
        o.id.to(9002),
        o.state.to("sent"),
        o.total.to("8.25"),
        o.person_id.to(None::<i64>),
    ));
    run(
        engine,
        dialect,
        &sent.or_update(o.id, (o.total, o.person_id)),
    )
    .await;
    let kept = ("8.25".to_string(), "new".to_string());
    assert_eq!(total(9002).await, kept, "{dialect}: only what is said");

    // From a query, with and without a `WITH`.
    let doubled = select((o.id, (o.total * 2).alias("total")))
        .from(o)
        .filter(o.id.gt(9001));
    let copy = insert_into(o)
        .from_query((o.id, o.total), doubled.clone())
        .or_update(o.id, o.total);
    run(engine, dialect, &copy).await;
    assert_eq!(total(9003).await.0, "6.5", "{dialect}");
    let doubled = with("doubled", doubled);
    let (id, twice) = (
        doubled.column::<Integer>("id"),
        doubled.column::<Decimal>("total"),
    );
    let copy = insert_into(o)
        .from_query((o.id, o.total), select((id, twice)).from(&doubled))
        .or_update(o.id, o.total);
    run(engine, dialect, &copy).await;
    assert_eq!(total(9003).await.0, "13", "{dialect}");

    // More than one statement takes, half of them there already.
    let many = |from: i64| insert_into(o).rows((from..from + 2500).map(|id| o.id.to(id)));
    let mut connection = engine.acquire().await.expect("a connection");
    let mut change = connection.begin().await.expect("a transaction");
    for from in [20_000, 21_250] {
        let some = many(from).or_ignore(o.id);
        some.run_batches(&mut change).await.expect("inserted");
    }
    change.commit().await.expect("kept");
    drop(connection);
    assert_eq!(count().await, before + 3 + 3750, "{dialect}");
    run(engine, dialect, &delete_from(o).filter(o.id.gt(9000))).await;
}

async fn joins_and_pages(engine: &Engine, dialect: Dialect) {
    let (p, o) = (fluent_people(), fluent_orders());
    let boss = p.alias("boss");

    let query = select((p.name, boss.name.alias("boss_name")))
        .from(p)
        .left_join(boss, boss.id.eq(p.boss_id))
        .order_by(p.id);
    let found: Vec<(String, Option<String>)> = rows(engine, dialect, &query)
        .await
        .iter()
        .map(|row| {
            (
                row.get("name").expect("name"),
                row.get_opt("boss_name").expect("boss"),
            )
        })
        .collect();
    let boss_of = |name: &str| Some(name.to_string());
    assert_eq!(
        found.iter().map(|(_, b)| b.clone()).collect::<Vec<_>>(),
        [None, boss_of("Ana"), boss_of("Ana"), boss_of("Bruno")]
    );
    assert_eq!(found[2].0, "Célia");

    let on = || o.person_id.eq(p.id);
    let pairs = select(o.id).from(p);
    let count = async |query: fluentsql::Select<_>| rows(engine, dialect, &query).await.len();
    assert_eq!(count(pairs.clone().join(o, on())).await, 3);
    assert_eq!(count(pairs.clone().left_join(o, on())).await, 5);
    assert_eq!(count(pairs.clone().right_join(o, on())).await, 4);
    assert_eq!(count(pairs.clone().cross_join(o)).await, 16);
    if dialect != Dialect::MySql {
        assert_eq!(count(pairs.full_join(o, on())).await, 6);
    }

    let everyone = select(p.id).from(p).order_by(p.id.desc());
    for (query, expected) in [
        (everyone.clone().limit(2), &[4, 3][..]),
        (everyone.clone().offset(3), &[1]),
        (everyone.clone().limit(2).offset(1), &[3, 2]),
        (everyone.clone().limit(0).offset(1), &[]),
        (everyone.limit(u64::MAX).offset(2), &[2, 1]),
    ] {
        assert_eq!(
            ids(&rows(engine, dialect, &query).await),
            expected,
            "{dialect}"
        );
    }
    let two = select(p.id).from(p).filter(p.id.lt(3)).limit(5);
    assert_eq!(rows(engine, dialect, &two).await.len(), 2);

    let cities = select(p.city)
        .from(p)
        .filter(p.city.is_not_null())
        .distinct()
        .order_by(p.city);
    let found: Vec<String> = rows(engine, dialect, &cities)
        .await
        .iter()
        .map(|row| row.get("city").expect("city"))
        .collect();
    assert_eq!(found, ["Recife", "São Paulo"]);

    let whole = select(p).from(p).filter(p.id.eq(1));
    assert_eq!(rows(engine, dialect, &whole).await[0].columns().len(), 11);
}

fn ids(rows: &[portadb::Row]) -> Vec<i64> {
    rows.iter().map(|row| row.get("id").expect("id")).collect()
}

/// Runs it where the machine has the address of this server.
async fn prove_at(dialect: Dialect, variable: &str) {
    if let Ok(url) = std::env::var(variable) {
        prove(dialect, &url).await;
    }
}

#[tokio::test]
async fn sqlite() {
    let file = std::env::temp_dir().join(format!("fluentsql-{}.db", std::process::id()));
    prove(Dialect::Sqlite, &format!("sqlite:{}", file.display())).await;
    // Windows gives the file back when the pool lets it go; a leftover is in the temporary folder.
    let _ = std::fs::remove_file(file);
}

#[tokio::test]
#[ignore = "needs a PostgreSQL server: set PORTADB_POSTGRES_URL"]
async fn postgres() {
    prove_at(Dialect::Postgres, "PORTADB_POSTGRES_URL").await;
}

#[tokio::test]
#[ignore = "needs a MySQL server: set PORTADB_MYSQL_URL"]
async fn mysql() {
    prove_at(Dialect::MySql, "PORTADB_MYSQL_URL").await;
}

#[tokio::test]
#[ignore = "needs a SQL Server: set PORTADB_MSSQL_URL"]
async fn sqlserver() {
    prove_at(Dialect::SqlServer, "PORTADB_MSSQL_URL").await;
}

#[tokio::test]
#[ignore = "needs a Firebird server: set PORTADB_FIREBIRD_URL"]
async fn firebird() {
    prove_at(Dialect::Firebird, "PORTADB_FIREBIRD_URL").await;
}
