//! The tables of a snapshot, as a program uses them.

#![deny(warnings)]

use fluentsql::prelude::*;

// `order_items` is not used, and says nothing about it.
mod schema {
    fluentsql::schema!("tests/shop.json");
}
use schema::customers;

#[test]
fn the_tables_come_from_the_snapshot() {
    let c = customers();
    let query = select((c.customer_id, c.full_name))
        .from(c)
        .filter(c.active)
        .filter(c.r#type.eq("person"))
        .filter(c.birth_date.lt("2000-01-01"));
    assert_eq!(
        query.to_sql(Dialect::SqlServer).expect("written").sql,
        "SELECT [Customers].[CustomerId], [Customers].[Full Name] FROM [Customers] \
         WHERE [Customers].[Active] = 1 AND [Customers].[type] = @p1 \
         AND [Customers].[BirthDate] < CAST(@p2 AS date)"
    );
}
