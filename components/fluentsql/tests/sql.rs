//! The text each database gets, and the queries that cannot be written.

use fluentsql::prelude::*;
use fluentsql::{Column, Error, Placeholders, Predicate, Select};

mod schema {
    fluentsql::table! {
        customers { id: Integer, name: Text, birth: Date, since: DateTime }
        orders { id: Integer, customer_id: Integer, total: Decimal, paid: Bool, weight: Real }
        #[schema = "sales"]
        #[name = "Order Items"]
        order_items {
            #[name = "Order"]
            order_id: Integer,
            r#type: Text,
            state: Other,
            active: Flag,
        }
    }
}
use schema::{customers, order_items, orders};

const EVERY: [Dialect; 5] = [
    Dialect::Sqlite,
    Dialect::Postgres,
    Dialect::MySql,
    Dialect::SqlServer,
    Dialect::Firebird,
];

fn sql(query: &impl Query, dialect: Dialect) -> String {
    query
        .to_sql(dialect)
        .expect("a query that can be written")
        .sql
}

fn error(query: &impl Query, dialect: Dialect) -> String {
    query.to_sql(dialect).expect_err("refused").to_string()
}

/// What follows `WHERE`, on one table.
fn test(dialect: Dialect, condition: impl Predicate) -> String {
    let query = select(orders().id).from(orders()).filter(condition);
    let text = sql(&query, dialect);
    let at = text.find(" WHERE ").map_or(text.len(), |at| at + 7);
    text[at..].to_string()
}

#[test]
fn a_page_of_a_join_in_each_database() {
    let (c, o) = (customers(), orders());
    let query = select((c.name, o.total))
        .from(o)
        .join(c, c.id.eq(o.customer_id))
        .filter(o.weight.gt(1.5))
        .order_by((o.total.desc(), c.name))
        .limit(20)
        .offset(40);
    assert_eq!(
        sql(&query, Dialect::Postgres),
        r#"SELECT "customers"."name", "orders"."total" FROM "orders" JOIN "customers" ON "customers"."id" = "orders"."customer_id" WHERE "orders"."weight" > $1 ORDER BY "orders"."total" DESC, "customers"."name" LIMIT $2 OFFSET $3"#
    );
    assert_eq!(
        sql(&query, Dialect::Sqlite),
        r#"SELECT "customers"."name", "orders"."total" FROM "orders" JOIN "customers" ON "customers"."id" = "orders"."customer_id" WHERE "orders"."weight" > ? ORDER BY "orders"."total" DESC, "customers"."name" LIMIT ? OFFSET ?"#
    );
    assert_eq!(
        sql(&query, Dialect::MySql),
        "SELECT `customers`.`name`, `orders`.`total` FROM `orders` JOIN `customers` ON `customers`.`id` = `orders`.`customer_id` WHERE `orders`.`weight` > ? ORDER BY `orders`.`total` DESC, `customers`.`name` LIMIT ? OFFSET ?"
    );
    assert_eq!(
        sql(&query, Dialect::SqlServer),
        "SELECT [customers].[name], [orders].[total] FROM [orders] JOIN [customers] ON [customers].[id] = [orders].[customer_id] WHERE [orders].[weight] > @p1 ORDER BY [orders].[total] DESC, [customers].[name] OFFSET @p2 ROWS FETCH NEXT @p3 ROWS ONLY"
    );
    for (dialect, page) in [
        (Dialect::Postgres, [20, 40]),
        (Dialect::SqlServer, [40, 20]),
    ] {
        assert_eq!(
            query.to_sql(dialect).map(|s| s.params),
            Ok(vec![
                Value::Real(1.5),
                Value::Integer(page[0]),
                Value::Integer(page[1])
            ])
        );
    }
}

#[test]
fn the_parameters_can_be_named() {
    let query = select(orders().id)
        .from(orders())
        .filter(orders().id.between(1, 9));
    for dialect in EVERY {
        let statement = query
            .to_sql_with(dialect, Placeholders::Named)
            .expect("written");
        let end = if dialect == Dialect::Firebird {
            "BETWEEN CAST(:p1 AS BIGINT) AND CAST(:p2 AS BIGINT)"
        } else {
            "BETWEEN :p1 AND :p2"
        };
        assert!(statement.sql.ends_with(end), "{statement:?}");
    }
}

