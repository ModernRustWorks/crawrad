use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

use crawrad_ir::{Document, Node, Value};

use crate::{ConnectionOrigin, Filter, FilterOp, Probe, QueryTab, TableTab, Tree, connections};

type Handler = Box<dyn Fn(&[&str]) -> Result<String, String> + Send + Sync>;

struct FakeProbe {
    calls: Mutex<Vec<Vec<String>>>,
    handler: Handler,
}

impl FakeProbe {
    fn new<F>(handler: F) -> Self
    where
        F: Fn(&[&str]) -> Result<String, String> + Send + Sync + 'static,
    {
        Self {
            calls: Mutex::new(Vec::new()),
            handler: Box::new(handler),
        }
    }

    fn calls(&self) -> Vec<Vec<String>> {
        self.calls.lock().unwrap().clone()
    }
}

impl Probe for FakeProbe {
    fn call(&self, args: &[&str]) -> Result<String, String> {
        self.calls
            .lock()
            .unwrap()
            .push(args.iter().map(|s| (*s).to_string()).collect());
        (self.handler)(args)
    }
}

#[test]
fn connections_collects_form_and_added_urls_with_absolute_sqlite_paths() {
    let mut doc = Document::new("main_form", "Form");
    let conn = Node::new("conn_main", "Connection")
        .with_prop("name", Value::Str("ShopDB".into()))
        .with_prop("url", Value::Str("sqlite://data/shop.db".into()));
    doc.nodes.insert("conn_main".into(), conn);

    let project_dir = Path::new("/workspace/app");
    let added = vec![
        "postgres://localhost/analytics".to_string(),
        "sqlite://data/shop.db".to_string(), // duplicate of form URL
    ];

    let list = connections(&doc, Some(project_dir), &added, &[]);
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].name, "ShopDB");
    assert_eq!(list[0].url, "sqlite:///workspace/app/data/shop.db");
    assert_eq!(list[0].origin, ConnectionOrigin::Form);

    assert_eq!(list[1].name, "postgres://localhost/analytics");
    assert_eq!(list[1].url, "postgres://localhost/analytics");
    assert_eq!(list[1].origin, ConnectionOrigin::Added);
}

#[test]
fn tree_parses_snapshot_with_primary_keys() {
    let probe = FakeProbe::new(|args| {
        assert!(args.contains(&"--snapshot"));
        Ok(r#"{
            "version": 1,
            "dialect": "sqlite",
            "tables": {
                "contacts": {
                    "columns": [
                        {"name": "id", "type": "INTEGER", "nullable": true, "primary_key": true},
                        {"name": "name", "type": "TEXT", "nullable": false, "primary_key": false}
                    ]
                }
            }
        }"#
        .to_string())
    });

    let tree = Tree::load(&probe, "sqlite://shop.db").unwrap();
    assert_eq!(tree.dialect, "sqlite");
    assert_eq!(tree.tables.len(), 1);
    assert_eq!(tree.tables[0].name, "contacts");
    assert_eq!(tree.tables[0].columns[0].name, "id");
    assert!(tree.tables[0].columns[0].pk);
    assert!(!tree.tables[0].columns[1].nullable);
    assert!(!tree.tables[0].columns[1].pk);
}

#[test]
fn table_tab_edit_insert_delete_discard_save_cell_and_footer() {
    let probe = FakeProbe::new(|args| {
        if args.contains(&"--page") {
            return Ok(r#"{
                "columns": ["id", "name", "city"],
                "kinds": ["INTEGER", "TEXT", "TEXT"],
                "key": ["id"],
                "rows": [
                    ["1", "Ana", "Lisbon"],
                    ["2", "Bruno", "Porto"],
                    ["3", "Carla", "Lisbon"],
                    ["4", "Daniela", null]
                ],
                "total": 8
            }"#
            .to_string());
        }
        if let Some(pos) = args.iter().position(|a| *a == "--apply") {
            let json: serde_json::Value = serde_json::from_str(args[pos + 1]).unwrap();
            assert_eq!(json["table"], "contacts");
            let changes = json["changes"].as_array().unwrap();
            assert_eq!(changes.len(), 3);
            assert_eq!(changes[0]["kind"], "update");
            assert_eq!(changes[0]["key"]["id"], "4");
            assert_eq!(changes[0]["set"]["name"], "Daniela Kim");
            assert_eq!(changes[1]["kind"], "insert");
            assert_eq!(changes[1]["values"]["city"], "Rome");
            assert_eq!(changes[2]["kind"], "delete");
            assert_eq!(changes[2]["key"]["id"], "2");
            return Ok(r#"{"applied": 3}"#.to_string());
        }
        Err("unexpected probe call".to_string())
    });

    let mut tab = TableTab::new("sqlite://shop.db", "contacts");
    tab.load(&probe).unwrap();
    assert_eq!(tab.footer(), "4 of 8 rows");

    tab.add_filter(Filter::new("city", FilterOp::Eq, "Lisbon"));
    assert_eq!(tab.footer(), "4 of 8 rows · filtered");

    // Edit same cell twice: keeps the last value, cell() reflects pending value.
    tab.edit(3, "name", "Daniela X").unwrap();
    tab.edit(3, "name", "Daniela Kim").unwrap();
    assert_eq!(tab.cell(3, "name"), "Daniela Kim");
    assert_eq!(tab.pending_count(), 1);

    // Discard drops pending edits and cell() reverts to loaded value.
    tab.discard();
    assert_eq!(tab.pending_count(), 0);
    assert_eq!(tab.cell(3, "name"), "Daniela");

    // Queue update + insert + delete and save.
    tab.edit(3, "name", "Daniela Kim").unwrap();
    let mut new_row = BTreeMap::new();
    new_row.insert("name".to_string(), Some("New".to_string()));
    new_row.insert("city".to_string(), Some("Rome".to_string()));
    tab.insert(new_row);
    tab.delete(1).unwrap();
    assert_eq!(tab.pending_count(), 3);

    let applied = tab.save(&probe).unwrap();
    assert_eq!(applied, 3);
    assert_eq!(tab.pending_count(), 0);
    assert!(
        probe
            .calls()
            .iter()
            .any(|c| c.iter().any(|a| a == "--apply"))
    );
}

