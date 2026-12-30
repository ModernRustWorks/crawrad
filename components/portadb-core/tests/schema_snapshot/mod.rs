use super::*;

fn column(name: &str, kind: &str, nullable: bool) -> ColumnSnapshot {
    ColumnSnapshot {
        name: name.to_owned(),
        kind: kind.to_owned(),
        nullable,
    }
}

fn contacts() -> SchemaSnapshot {
    let mut snapshot = SchemaSnapshot::new("sqlite");
    snapshot.tables.insert(
        "contacts".to_owned(),
        TableSnapshot {
            columns: vec![
                column("id", "INTEGER", false),
                column("name", "TEXT", true),
                column("email", "TEXT", true),
                column("city_id", "INTEGER", true),
            ],
        },
    );
    snapshot.tables.insert(
        "cities".to_owned(),
        TableSnapshot {
            columns: vec![column("id", "INTEGER", false), column("name", "TEXT", true)],
        },
    );
    snapshot
}

/// Proves a plain SELECT of known columns with a named parameter `:id` is accepted.
#[test]
fn select_known_columns_with_named_param_is_accepted() {
    let result = contacts().check_sql("SELECT id, name, email FROM contacts WHERE id = :id");
    assert_eq!(result, Ok(()));
}

/// Proves an unknown table is refused and the error message names it.
#[test]
fn unknown_table_is_refused() {
    let errors = contacts().check_sql("SELECT id FROM ghosts").unwrap_err();
    assert!(
        errors.iter().any(|message| message.contains("ghosts")),
        "expected error naming `ghosts`, got: {errors:?}"
    );
}

/// Proves an unknown column is refused and the error message names it.
#[test]
fn unknown_column_is_refused() {
    let errors = contacts()
        .check_sql("SELECT phone FROM contacts")
        .unwrap_err();
    assert!(
        errors.iter().any(|message| message.contains("phone")),
        "expected error naming `phone`, got: {errors:?}"
    );
}

/// Proves table and column names compare without ASCII case sensitivity.
#[test]
fn table_and_column_names_are_case_insensitive() {
    let result = contacts().check_sql("SELECT NAME FROM Contacts");
    assert_eq!(result, Ok(()));
}

/// Proves a JOIN with aliases accepts `ci.name` and refuses `ci.email` naming `email` and `cities`.
#[test]
fn join_aliases_check_against_aliased_table() {
    let accepted = contacts()
        .check_sql("SELECT c.id, ci.name FROM contacts c JOIN cities ci ON c.city_id = ci.id");
    assert_eq!(accepted, Ok(()));

    let errors = contacts()
        .check_sql("SELECT ci.email FROM contacts c JOIN cities ci ON c.city_id = ci.id")
        .unwrap_err();
    assert!(
        errors
            .iter()
            .any(|message| message.contains("email") && message.contains("cities")),
        "expected error naming `email` and `cities`, got: {errors:?}"
    );
}

/// Proves INSERT with a column list refuses an unknown column in the list.
#[test]
fn insert_unknown_column_is_refused() {
    let errors = contacts()
        .check_sql("INSERT INTO contacts (id, nope) VALUES (:id, :nope)")
        .unwrap_err();
    assert!(
        errors.iter().any(|message| message.contains("nope")),
        "expected error naming `nope`, got: {errors:?}"
    );
}

/// Proves UPDATE ... SET refuses an unknown column on the left-hand side.
#[test]
fn update_unknown_column_is_refused() {
    let errors = contacts()
        .check_sql("UPDATE contacts SET unknown_col = :x WHERE id = :id")
        .unwrap_err();
    assert!(
        errors.iter().any(|message| message.contains("unknown_col")),
        "expected error naming `unknown_col`, got: {errors:?}"
    );
}

/// Proves DELETE FROM an unknown table is refused and names the table.
#[test]
fn delete_from_unknown_table_is_refused() {
    let errors = contacts()
        .check_sql("DELETE FROM ghosts WHERE id = :id")
        .unwrap_err();
    assert!(
        errors.iter().any(|message| message.contains("ghosts")),
        "expected error naming `ghosts`, got: {errors:?}"
    );
}

/// Proves a SELECT column alias is usable in ORDER BY.
#[test]
fn select_alias_is_usable_in_order_by() {
    let result = contacts().check_sql("SELECT name AS n FROM contacts ORDER BY n");
    assert_eq!(result, Ok(()));
}

/// Proves a CTE disables column checking so unknown columns on the CTE are accepted.
#[test]
fn cte_disables_column_check() {
    let result = contacts()
        .check_sql("WITH recent AS (SELECT id FROM contacts) SELECT whatever FROM recent");
    assert_eq!(result, Ok(()));
}

