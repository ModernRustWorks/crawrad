//! The text of totals, functions, choices, and queries inside others.

use fluentsql::prelude::*;
use fluentsql::types::{Decimal, Integer, Text};
use fluentsql::{Error, Placeholders, now, output, today};

mod schema {
    fluentsql::table! {
        people { id: Integer, name: Text, city: Text, birth: Date, boss_id: Integer }
        orders { id: Integer, person_id: Integer, total: Decimal, weight: Real, paid: Bool }
    }
}
use schema::{orders, people};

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

fn refused(query: &impl Query, dialect: Dialect) -> Error {
    query.to_sql(dialect).expect_err("refused")
}

/// How a column of `orders` is written, with the names bare.
fn item(dialect: Dialect, column: impl fluentsql::Selection) -> String {
    let text = sql(&select(column).from(orders()).cross_join(people()), dialect);
    let text = text.replace(['"', '`', '[', ']'], "");
    let end = text.find(" FROM orders").expect("a table");
    text[7..end].replace("orders.", "").replace("people.", "")
}

#[test]
fn a_group_and_its_totals() {
    let o = orders();
    let query = select((
        o.person_id,
        count_rows().alias("n"),
        o.total.sum().alias("total"),
    ))
    .from(o)
    .filter(o.paid)
    .group_by(o.person_id)
    .having(o.total.sum().gt(100))
    .order_by((o.total.sum().desc(), o.person_id));
    assert_eq!(
        sql(&query, Dialect::Postgres),
        r#"SELECT "orders"."person_id", COUNT(*) AS "n", SUM("orders"."total") AS "total" FROM "orders" WHERE "orders"."paid" GROUP BY "orders"."person_id" HAVING SUM("orders"."total") > $1 ORDER BY 3 DESC, "orders"."person_id""#
    );
}

#[test]
fn a_group_by_an_expression_is_the_one_selected() {
    let p = people();
    let place = p.city.coalesce("none");
    let query = select((place.clone().alias("place"), count_rows()))
        .from(p)
        .filter(p.name.ne("none"))
        .group_by(place);
    assert!(sql(&query, Dialect::Postgres).ends_with("GROUP BY 1"));
    let statement = query.to_sql(Dialect::SqlServer).expect("written");
    assert!(
        statement
            .sql
            .ends_with("<> @p1 GROUP BY COALESCE([people].[city], @p1)"),
        "{}",
        statement.sql
    );
    assert_eq!(statement.params, [Value::Text("none".into())]);
}

#[test]
fn each_database_has_its_way_to_say_a_function() {
    let (o, p) = (orders(), people());
    use Dialect::{MySql, Postgres, SqlServer, Sqlite};
    for (dialect, expected) in [
        (Sqlite, "SUM(id), AVG(id), LENGTH(name), (name || ?)"),
        (
            Postgres,
            "CAST(SUM(id) AS bigint), CAST(AVG(id) AS double precision), LENGTH(name), (name || $1)",
        ),
        (
            MySql,
            "CAST(SUM(id) AS SIGNED), CAST(AVG(id) AS DOUBLE), CHAR_LENGTH(name), CONCAT(name, ?)",
        ),
        (
            SqlServer,
            "SUM(CAST(id AS bigint)), AVG(CAST(id AS float)), (LEN(name + N'.') - 1), (name + @p1)",
        ),
    ] {
        let columns = (o.id.sum(), o.id.avg(), p.name.length(), p.name.concat("!"));
        assert_eq!(item(dialect, columns), expected);
    }
    assert_eq!(
        item(
            Postgres,
            (o.weight.round(2), o.total.round(1), o.weight.avg())
        ),
        "CAST(ROUND(CAST(weight AS numeric), 2) AS double precision), ROUND(total, 1), AVG(weight)"
    );
    assert_eq!(
        item(Sqlite, p.birth.year()),
        "CAST(strftime('%Y', birth) AS INTEGER)"
    );
    assert_eq!(
        item(Postgres, p.birth.month()),
        "CAST(EXTRACT(MONTH FROM birth) AS integer)"
    );
    assert_eq!(item(SqlServer, p.birth.day()), "DAY(birth)");
    assert_eq!(
        item(SqlServer, p.name.trim().lower()),
        "LOWER(LTRIM(RTRIM(name)))"
    );
    assert_eq!(item(MySql, p.name.substring(2, 3)), "SUBSTRING(name, 2, 3)");
    assert_eq!(item(MySql, (today(), now())), "CURRENT_DATE, NOW()");
    assert_eq!(
        item(Sqlite, p.city.count_distinct()),
        "COUNT(DISTINCT city)"
    );
}

