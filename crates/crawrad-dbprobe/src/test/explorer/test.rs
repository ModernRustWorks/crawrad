use super::*;
use portadb_core::schema_snapshot::SchemaSnapshot;
use std::path::PathBuf;

fn temp_db(tag: &str) -> (PathBuf, String) {
    let db_path =
        std::env::temp_dir().join(format!("test_probe_exp_{tag}_{}.db", std::process::id()));
    let _ = std::fs::remove_file(&db_path);
    let url = format!("sqlite://{}", db_path.to_string_lossy());

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let engine = portadb::Engine::connect(&portadb::ConnectOptions::new(&url))
            .await
            .unwrap();
        engine
            .execute(
                "CREATE TABLE contacts (id INTEGER PRIMARY KEY, name TEXT NOT NULL, city TEXT, score INTEGER);",
                &portadb::params![],
            )
            .await
            .unwrap();
        for (id, name, city, score) in [
            (1, "Ana Silva", Some("Lisbon"), 10),
            (2, "Bruno Costa", Some("Porto"), 20),
            (3, "Carla Dias", Some("Lisbon"), 30),
            (4, "Daniela", None, 40),
            (5, "50% O'Brien", Some("Faro"), 50),
        ] {
            let mut params = portadb::NamedParams::new();
            params.insert("id", id as i64);
            params.insert("name", name);
            match city {
                Some(c) => params.insert("city", c),
                None => params.insert("city", portadb::Value::Null),
            }
            params.insert("score", score as i64);
            engine
                .execute(
                    "INSERT INTO contacts (id, name, city, score) VALUES (:id, :name, :city, :score)",
                    &params,
                )
                .await
                .unwrap();
        }
    });

    (db_path, url)
}