/// Proves a subquery in FROM disables column checking the same way as a CTE.
#[test]
fn subquery_in_from_disables_column_check() {
    let result = contacts().check_sql("SELECT whatever FROM (SELECT id FROM contacts) sub");
    assert_eq!(result, Ok(()));
}

/// Proves an upsert referencing `excluded.name` is accepted.
#[test]
fn upsert_excluded_qualifier_is_accepted() {
    let result = contacts().check_sql(
        "INSERT INTO contacts (id, name) VALUES (:id, :name) \
         ON CONFLICT (id) DO UPDATE SET name = excluded.name",
    );
    assert_eq!(result, Ok(()));
}

/// Proves niladic SQL keywords like `CURRENT_TIMESTAMP` and aggregates like `COUNT(*)` are accepted.
#[test]
fn niladic_keyword_and_aggregate_are_accepted() {
    let result = contacts().check_sql("SELECT CURRENT_TIMESTAMP, COUNT(*) FROM contacts");
    assert_eq!(result, Ok(()));
}

/// Proves unparseable SQL is refused with a message containing `does not parse`.
#[test]
fn unparseable_sql_is_refused() {
    let errors = contacts().check_sql("SELECT FROM WHERE").unwrap_err();
    assert!(
        errors
            .iter()
            .any(|message| message.contains("does not parse")),
        "expected error containing `does not parse`, got: {errors:?}"
    );
}

/// Proves `to_json` followed by `from_json` round-trips the snapshot losslessly.
#[test]
fn json_round_trip_preserves_snapshot() {
    let original = contacts();
    let json = original.to_json();
    let restored = SchemaSnapshot::from_json(&json).unwrap();
    assert_eq!(restored, original);
}

/// Proves `from_json` refuses a snapshot whose version differs from `SNAPSHOT_VERSION`.
#[test]
fn from_json_refuses_wrong_version() {
    let mut snapshot = contacts();
    snapshot.version = SNAPSHOT_VERSION + 1;
    let err = SchemaSnapshot::from_json(&snapshot.to_json()).unwrap_err();
    assert!(
        err.contains("refresh"),
        "expected error telling user to refresh, got: {err}"
    );
}

/// A SQL Server snapshot reads SQL Server's own syntax: `TOP` and
/// `[bracketed]` names, which a generic parser refuses (#288).
#[test]
fn a_sqlserver_snapshot_reads_sqlserver_syntax() {
    let mut snapshot = contacts();
    snapshot.dialect = "mssql".to_string();
    assert_eq!(
        snapshot.check_sql("SELECT TOP 5 [name] FROM [contacts] WHERE [id] = @p1"),
        Ok(())
    );
    assert!(
        snapshot
            .check_sql("SELECT TOP 5 [phone] FROM [contacts]")
            .is_err()
    );
}

/// A table that is being made is not in the snapshot, and what comes after may use it.
#[test]
fn what_a_statement_makes_is_not_looked_for() {
    let contacts = contacts();
    for sql in [
        "CREATE TABLE orders (id INTEGER PRIMARY KEY, contact_id INTEGER REFERENCES contacts (id))",
        "CREATE TABLE orders (id INTEGER); INSERT INTO orders (id) VALUES (1)",
        "CREATE VIEW named AS SELECT id FROM contacts",
        "DROP TABLE IF EXISTS orders",
        "ALTER TABLE contacts ADD COLUMN phone TEXT",
    ] {
        assert_eq!(contacts.check_sql(sql), Ok(()), "{sql}");
    }
    let problems = contacts.check_sql("ALTER TABLE orders ADD COLUMN phone TEXT");
    assert!(problems.unwrap_err()[0].contains("orders"));
}

#[test]
fn the_tables_of_the_database_itself_are_known() {
    let mut snapshot = contacts();
    for (dialect, sql) in [
        ("sqlite", "SELECT name FROM sqlite_master"),
        (
            "postgres",
            "SELECT table_name FROM information_schema.tables",
        ),
        ("mssql", "SELECT name FROM sys.tables"),
        ("firebird", "SELECT CURRENT_DATE FROM RDB$DATABASE"),
        ("firebird", "SELECT FIRST 10 SKIP 5 name FROM contacts"),
    ] {
        snapshot.dialect = dialect.to_string();
        assert_eq!(snapshot.check_sql(sql), Ok(()), "{sql}");
    }
    let problems = snapshot
        .check_sql("SELECT phone FROM CONTACTS")
        .unwrap_err();
    assert!(problems[0].contains("phone"), "{problems:?}");
}