#[test]
fn a_limit_and_an_offset_stand_alone() {
    let all = select(orders().id).from(orders()).order_by(orders().id);
    let end = |query: &Select<Column<fluentsql::types::Integer>>, dialect| {
        let text = sql(query, dialect);
        text[text.find("ORDER BY").expect("an order") + 9..].to_string()
    };
    let limit = all.clone().limit(5);
    assert_eq!(end(&limit, Dialect::Sqlite), r#""orders"."id" LIMIT ?"#);
    assert_eq!(
        sql(&limit, Dialect::SqlServer),
        "SELECT TOP (@p1) [orders].[id] FROM [orders] ORDER BY [orders].[id]"
    );
    assert_eq!(
        sql(&limit.distinct().offset(0), Dialect::SqlServer),
        "SELECT DISTINCT TOP (@p1) [orders].[id] FROM [orders] ORDER BY [orders].[id]"
    );

    let offset = all.offset(5);
    assert_eq!(
        end(&offset, Dialect::Sqlite),
        r#""orders"."id" LIMIT -1 OFFSET ?"#
    );
    assert_eq!(
        end(&offset, Dialect::Postgres),
        r#""orders"."id" OFFSET $1"#
    );
    assert_eq!(
        end(&offset, Dialect::MySql),
        "`orders`.`id` LIMIT 18446744073709551615 OFFSET ?"
    );
    assert_eq!(
        end(&offset, Dialect::SqlServer),
        "[orders].[id] OFFSET @p1 ROWS"
    );
    // SQL Server refuses to fetch zero rows, and has none to leave out.
    assert_eq!(
        sql(&offset.limit(0), Dialect::SqlServer),
        "SELECT TOP (@p1) [orders].[id] FROM [orders] ORDER BY [orders].[id]"
    );
}

#[test]
fn the_conditions_group_as_they_were_written() {
    let o = orders();
    let lite = |condition: fluentsql::Condition| {
        test(Dialect::Sqlite, condition)
            .replace(r#""orders"."#, "")
            .replace('"', "")
    };
    assert_eq!(
        lite(o.id.eq(1).or(o.id.eq(2)).and(o.paid)),
        "(id = ? OR id = ?) AND paid"
    );
    assert_eq!(
        lite(o.id.eq(1).or(o.id.eq(2).and(o.paid)).or(o.id.ne(3))),
        "id = ? OR (id = ? AND paid) OR id <> ?"
    );
    assert_eq!(
        lite(!(o.id.lt(1).or(o.id.ge(5)))),
        "NOT (id < ? OR id >= ?)"
    );
    assert_eq!(lite(!!o.id.le(1)), "id <= ?");
    assert_eq!(lite(!o.id.is_null()), "id IS NOT NULL");
    assert_eq!(lite(!o.id.is_not_null()), "id IS NULL");
    assert_eq!(lite(o.id.is_in([1, 2, 3])), "id IN (?, ?, ?)");
    assert_eq!(lite(o.id.is_in(Vec::<i64>::new())), "1 = 0");
    assert_eq!(lite(!o.id.is_in(Vec::<i64>::new())), "NOT (1 = 0)");
}

#[test]
fn a_field_left_empty_filters_nothing() {
    let search = |name: Option<&str>, id: Option<i64>| {
        let c = customers();
        select(c.id)
            .from(c)
            .filter(name.map(|name| c.name.contains(name)))
            .filter(id.map(|id| c.id.eq(id)))
    };
    assert!(!sql(&search(None, None), Dialect::Sqlite).contains("WHERE"));
    assert!(
        sql(&search(None, Some(1)), Dialect::Sqlite).ends_with(r#"WHERE "customers"."id" = ?"#)
    );
    assert!(sql(&search(Some("a"), Some(1)), Dialect::Sqlite).contains(" AND "));
    assert_eq!(
        test(
            Dialect::Sqlite,
            orders().id.eq(1).and(None::<fluentsql::Condition>)
        ),
        test(
            Dialect::Sqlite,
            orders().id.eq(1).or(None::<fluentsql::Condition>)
        ),
    );
}

#[test]
fn a_column_that_is_true_or_false_is_a_condition() {
    let o = orders();
    assert_eq!(test(Dialect::Postgres, o.paid), r#""orders"."paid""#);
    assert_eq!(test(Dialect::SqlServer, o.paid), "[orders].[paid] = 1");
    assert_eq!(
        test(Dialect::SqlServer, !o.paid),
        "NOT ([orders].[paid] = 1)"
    );
    assert_eq!(
        test(Dialect::MySql, o.paid.eq(false)),
        "`orders`.`paid` = ?"
    );
    let i = order_items();
    let query = select(i.order_id).from(i).filter(i.active);
    assert!(sql(&query, Dialect::MySql).ends_with("`Order Items`.`active` <> 0"));
}

#[test]
fn a_text_typed_by_a_person_is_no_pattern() {
    let query = select(customers().id).from(customers());
    let params = |condition| {
        query
            .clone()
            .filter(condition)
            .to_sql(Dialect::SqlServer)
            .expect("written")
    };
    let found = params(customers().name.contains("50%_[a]!"));
    assert!(
        found
            .sql
            .ends_with("[customers].[name] LIKE @p1 ESCAPE '!'")
    );
    assert_eq!(found.params, [Value::Text("%50!%!_![a]!!%".into())]);
    let c = customers();
    assert_eq!(
        params(c.name.starts_with("a")).params,
        [Value::Text("a%".into())]
    );
    assert_eq!(
        params(c.name.ends_with("a")).params,
        [Value::Text("%a".into())]
    );
    let like = params(c.name.like("a_%"));
    assert!(like.sql.ends_with("LIKE @p1"));
    assert_eq!(like.params, [Value::Text("a_%".into())]);
}

#[test]
fn a_value_that_travels_as_text_says_what_it_is() {
    let o = orders();
    assert_eq!(
        test(Dialect::Postgres, o.total.ge("10.50")),
        r#""orders"."total" >= CAST($1::text AS numeric)"#
    );
    assert_eq!(
        test(Dialect::SqlServer, o.total.ge(99.9)),
        "[orders].[total] >= CAST(@p1 AS decimal(38, 1))"
    );
    assert_eq!(
        test(Dialect::MySql, o.total.ge("10.125")),
        "`orders`.`total` >= CAST(? AS DECIMAL(65, 3))"
    );
    assert_eq!(
        test(Dialect::Postgres, o.total.ge(10)),
        r#""orders"."total" >= $1"#
    );

    let c = customers();
    let end = |dialect, condition| {
        let text = sql(&select(c.id).from(c).filter(condition), dialect);
        text[text.find(" WHERE ").expect("a filter") + 7..].to_string()
    };
    assert_eq!(
        end(Dialect::Postgres, c.birth.eq("2000-01-31")),
        r#""customers"."birth" = CAST($1::text AS date)"#
    );
    assert_eq!(
        end(Dialect::SqlServer, c.since.lt("2026-12-31 10:00:00")),
        "[customers].[since] < CAST(@p1 AS datetime2)"
    );
    for (dialect, moment) in [
        (Dialect::Postgres, "CAST($1::text AS timestamptz)"),
        (Dialect::SqlServer, "CAST(@p1 AS datetimeoffset)"),
    ] {
        for text in ["2026-12-31T10:00:00-03:00", "2026-12-31T10:00:00Z"] {
            assert!(end(dialect, c.since.lt(text)).ends_with(moment));
        }
    }
    assert_eq!(
        end(Dialect::Sqlite, c.birth.lt(c.since)),
        r#""customers"."birth" < "customers"."since""#
    );
}

#[test]
fn a_type_of_postgres_compares_with_a_text() {
    let i = order_items();
    let query = select(i.order_id)
        .from(i)
        .filter(i.state.is_in(["new", "sent"]));
    assert!(sql(&query, Dialect::Postgres).ends_with(r#""state"::text IN ($1, $2)"#));
    assert!(sql(&query, Dialect::MySql).ends_with("`state` IN (?, ?)"));
}

#[test]
fn the_names_are_those_of_the_database() {
    let i = order_items();
    assert_eq!(
        sql(&select(i).from(i), Dialect::Postgres),
        r#"SELECT "Order Items"."Order", "Order Items"."type", "Order Items"."state", "Order Items"."active" FROM "sales"."Order Items" AS "Order Items""#
    );
    assert_eq!(i.order_id.name(), "Order");
}

#[test]
fn a_table_twice_takes_another_name() {
    let (a, b) = (customers(), customers().alias("b"));
    let query = select((a.name, b.name.alias("other")))
        .from(a)
        .join(b, b.birth.eq(a.birth).and(b.id.gt(a.id)));
    assert_eq!(
        sql(&query, Dialect::Sqlite),
        r#"SELECT "customers"."name", "b"."name" AS "other" FROM "customers" JOIN "customers" AS "b" ON "b"."birth" = "customers"."birth" AND "b"."id" > "customers"."id""#
    );
    assert_eq!(
        select(a.id)
            .from(a)
            .cross_join(customers())
            .to_sql(Dialect::Sqlite),
        Err(Error::RepeatedTable("customers".into()))
    );
}

#[test]
fn a_query_that_would_be_wrong_says_why() {
    let (c, o) = (customers(), orders());
    let on = || c.id.eq(o.customer_id);
    for dialect in EVERY {
        assert!(error(&select(o.id), dialect).contains("call `from`"));
        assert!(
            error(&select(Vec::<fluentsql::Item>::new()).from(o), dialect).contains("no column")
        );
        for query in [
            select(c.id).from(o),
            select(o.id).from(o).filter(c.id.eq(1)),
            select(o.id).from(o).order_by(c.id),
            // The join is of the table that only comes after.
            select(o.id).from(o).join(order_items(), on()).join(c, on()),
        ] {
            let message = error(&query, dialect);
            assert!(message.contains("`customers.id` is used"), "{message}");
        }
    }
    let full = select(o.id).from(o).full_join(c, on());
    assert_eq!(
        full.to_sql(Dialect::MySql)
            .expect_err("refused")
            .to_string(),
        "MySQL has no FULL JOIN"
    );
    assert!(sql(&full, Dialect::Postgres).contains(" FULL JOIN "));
    let page = select(o.id).from(o).offset(5);
    assert_eq!(
        page.to_sql(Dialect::SqlServer)
            .expect_err("refused")
            .to_string(),
        "SQL Server has no `offset` without an `order_by`"
    );
}

#[test]
fn a_quote_in_a_name_stays_in_the_name() {
    assert_eq!(Dialect::Postgres.quote(r#"a"b"#), r#""a""b""#);
    assert_eq!(Dialect::MySql.quote("a`b"), "`a``b`");
    assert_eq!(Dialect::SqlServer.quote("a]b"), "[a]]b]");
}

#[test]
fn firebird_is_told_the_type_of_each_value() {
    let (c, o) = (customers(), orders());
    let page = select(o.id).from(o).order_by(o.id).limit(10).offset(20);
    let statement = page.to_sql(Dialect::Firebird).expect("written");
    assert!(
        statement
            .sql
            .ends_with(r#"ORDER BY "orders"."id" ROWS ? TO ?"#)
    );
    assert_eq!(statement.params, [Value::Integer(21), Value::Integer(30)]);

    let end = |condition| {
        let query = select(o.id).from(o).filter(condition);
        let mut statement = query.to_sql(Dialect::Firebird).expect("written");
        let (_, test) = statement.sql.split_once(" WHERE ").expect("a filter");
        (test.to_string(), statement.params.remove(0))
    };
    let (sql, _) = end(o.total.ge("99.9"));
    assert_eq!(sql, r#""orders"."total" >= CAST(? AS DECIMAL(18, 1))"#);
    for (given, sent) in [
        ("2026-12-31T10:00:00Z", "2026-12-31 10:00:00 UTC"),
        (
            "2026-12-31T10:00:00.123456-03:00",
            "2026-12-31 10:00:00.1234 -03:00",
        ),
        ("2026-12-31 10:00", "2026-12-31 10:00"),
    ] {
        let query = select(c.id).from(c).filter(c.since.lt(given));
        let statement = query.to_sql(Dialect::Firebird).expect("written");
        assert_eq!(statement.params, [Value::Text(sent.to_string())]);
        let zoned = statement.sql.contains("WITH TIME ZONE");
        assert_eq!(zoned, sent.len() > 24 || sent.ends_with("UTC"), "{given}");
    }
    // The size goes by steps, so that another name is still the same statement.
    for (name, kind) in [
        ("Ana".to_string(), "VARCHAR(16) "),
        ("é".repeat(17), "VARCHAR(32) "),
        ("é".repeat(8_191), "VARCHAR(8191) "),
        ("é".repeat(8_192), "BLOB SUB_TYPE TEXT "),
    ] {
        let query = select(c.id).from(c).filter(c.name.eq(name));
        let sql = query.to_sql(Dialect::Firebird).expect("written").sql;
        assert!(sql.contains(kind), "{sql}");
    }
}