#[test]
fn page_supports_every_filter_op_pagination_and_primary_key() {
    let (db_path, url) = temp_db("filters");

    // eq + pagination (2 matching rows, limit 1, offset 1)
    let (code, out) = answer(&[
        "--url".into(),
        url.clone(),
        "--page".into(),
        "--table".into(),
        "contacts".into(),
        "--limit".into(),
        "1".into(),
        "--offset".into(),
        "1".into(),
        "--filters".into(),
        r#"[{"column":"city","op":"eq","value":"Lisbon"}]"#.into(),
    ]);
    assert_eq!(code, 0, "{out}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["key"], serde_json::json!(["id"]));
    assert_eq!(v["total"], 2);
    assert_eq!(v["rows"].as_array().unwrap().len(), 1);
    assert_eq!(v["rows"][0][0], "3");

    // ne
    let p = page(
        &url,
        "contacts",
        None,
        None,
        Some(r#"[{"column":"city","op":"ne","value":"Lisbon"}]"#),
    )
    .unwrap();
    assert_eq!(p.total, 2); // Porto, Faro (NULL is not <> 'Lisbon' in SQL)

    // contains
    let p = page(
        &url,
        "contacts",
        None,
        None,
        Some(r#"[{"column":"name","op":"contains","value":"an"}]"#),
    )
    .unwrap();
    assert_eq!(p.total, 2); // Ana Silva, Daniela

    // starts
    let p = page(
        &url,
        "contacts",
        None,
        None,
        Some(r#"[{"column":"name","op":"starts","value":"Bru"}]"#),
    )
    .unwrap();
    assert_eq!(p.total, 1);
    assert_eq!(p.rows[0][1].as_deref(), Some("Bruno Costa"));

    // gt & lt
    let p = page(&url, "contacts", None, None, Some(r#"[{"column":"score","op":"gt","value":"20"},{"column":"score","op":"lt","value":"50"}]"#)).unwrap();
    assert_eq!(p.total, 2); // 30, 40

    // is_null & not_null
    let p_null = page(
        &url,
        "contacts",
        None,
        None,
        Some(r#"[{"column":"city","op":"is_null"}]"#),
    )
    .unwrap();
    assert_eq!(p_null.total, 1);
    assert_eq!(p_null.rows[0][1].as_deref(), Some("Daniela"));

    let p_not_null = page(
        &url,
        "contacts",
        None,
        None,
        Some(r#"[{"column":"city","op":"not_null"}]"#),
    )
    .unwrap();
    assert_eq!(p_not_null.total, 4);

    let _ = std::fs::remove_file(&db_path);
}

#[test]
fn page_refuses_unknown_column_and_matches_quotes_and_percent_literally() {
    let (db_path, url) = temp_db("literal");

    let err = page(
        &url,
        "contacts",
        None,
        None,
        Some(r#"[{"column":"nonexistent","op":"eq","value":"x"}]"#),
    )
    .unwrap_err();
    assert!(err.contains("nonexistent"), "{err}");

    // '%' and '\'' must be matched literally, not as wildcard or SQL injection.
    let p_pct = page(
        &url,
        "contacts",
        None,
        None,
        Some(r#"[{"column":"name","op":"contains","value":"%"}]"#),
    )
    .unwrap();
    assert_eq!(p_pct.total, 1);
    assert_eq!(p_pct.rows[0][1].as_deref(), Some("50% O'Brien"));

    let p_quote = page(
        &url,
        "contacts",
        None,
        None,
        Some(r#"[{"column":"name","op":"eq","value":"50% O'Brien"}]"#),
    )
    .unwrap();
    assert_eq!(p_quote.total, 1);
    assert_eq!(p_quote.rows[0][0].as_deref(), Some("5"));

    let _ = std::fs::remove_file(&db_path);
}

#[test]
fn apply_commits_update_insert_delete_and_rolls_back_on_error() {
    let (db_path, url) = temp_db("apply");

    let batch = r#"{
        "table": "contacts",
        "changes": [
            {"kind": "update", "key": {"id": "4"}, "set": {"name": "Daniela Kim"}},
            {"kind": "insert", "values": {"id": "6", "name": "Elena", "city": "Rome", "score": "60"}},
            {"kind": "delete", "key": {"id": "2"}}
        ]
    }"#;
    let (code, out) = answer(&["--url".into(), url.clone(), "--apply".into(), batch.into()]);
    assert_eq!(code, 0, "{out}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["applied"], 3);

    let after = page(&url, "contacts", None, None, None).unwrap();
    assert_eq!(after.total, 5);
    assert!(
        after
            .rows
            .iter()
            .any(|r| r[0].as_deref() == Some("4") && r[1].as_deref() == Some("Daniela Kim"))
    );
    assert!(
        after
            .rows
            .iter()
            .any(|r| r[0].as_deref() == Some("6") && r[2].as_deref() == Some("Rome"))
    );
    assert!(!after.rows.iter().any(|r| r[0].as_deref() == Some("2")));

    // Now a failing batch: valid update followed by an insert violating NOT NULL on `name`.
    let failing = r#"{
        "table": "contacts",
        "changes": [
            {"kind": "update", "key": {"id": "1"}, "set": {"name": "SHOULD ROLL BACK"}},
            {"kind": "insert", "values": {"id": "7", "name": null, "city": "Madrid"}}
        ]
    }"#;
    let (fail_code, fail_out) = answer(&[
        "--url".into(),
        url.clone(),
        "--apply".into(),
        failing.into(),
    ]);
    assert_eq!(fail_code, 1, "{fail_out}");
    let fail_v: serde_json::Value = serde_json::from_str(&fail_out).unwrap();
    let err_msg = fail_v["error"].as_str().unwrap();
    assert!(
        err_msg.contains("change #1") && err_msg.contains("insert"),
        "{err_msg}"
    );

    // Table must be completely unchanged.
    let after_fail = page(&url, "contacts", None, None, None).unwrap();
    assert_eq!(after_fail.total, 5);
    assert!(
        after_fail
            .rows
            .iter()
            .any(|r| r[0].as_deref() == Some("1") && r[1].as_deref() == Some("Ana Silva"))
    );
    assert!(!after_fail.rows.iter().any(|r| r[0].as_deref() == Some("7")));

    let _ = std::fs::remove_file(&db_path);
}

#[test]
fn run_supports_params_and_requires_confirmation_for_mutations() {
    let (db_path, url) = temp_db("run");

    // SELECT with :city param
    let (code, out) = answer(&[
        "--url".into(),
        url.clone(),
        "--run".into(),
        "--sql".into(),
        "SELECT id, name FROM contacts WHERE city = :city ORDER BY id".into(),
        "--params".into(),
        r#"{"city":"Lisbon"}"#.into(),
    ]);
    assert_eq!(code, 0, "{out}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["total"], 2);
    assert_eq!(v["truncated"], false);
    assert_eq!(v["rows"][0][1], "Ana Silva");

    // DELETE without --confirm is refused
    let (refused_code, refused_out) = answer(&[
        "--url".into(),
        url.clone(),
        "--run".into(),
        "--sql".into(),
        "DELETE FROM contacts WHERE id = :id".into(),
        "--params".into(),
        r#"{"id":1}"#.into(),
    ]);
    assert_eq!(refused_code, 1, "{refused_out}");
    let rv: serde_json::Value = serde_json::from_str(&refused_out).unwrap();
    assert!(
        rv["error"].as_str().unwrap().contains("needs confirmation"),
        "{refused_out}"
    );

    // DELETE with --confirm succeeds
    let (ok_code, ok_out) = answer(&[
        "--url".into(),
        url.clone(),
        "--run".into(),
        "--sql".into(),
        "DELETE FROM contacts WHERE id = :id".into(),
        "--params".into(),
        r#"{"id":1}"#.into(),
        "--confirm".into(),
    ]);
    assert_eq!(ok_code, 0, "{ok_out}");
    let ov: serde_json::Value = serde_json::from_str(&ok_out).unwrap();
    assert_eq!(ov["affected"], 1);

    let _ = std::fs::remove_file(&db_path);
}

#[test]
fn snapshot_json_includes_primary_key_without_breaking_schema_snapshot() {
    let (db_path, url) = temp_db("snap_pk");

    let (code, json) = answer(&["--url".into(), url, "--snapshot".into()]);
    assert_eq!(code, 0, "{json}");

    // SchemaSnapshot::from_json still parses it cleanly.
    let parsed = SchemaSnapshot::from_json(&json).unwrap();
    assert!(parsed.table("contacts").is_some());

    // And the raw JSON includes primary_key on each column.
    let val: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(val["tables"]["contacts"]["columns"][0]["primary_key"], true);
    assert_eq!(
        val["tables"]["contacts"]["columns"][1]["primary_key"],
        false
    );

    let _ = std::fs::remove_file(&db_path);
}

#[test]
fn each_database_pages_as_it_can() {
    use portadb::{Database, dialect_for};

    assert_eq!(
        crate::page_sql(
            "[t]",
            " WHERE x = :p0",
            dialect_for(Database::SqlServer),
            10,
            20
        ),
        "SELECT * FROM [t] WHERE x = :p0 ORDER BY (SELECT NULL) OFFSET 20 ROWS FETCH NEXT 10 ROWS ONLY"
    );
    assert_eq!(
        crate::page_sql("\"t\"", "", dialect_for(Database::Postgres), 10, 20),
        "SELECT * FROM \"t\" LIMIT 10 OFFSET 20"
    );
    assert_eq!(
        crate::page_sql("\"T\"", "", dialect_for(Database::Firebird), 10, 20),
        "SELECT * FROM \"T\" OFFSET 20 ROWS FETCH NEXT 10 ROWS ONLY"
    );
}
