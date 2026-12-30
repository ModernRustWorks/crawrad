//! The text of `INSERT`, `UPDATE` and `DELETE` in each database.

use fluentsql::prelude::*;
use fluentsql::{Error, Placeholders};

mod schema {
    fluentsql::table! {
        people {
            id: Integer,
            name: Text,
            birth: Date,
            credit: Decimal,
            #[sql_type = "person_state"]
            state: Other,
            notes: Json,
        }
        cities { id: Integer }
        #[schema = "sales"]
        orders { id: Integer, total: Decimal }
    }
}
use schema::{cities, orders, people};

const EVERY: [Dialect; 4] = [
    Dialect::Sqlite,
    Dialect::Postgres,
    Dialect::MySql,
    Dialect::SqlServer,
];

fn sql(query: &impl Query, dialect: Dialect) -> String {
    query
        .to_sql(dialect)
        .expect("a query that can be written")
        .sql
}

fn refused(query: &impl Query, dialect: Dialect) -> String {
    query.to_sql(dialect).expect_err("refused").to_string()
}

#[test]
fn a_row_says_what_each_value_is() {
    let p = people();
    let query = insert_into(p).row((
        p.name.to("Ana"),
        p.birth.to("1990-01-31"),
        p.credit.to(Some(10.5)),
        p.state.to("new"),
        p.notes.to(None::<&str>),
    ));
    let statement = query.to_sql(Dialect::Postgres).expect("written");
    assert_eq!(
        statement.sql,
        r#"INSERT INTO "people" ("name", "birth", "credit", "state", "notes") VALUES ($1, CAST($2::text AS date), CAST($3::text AS numeric), CAST($4::text AS "person_state"), NULL)"#
    );
    assert_eq!(
        statement.params,
        ["Ana", "1990-01-31", "10.5", "new"].map(|text| Value::Text(text.into()))
    );
    assert_eq!(
        sql(&query, Dialect::SqlServer),
        "INSERT INTO [people] ([name], [birth], [credit], [state], [notes]) VALUES (@p1, CAST(@p2 AS date), CAST(@p3 AS decimal(38, 1)), @p4, NULL)"
    );
}

#[test]
fn the_new_rows_give_back_what_the_database_chose() {
    let p = people();
    let query = insert_into(p)
        .rows(["Ana", "Bruno"].map(|name| p.name.to(name)))
        .returning((p.id, p.name.alias("who")));
    assert_eq!(
        sql(&query, Dialect::Sqlite),
        r#"INSERT INTO "people" ("name") VALUES (?), (?) RETURNING "people"."id", "people"."name" AS "who""#
    );
    assert_eq!(
        sql(&query, Dialect::SqlServer),
        "INSERT INTO [people] ([name]) OUTPUT inserted.[id], inserted.[name] AS [who] VALUES (@p1), (@p2)"
    );
    assert!(refused(&query, Dialect::MySql).contains("LAST_INSERT_ID"));
}

#[test]
fn an_insert_that_makes_no_sense_says_why() {
    let (p, c) = (people(), cities());
    for dialect in EVERY {
        assert!(refused(&insert_into(p), dialect).contains("no row"));
        let empty = insert_into(p).row(None::<fluentsql::Assignment>);
        assert!(refused(&empty, dialect).contains("no column"));
        let uneven = insert_into(p)
            .row((p.id.to(1), p.name.to("Ana")))
            .row((p.name.to("Bruno"), p.id.to(2)));
        assert!(refused(&uneven, dialect).contains("row 2"));
        assert_eq!(
            refused(&insert_into(p).row(c.id.to(1)), dialect),
            "`cities.id` is not a column of `people`"
        );
        let twice = insert_into(p).row((p.id.to(1), p.id.to(2)));
        assert_eq!(refused(&twice, dialect), "`id` gets two values");
        // There is no row to read a column from.
        let read = insert_into(p).row(p.id.to(c.id));
        assert!(refused(&read, dialect).contains("not in the query"));
        let back = insert_into(p).row(p.id.to(1)).returning(c.id);
        assert!(back.to_sql(dialect).is_err());
    }
}

