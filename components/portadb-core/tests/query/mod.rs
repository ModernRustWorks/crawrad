use super::*;
use crate::dialect::{Dialect, MySqlDialect, PostgresDialect, SqlServerDialect, SqliteDialect};
use crate::params;

#[test]
fn test_prepare_query_basic() {
    let p = params![("id", 42i64), ("name", "Alice")];
    let prep = prepare_query("SELECT * FROM users WHERE id = :id AND name = :name", &p).unwrap();
    assert_eq!(prep.sql, "SELECT * FROM users WHERE id = ? AND name = ?");
    assert_eq!(
        prep.params,
        vec![Value::Integer(42), Value::Text("Alice".into())]
    );
}

#[test]
fn test_prepare_query_repeated_param() {
    let p = params![("val", 10i64)];
    let prep = prepare_query("SELECT * FROM t WHERE a = :val OR b = :val", &p).unwrap();
    assert_eq!(prep.sql, "SELECT * FROM t WHERE a = ? OR b = ?");
    assert_eq!(prep.params, vec![Value::Integer(10), Value::Integer(10)]);
}

#[test]
fn test_prepare_query_ignores_string_literals_and_escapes() {
    let p = params![("id", 1i64)];
    let sql = "SELECT 'hello :not_param and ''it'':param'' inside' FROM t WHERE id = :id";
    let prep = prepare_query(sql, &p).unwrap();
    assert_eq!(
        prep.sql,
        "SELECT 'hello :not_param and ''it'':param'' inside' FROM t WHERE id = ?"
    );
    assert_eq!(prep.params, vec![Value::Integer(1)]);
}

#[test]
fn test_prepare_query_ignores_comments_and_double_colon() {
    let p = params![("id", 100i64)];
    let sql = "-- comment with :ignored_param\n/* block with :ignored_too */ SELECT id::text FROM t WHERE id = :id";
    let prep = prepare_query(sql, &p).unwrap();
    assert_eq!(
        prep.sql,
        "-- comment with :ignored_param\n/* block with :ignored_too */ SELECT id::text FROM t WHERE id = ?"
    );
    assert_eq!(prep.params, vec![Value::Integer(100)]);
}

#[test]
fn test_prepare_query_missing_param_returns_error() {
    let p = params![("id", 1i64)];
    let sql = "SELECT * FROM t WHERE id = :id AND missing = :not_provided";
    let err = prepare_query(sql, &p).unwrap_err();
    assert!(matches!(err, Error::QueryError(_)));
}

#[test]
fn the_text_of_a_statement_keeps_its_accents() {
    let p = params![("id", 1i64)];
    let sql = "SELECT 'São Paulo', preço /* ação */ FROM cidades -- fim é aqui\nWHERE id = :id AND uf <> '東京'";
    let prep = prepare_query(sql, &p).unwrap();
    assert_eq!(prep.sql, sql.replace(":id", "?"));
}

#[test]
fn a_colon_in_a_quoted_name_is_not_a_parameter() {
    let p = params![("id", 1i64)];
    let sql = "SELECT \"hour:minute\", `a:b`, \"say \"\":x\"\"\" FROM t WHERE id = :id";
    let prep = prepare_query(sql, &p).unwrap();
    assert_eq!(prep.sql, sql.replace(":id", "?"));

    let sql = "SELECT [hour:minute], [a]]:b] FROM t WHERE id = :id";
    let prep = SqlServerDialect.prepare_query(sql, &p).unwrap();
    assert_eq!(prep.sql, sql.replace(":id", "@p1"));

    // In PostgreSQL a bracket is an array, and its bounds may be parameters.
    let p = params![("last", 3i64)];
    let prep = PostgresDialect
        .prepare_query("SELECT tags[1::last] FROM t", &p)
        .unwrap();
    assert_eq!(prep.sql, "SELECT tags[1::last] FROM t");
    let prep = PostgresDialect
        .prepare_query("SELECT tags[:last] FROM t", &p)
        .unwrap();
    assert_eq!(prep.sql, "SELECT tags[$1] FROM t");
}

#[test]
fn a_statement_that_ends_inside_a_comment_or_a_text_is_kept_whole() {
    let p = params![("id", 1i64)];
    for sql in [
        "SELECT 1 /* open",
        "SELECT 1 /*",
        "SELECT 'open",
        "SELECT 1 -- é",
        "SELECT :",
    ] {
        assert_eq!(prepare_query(sql, &p).unwrap().sql, sql);
    }
}

#[test]
fn a_quote_inside_a_name_is_doubled() {
    assert_eq!(SqliteDialect.quote_identifier("a\"b"), "\"a\"\"b\"");
    assert_eq!(PostgresDialect.quote_identifier("a\"b"), "\"a\"\"b\"");
    assert_eq!(MySqlDialect.quote_identifier("a`b"), "`a``b`");
    assert_eq!(SqlServerDialect.quote_identifier("a]b"), "[a]]b]");
}

#[test]
fn mysql_reads_a_backslash_in_a_text_and_a_hash_as_a_comment() {
    let p = params![("id", 1i64)];
    let sql = r"SELECT 'it\'s :x', 'end\\' FROM t # it's :y
WHERE id = :id";
    let prep = MySqlDialect.prepare_query(sql, &p).unwrap();
    assert_eq!(prep.sql, sql.replace(":id", "?"));

    // Elsewhere a backslash is a letter like any other.
    let sql = r"SELECT 'C:\' FROM t WHERE id = :id";
    let prep = PostgresDialect.prepare_query(sql, &p).unwrap();
    assert_eq!(prep.sql, sql.replace(":id", "$1"));

    let open = r"SELECT 'open\";
    assert_eq!(MySqlDialect.prepare_query(open, &p).unwrap().sql, open);
}

#[test]
fn a_name_written_twice_is_one_parameter_where_it_has_a_number() {
    let mut params = NamedParams::new();
    params.insert("a", 1_i64);
    params.insert("b", 2_i64);
    let sql = "SELECT :a, :b, :a";
    let numbered = crate::dialect::PostgresDialect
        .prepare_query(sql, &params)
        .expect("prepared");
    assert_eq!(numbered.sql, "SELECT $1, $2, $1");
    assert_eq!(numbered.params.len(), 2);
    let marked = crate::dialect::MySqlDialect
        .prepare_query(sql, &params)
        .expect("prepared");
    assert_eq!(marked.sql, "SELECT ?, ?, ?");
    assert_eq!(marked.params.len(), 3);
}