#[test]
fn query_tab_parameters_check_confirmation_and_macro_escaping() {
    let mut q = QueryTab::new(
        "sqlite://shop.db",
        "SELECT id, name::text FROM contacts WHERE city = :city AND note = ':not' AND id = :id",
    );
    assert_eq!(q.parameters(), vec!["city", "id"]);
    assert!(!q.needs_confirmation());

    // Check against snapshot reports unknown column.
    let tree = Tree::from_snapshot_json(
        r#"{
            "version": 1,
            "dialect": "sqlite",
            "tables": {
                "contacts": {
                    "columns": [
                        {"name": "id", "type": "INTEGER", "nullable": false, "primary_key": true},
                        {"name": "name", "type": "TEXT", "nullable": false, "primary_key": false}
                    ]
                }
            }
        }"#,
    )
    .unwrap();
    let snap = tree.to_schema_snapshot();
    q.sql = "SELECT unknown_col FROM contacts".to_string();
    q.check(&snap);
    assert!(!q.problems.is_empty());
    assert!(q.problems.iter().any(|p| p.contains("unknown_col")));

    // DELETE requires confirmation.
    let probe = FakeProbe::new(|args| {
        assert!(args.contains(&"--confirm"));
        Ok(r#"{"affected": 1}"#.to_string())
    });
    let mut del = QueryTab::new("sqlite://shop.db", "DELETE FROM contacts WHERE id = :id");
    assert!(del.needs_confirmation());
    let err = del.run(&probe, false).unwrap_err();
    assert!(err.contains("confirmation"), "{err}");
    assert!(probe.calls().is_empty());

    del.params.insert("id".into(), "4".into());
    del.run(&probe, true).unwrap();
    assert_eq!(del.result.as_ref().and_then(|r| r.affected), Some(1));

    // as_query_macro escapes quotes, backslashes, and newlines.
    let macro_q = QueryTab::new(
        "sqlite://shop.db",
        "SELECT \"a\"\nFROM contacts WHERE path = 'C:\\x'",
    );
    assert_eq!(
        macro_q.as_query_macro(),
        r#"portadb_derive::query!("SELECT \"a\"\nFROM contacts WHERE path = 'C:\\x'")"#
    );
}

#[test]
fn params_json_sends_exact_integers_as_numbers_and_keeps_the_rest_as_text() {
    let mut params = BTreeMap::new();
    params.insert("id".to_string(), "3".to_string());
    params.insert("neg".to_string(), "-7".to_string());
    params.insert("zip".to_string(), "0123".to_string());
    params.insert("city".to_string(), "Lisbon".to_string());
    params.insert("ratio".to_string(), "1.5".to_string());
    let json: serde_json::Value =
        serde_json::from_str(&crate::query_tab::params_json(&params)).unwrap();
    assert_eq!(json["id"], serde_json::json!(3));
    assert_eq!(json["neg"], serde_json::json!(-7));
    assert_eq!(json["zip"], serde_json::json!("0123"));
    assert_eq!(json["city"], serde_json::json!("Lisbon"));
    assert_eq!(json["ratio"], serde_json::json!("1.5"));
}

#[test]
fn problem_spans_locates_qualified_unqualified_case_insensitive_and_fallback() {
    let mut q = QueryTab::new("sqlite://shop.db", "SELECT c.Phone, name\nFROM contacts c");
    q.problems = vec![
        "no column `phone` in table `contacts`".to_string(),
        "no column `NAME` in table `contacts`".to_string(),
        "syntax error near FROM".to_string(),
        "missing `ghost` column".to_string(),
    ];
    let spans = q.problem_spans();
    assert_eq!(spans.len(), 4);
    assert_eq!(&q.sql[spans[0].start..spans[0].end], "c.Phone");
    assert_eq!(&q.sql[spans[1].start..spans[1].end], "name");
    assert_eq!(&q.sql[spans[2].start..spans[2].end], "SELECT c.Phone, name");
    assert_eq!(&q.sql[spans[3].start..spans[3].end], "SELECT c.Phone, name");
}