#[test]
fn many_rows_become_as_many_statements_as_it_takes() {
    let p = people();
    let query = insert_into(p).rows((0..2500).map(|n| (p.id.to(n), p.name.to("x"))));
    for (dialect, expected) in [
        (Dialect::Sqlite, &[2500][..]),
        (Dialect::Postgres, &[2500]),
        // 2098 parameters are 1049 rows, and it takes 1000 at a time.
        (Dialect::SqlServer, &[1000, 1000, 500]),
    ] {
        let batches = query
            .to_batches(dialect, Placeholders::Native)
            .expect("written");
        let rows: Vec<usize> = batches.iter().map(|b| b.params.len() / 2).collect();
        assert_eq!(rows, expected, "{dialect}");
    }
    assert_eq!(
        query.to_sql(Dialect::SqlServer),
        Err(Error::TooMany(Dialect::SqlServer))
    );
    let wide = insert_into(p).rows((0..20_000).map(|n| (p.id.to(n), p.name.to("x"))));
    assert_eq!(
        wide.to_sql(Dialect::Sqlite),
        Err(Error::TooMany(Dialect::Sqlite))
    );
    let none = insert_into(p).to_batches(Dialect::Sqlite, Placeholders::Native);
    assert_eq!(none, Err(Error::NoRows));
}

#[test]
fn an_update_changes_the_rows_it_says() {
    let p = people();
    let query = update(p)
        .set((p.name.to("Ana"), p.birth.to(None::<&str>)))
        .set(p.credit.to(p.id))
        .filter(p.id.eq(1))
        .filter(p.state.eq("new"));
    assert_eq!(
        sql(&query, Dialect::Postgres),
        r#"UPDATE "people" SET "name" = $1, "birth" = NULL, "credit" = "people"."id" WHERE "people"."id" = $2 AND "people"."state" = CAST($3::text AS "person_state")"#
    );
    assert_eq!(
        sql(&query, Dialect::MySql),
        "UPDATE `people` SET `name` = ?, `birth` = NULL, `credit` = `people`.`id` WHERE `people`.`id` = ? AND `people`.`state` = ?"
    );
}

#[test]
fn a_change_to_every_row_has_to_be_said() {
    let p = people();
    let asked: Option<i64> = None;
    let search = asked.map(|id| p.id.eq(id));
    for dialect in EVERY {
        let all = update(p).set(p.name.to("x"));
        assert_eq!(all.to_sql(dialect), Err(Error::EveryRow));
        assert!(!sql(&all.clone().all_rows(), dialect).contains("WHERE"));
        // A filter that came out empty is not a filter.
        assert_eq!(
            all.filter(search.clone()).to_sql(dialect),
            Err(Error::EveryRow)
        );
        let gone = delete_from(p).filter(search.clone());
        assert_eq!(gone.to_sql(dialect), Err(Error::EveryRow));
        assert!(!sql(&gone.all_rows(), dialect).contains("WHERE"));
        // And saying `all_rows` does not undo a filter.
        let some = delete_from(p).filter(p.id.eq(1)).all_rows();
        assert!(sql(&some, dialect).contains("WHERE"));
    }
}

#[test]
fn a_table_with_another_name_is_changed_by_it() {
    let (o, x) = (orders(), people().alias("x"));
    let gone = delete_from(o).filter(o.id.eq(1));
    assert_eq!(
        sql(&gone, Dialect::Postgres),
        r#"DELETE FROM "sales"."orders" AS "orders" WHERE "orders"."id" = $1"#
    );
    assert_eq!(
        sql(&gone, Dialect::SqlServer),
        "DELETE [orders] FROM [sales].[orders] AS [orders] WHERE [orders].[id] = @p1"
    );
    let changed = update(x).set(x.name.to("a")).filter(x.id.eq(1));
    assert_eq!(
        sql(&changed, Dialect::MySql),
        "UPDATE `people` AS `x` SET `name` = ? WHERE `x`.`id` = ?"
    );
    assert_eq!(
        sql(&changed, Dialect::SqlServer),
        "UPDATE [x] SET [name] = @p1 FROM [people] AS [x] WHERE [x].[id] = @p2"
    );
    let new = insert_into(o).row(o.id.to(1)).returning(o.id);
    assert_eq!(
        sql(&new, Dialect::Postgres),
        r#"INSERT INTO "sales"."orders" ("id") VALUES ($1) RETURNING "orders"."id""#
    );
}