#[test]
fn arithmetic_keeps_the_order_it_was_written_in() {
    let o = orders();
    assert_eq!(item(Dialect::Sqlite, (o.total + 1) * 2), "(total + ?) * ?");
    assert_eq!(
        item(Dialect::Sqlite, o.total - (o.total * o.id)),
        "total - (total * id)"
    );
    assert_eq!(
        item(Dialect::Sqlite, o.weight / 2 - 0.5),
        "(weight / ?) - ?"
    );
    let query = select(o.id)
        .from(o)
        .filter((o.total * 2).ge(o.weight + o.id));
    assert!(
        sql(&query, Dialect::Sqlite)
            .replace("\"orders\".", "")
            .ends_with(r#"WHERE ("total" * ?) >= ("weight" + "id")"#)
    );
}

#[test]
fn a_choice_takes_the_first_test_that_passes() {
    let o = orders();
    let size = case::<Text>()
        .when(o.total.ge(100), "large")
        .when(None::<fluentsql::Condition>, "never")
        .when(o.paid, "paid");
    assert_eq!(
        item(Dialect::SqlServer, size.clone().otherwise("small")),
        "CASE WHEN total >= @p1 THEN @p2 WHEN paid = 1 THEN @p3 ELSE @p4 END"
    );
    assert!(item(Dialect::Sqlite, size.or_null()).ends_with("THEN ? END"));
    let empty = select(case::<Text>().or_null()).from(o);
    assert_eq!(refused(&empty, Dialect::Sqlite), Error::EmptyCase);
}

#[test]
fn a_query_is_a_value_a_list_and_a_test() {
    let (p, o) = (people(), orders());
    let mine = select(o.total.max()).from(o).filter(o.person_id.eq(p.id));
    let query = select((p.name, mine.clone().value().alias("best")))
        .from(p)
        .filter(p.id.is_in(select(o.person_id).from(o).order_by(o.id)))
        .filter(!exists(select(o.id).from(o).filter(o.total.gt(mine))));
    assert_eq!(
        sql(&query, Dialect::Sqlite),
        r#"SELECT "people"."name", (SELECT MAX("orders"."total") FROM "orders" WHERE "orders"."person_id" = "people"."id") AS "best" FROM "people" WHERE "people"."id" IN (SELECT "orders"."person_id" FROM "orders") AND NOT (EXISTS (SELECT "orders"."id" FROM "orders" WHERE "orders"."total" > (SELECT MAX("orders"."total") FROM "orders" WHERE "orders"."person_id" = "people"."id")))"#
    );
    // What is inside is not seen from outside.
    let wrong = select(p.id)
        .from(p)
        .filter(exists(select(o.id).from(o)))
        .filter(o.paid);
    assert!(matches!(
        refused(&wrong, Dialect::Sqlite),
        Error::TableNotInQuery { .. }
    ));
    let first = select(o.person_id).from(o).order_by(o.id).limit(3);
    let query = select(p.id).from(p).filter(p.id.is_in(first));
    assert!(sql(&query, Dialect::MySql).contains("IN (SELECT * FROM (SELECT "));
    assert!(sql(&query, Dialect::SqlServer).contains("IN (SELECT TOP (@p1) "));
}

#[test]
fn queries_put_together() {
    let (p, o) = (people(), orders());
    let (a, b) = (select(p.id).from(p), select(o.id).from(o));
    let bare = |text: String| text.replace(['"', '`', '[', ']'], "");
    let ids = "SELECT people.id FROM people";
    let numbers = "SELECT orders.id FROM orders";
    let both = a.union(b.clone()).order_by(output("id").desc()).limit(3);
    assert_eq!(
        bare(sql(&both, Dialect::Postgres)),
        format!("{ids} UNION {numbers} ORDER BY id DESC LIMIT $1")
    );
    assert_eq!(
        bare(sql(&both, Dialect::SqlServer)),
        format!("SELECT TOP (@p1) * FROM ({ids} UNION {numbers}) AS part ORDER BY id DESC")
    );
    // `INTERSECT` would go first if it were not said.
    let mixed = a.union(b.clone()).intersect(a.clone());
    let chain = a.union_all(b.clone()).except(a.union(b.clone()));
    for query in [&mixed, &chain] {
        assert!(matches!(
            refused(query, Dialect::Firebird),
            Error::Unsupported { .. }
        ));
    }
    for &dialect in &EVERY[..4] {
        assert_eq!(
            bare(sql(&mixed, dialect)),
            format!("SELECT * FROM ({ids} UNION {numbers}) AS part INTERSECT {ids}")
        );
        assert_eq!(
            bare(sql(&chain, dialect)),
            format!(
                "{ids} UNION ALL {numbers} EXCEPT SELECT * FROM ({ids} UNION {numbers}) AS part"
            )
        );
    }
    let paged = a.clone().order_by(p.id).limit(1).union(b.clone());
    assert!(bare(sql(&paged, Dialect::Sqlite)).starts_with("SELECT * FROM (SELECT people.id"));
    let uneven = a.union(select((o.id, o.total)).from(o));
    assert_eq!(
        refused(&uneven, Dialect::Sqlite),
        Error::UnevenColumns { left: 1, right: 2 }
    );
}

#[test]
fn a_query_with_a_name_is_read_as_a_table() {
    let (p, o) = (people(), orders());
    let spent = with(
        "spent",
        select((o.person_id, o.total.sum().alias("total")))
            .from(o)
            .filter(o.total.gt(5))
            .group_by(o.person_id),
    );
    let large = with(
        "large",
        select(spent.column::<Integer>("person_id"))
            .from(&spent)
            .filter(spent.column::<Decimal>("total").gt(50)),
    );
    let query = select((p.name, spent.column::<Decimal>("total")))
        .from(p)
        .join(&spent, spent.column::<Integer>("person_id").eq(p.id))
        .filter(p.id.is_in(select(large.column::<Integer>("person_id")).from(&large)))
        .filter(p.id.lt(9));
    let statement = query.to_sql(Dialect::Postgres).expect("written");
    assert_eq!(
        statement.sql,
        r#"WITH "spent" AS (SELECT "orders"."person_id", SUM("orders"."total") AS "total" FROM "orders" WHERE "orders"."total" > $1 GROUP BY "orders"."person_id"), "large" AS (SELECT "spent"."person_id" FROM "spent" WHERE "spent"."total" > $2) SELECT "people"."name", "spent"."total" FROM "people" JOIN "spent" ON "spent"."person_id" = "people"."id" WHERE "people"."id" IN (SELECT "large"."person_id" FROM "large") AND "people"."id" < $3"#
    );
    assert_eq!(statement.params, [5, 50, 9].map(Value::Integer));

    let other = spent.alias("other");
    let twice = select(spent.column::<Decimal>("total")).from(&spent).join(
        &other,
        other
            .column::<Integer>("person_id")
            .ne(spent.column::<Integer>("person_id")),
    );
    let text = sql(&twice, Dialect::Sqlite);
    assert_eq!(text.matches("WITH").count(), 1);
    assert!(
        text.contains(r#"JOIN "spent" AS "other" ON "other"."person_id""#),
        "{text}"
    );
}

#[test]
fn a_query_with_a_name_that_is_wrong_says_why() {
    let (p, o) = (people(), orders());
    let ids = with("ids", select(p.id).from(p));
    let query = select(ids.column::<Integer>("idd")).from(&ids);
    assert_eq!(
        refused(&query, Dialect::Sqlite).to_string(),
        "the query `ids` gives no column `idd`"
    );
    let nameless = with("total", select(o.total.sum()).from(o));
    let query = select(nameless.column::<Decimal>("x")).from(&nameless);
    assert_eq!(
        refused(&query, Dialect::Sqlite),
        Error::NamelessColumn("total")
    );
    let same = with("ids", select(o.id).from(o));
    let query = select(ids.column::<Integer>("id"))
        .from(&ids)
        .filter(exists(select(same.column::<Integer>("id")).from(&same)));
    assert_eq!(
        refused(&query, Dialect::Sqlite),
        Error::RepeatedTable("ids".into())
    );
    // A named query does not see the tables of the one that uses it.
    let blind = with("blind", select(o.id).from(o).filter(o.id.eq(p.id)));
    let query = select(p.id)
        .from(p)
        .join(&blind, blind.column::<Integer>("id").eq(p.id));
    assert!(matches!(
        refused(&query, Dialect::Sqlite),
        Error::TableNotInQuery { .. }
    ));
}

#[test]
fn rows_go_in_from_a_query() {
    let (p, o) = (people(), orders());
    let late = with("late", select(o.person_id).from(o).filter(!o.paid));
    let who = late.column::<Integer>("person_id");
    let query = insert_into(p).from_query((p.id, p.city), select((who, who)).from(&late));
    let end = "SELECT late.person_id, late.person_id FROM late";
    let bare = |dialect| sql(&query, dialect).replace(['"', '`', '[', ']'], "");
    assert!(bare(Dialect::Postgres).starts_with("WITH late AS ("));
    assert!(bare(Dialect::Postgres).ends_with(&format!("INSERT INTO people (id, city) {end}")));
    let mysql = bare(Dialect::MySql);
    assert!(
        mysql.starts_with("INSERT INTO people (id, city) WITH late AS ("),
        "{mysql}"
    );
    assert!(mysql.ends_with(&format!(") {end}")), "{mysql}");
    let uneven = insert_into(p).from_query(p.id, select((o.id, o.id)).from(o));
    assert_eq!(
        refused(&uneven, Dialect::Sqlite),
        Error::UnevenColumns { left: 1, right: 2 }
    );
    let named = query
        .to_sql_with(Dialect::Sqlite, Placeholders::Named)
        .expect("written");
    assert!(named.params.is_empty());
}

/// The numbers from 1 to `last`, each found from the one before.
fn numbers(last: i64) -> fluentsql::With {
    with_recursive(
        "numbers",
        select(constant::<Integer>(1).alias("n"))
            .from(people())
            .filter(people().id.eq(1)),
        |found| {
            let n = found.column::<Integer>("n");
            select(n + 1).from(found).filter(n.lt(last))
        },
    )
}

#[test]
fn a_query_goes_on_from_its_own_rows() {
    let found = numbers(5);
    let n = found.column::<Integer>("n");
    let query = select(n).from(&found).filter(n.gt(2));
    let bare = |dialect| sql(&query, dialect).replace(['"', '`', '[', ']'], "");
    assert_eq!(
        bare(Dialect::MySql),
        "WITH RECURSIVE numbers AS (SELECT ? AS n FROM people WHERE people.id = ? UNION ALL \
         SELECT numbers.n + ? FROM numbers WHERE numbers.n < ?) \
         SELECT numbers.n FROM numbers WHERE numbers.n > ?"
    );
    assert!(bare(Dialect::SqlServer).starts_with("WITH numbers AS (SELECT @p1 AS n"));
    for dialect in [Dialect::Sqlite, Dialect::Postgres, Dialect::Firebird] {
        assert!(bare(dialect).starts_with("WITH RECURSIVE numbers AS (SELECT "));
        assert_eq!(bare(dialect).matches("RECURSIVE").count(), 1);
    }

    // One that reads its own rows makes the word stand before the others too.
    let o = orders();
    let late = with("late", select(o.person_id).from(o));
    let who = late.column::<Integer>("person_id");
    let both = select(who).from(&late).join(&found, n.eq(who));
    let text = sql(&both, Dialect::Sqlite);
    assert!(text.starts_with(r#"WITH RECURSIVE "late" AS ("#), "{text}");
}

#[test]
fn the_rows_found_so_far_are_not_read_elsewhere() {
    let mut kept = None;
    let _whole = with_recursive("ids", select(people().id).from(people()), |found| {
        kept = Some(found.clone());
        select(found.column::<Integer>("id")).from(found)
    });
    let kept = kept.expect("handed over");
    let id = kept.column::<Integer>("id");
    let query = select(id).from(&kept);
    assert_eq!(refused(&query, Dialect::Sqlite), Error::NotItself("ids"));

    // Nor by a query with a name of its own, which would be written before them.
    let hidden = with_recursive("ids", select(people().id).from(people()), |found| {
        let id = found.column::<Integer>("id");
        let inner = with("inner", select(id).from(found));
        select(inner.column::<Integer>("id")).from(&inner)
    });
    let query = select(hidden.column::<Integer>("id")).from(&hidden);
    assert_eq!(refused(&query, Dialect::Sqlite), Error::NotItself("ids"));

    let uneven = with_recursive("ids", select(people().id).from(people()), |found| {
        let id = found.column::<Integer>("id");
        select((id, id)).from(found)
    });
    let query = select(uneven.column::<Integer>("id")).from(&uneven);
    assert_eq!(
        refused(&query, Dialect::Sqlite),
        Error::UnevenColumns { left: 1, right: 2 }
    );
}