#[test]
fn sql_highlights_marks_keywords_and_parameters_outside_strings_comments_and_casts() {
    use crate::{SqlClass, sql_highlights};
    let sql = "select id, name::text FROM contacts -- select :ignored\nWHERE city = :city AND note = 'from :nope'";
    let spans = sql_highlights(sql);
    let pairs: Vec<(&str, SqlClass)> = spans.iter().map(|&(s, e, c)| (&sql[s..e], c)).collect();
    assert_eq!(
        pairs,
        vec![
            ("select", SqlClass::Keyword),
            ("FROM", SqlClass::Keyword),
            ("WHERE", SqlClass::Keyword),
            (":city", SqlClass::Parameter),
            ("AND", SqlClass::Keyword),
        ]
    );
}

#[test]
fn run_records_elapsed_ms_and_format_elapsed_formats_under_and_over_ten() {
    use crate::format_elapsed;
    let probe = FakeProbe::new(|_| {
        Ok(
            r#"{"columns":["id"],"kinds":["INTEGER"],"rows":[["1"]],"total":1,"truncated":false}"#
                .to_string(),
        )
    });
    let mut q = QueryTab::new("sqlite://shop.db", "SELECT id FROM contacts");
    q.run(&probe, false).unwrap();
    let res = q.result.as_ref().unwrap();
    assert!(res.elapsed_ms >= 0.0);
    assert_eq!(format_elapsed(1.24), "1.2 ms");
    assert_eq!(format_elapsed(9.94), "9.9 ms");
    assert_eq!(format_elapsed(10.0), "10 ms");
    assert_eq!(format_elapsed(42.7), "43 ms");
}

#[test]
fn log_run_formats_rows_affected_errors_and_caps_at_200_lines() {
    use crate::QueryResult;

    let mut q = QueryTab::new("sqlite://shop.db", "SELECT id FROM contacts");
    let one_row = QueryResult {
        columns: vec!["id".into()],
        kinds: vec!["INTEGER".into()],
        rows: vec![vec![Some("1".into())]],
        total: 1,
        truncated: false,
        affected: None,
        elapsed_ms: 4.2,
    };
    q.log_run("16:42:10", &Ok(one_row));
    assert_eq!(q.output.len(), 1);
    assert!(!q.output[0].error);
    assert_eq!(
        q.output[0].format_line(),
        "16:42:10  SELECT   1 row · 4.2 ms"
    );

    let eight_rows = QueryResult {
        columns: vec!["id".into()],
        kinds: vec!["INTEGER".into()],
        rows: vec![],
        total: 8,
        truncated: false,
        affected: None,
        elapsed_ms: 47.0,
    };
    q.log_run("16:42:11", &Ok(eight_rows));
    assert_eq!(
        q.output[1].format_line(),
        "16:42:11  SELECT   8 rows · 47 ms"
    );

    q.sql = "UPDATE contacts SET city = 'Paris' WHERE id = 1".to_string();
    let affected = QueryResult {
        columns: vec![],
        kinds: vec![],
        rows: vec![],
        total: 0,
        truncated: false,
        affected: Some(1),
        elapsed_ms: 46.0,
    };
    q.log_run("16:43:02", &Ok(affected));
    assert_eq!(
        q.output[2].format_line(),
        "16:43:02  UPDATE   1 affected · 46 ms"
    );

    q.sql = "SELECT * FROM contactz".to_string();
    q.log_run("16:44:15", &Err("no such table: contactz".to_string()));
    assert!(q.output[3].error);
    assert_eq!(
        q.output[3].format_line(),
        "16:44:15  SELECT   no such table: contactz"
    );

    // 200-line cap drops the oldest lines.
    for i in 0..205 {
        q.log_run("17:00:00", &Err(format!("err {i}")));
    }
    assert_eq!(q.output.len(), 200);
    assert_eq!(q.output[0].text, "err 5");
    assert_eq!(q.output[199].text, "err 204");
}

#[test]
fn check_value_follows_the_declared_type() {
    use crate::table_tab::check_value;
    assert!(check_value("age", "INTEGER", Some("42")).is_ok());
    assert!(check_value("age", "INTEGER", Some(" -7 ")).is_ok());
    let err = check_value("age", "INTEGER", Some("abc")).unwrap_err();
    assert_eq!(err, "`age` is INTEGER: \"abc\" is not a whole number");
    assert!(check_value("age", "bigint", Some("1.5")).is_err());
    assert!(check_value("price", "REAL", Some("80.5")).is_ok());
    assert!(check_value("price", "NUMERIC(10,2)", Some("1e3")).is_ok());
    assert!(check_value("price", "DOUBLE PRECISION", Some("NaN")).is_err());
    assert!(check_value("price", "DECIMAL", Some("ten")).is_err());
    assert!(check_value("ok", "BOOLEAN", Some("TRUE")).is_ok());
    assert!(check_value("ok", "BOOLEAN", Some("yes")).is_err());
    assert!(check_value("name", "TEXT", Some("anything")).is_ok());
    assert!(check_value("age", "INTEGER", None).is_ok());
}
