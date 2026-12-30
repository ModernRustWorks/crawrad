//! What the Data Explorer asks, asked of a real server. Each test needs the address of its
//! server and passes without one.

use serde_json::{Value, json};

use crate::{answer, apply_changes, page, run_sql, sample, sample_sql, snapshot_json};

fn text(cell: &str) -> Option<String> {
    Some(cell.to_string())
}

/// `words` is the type of the text, and `declared` the same one as the snapshot has it.
fn prove(variable: &str, dialect: &str, words: &str, declared: &str) {
    let Ok(url) = std::env::var(variable) else {
        return;
    };
    let url = url.as_str();
    let run = |sql: &str| run_sql(url, sql, None, true);
    drop(run("DROP TABLE probe_seen"));
    let make = format!(
        "CREATE TABLE probe_seen (id INT NOT NULL PRIMARY KEY, name {words}, price DECIMAL(9, 2))"
    );
    run(&make).expect("made");

    let changes: Vec<Value> = [(1, "Ana"), (2, "Bia"), (3, "100% Zé"), (4, "Caio")]
        .iter()
        .map(|(id, name)| {
            let values = json!({ "id": id, "name": name, "price": "12.50" });
            json!({ "kind": "insert", "values": values })
        })
        .collect();
    let apply = |changes: Value| {
        let asked = json!({ "table": "probe_seen", "changes": changes });
        apply_changes(url, &asked.to_string())
    };
    assert_eq!(apply(json!(changes)), Ok(4));
    let changed = json!([
        { "kind": "update", "key": { "id": 2 }, "set": { "name": "Bianca", "price": null } },
        { "kind": "delete", "key": { "id": 4 } },
    ]);
    assert_eq!(apply(changed), Ok(2));
    let refused = json!([
        { "kind": "delete", "key": { "id": 1 } },
        { "kind": "insert", "values": { "id": 2, "name": "again" } },
    ]);
    assert!(apply(refused).is_err(), "and the row 1 is still there");

    let all = page(url, "probe_seen", Some(2), Some(1), None).expect("a page");
    assert_eq!(all.total, 3);
    assert_eq!(all.key.len(), 1);
    assert_eq!(all.rows.len(), 2);
    for (filter, ids) in [
        (r#"[{"column":"name","op":"contains","value":"0% z"}]"#, ""),
        (r#"[{"column":"name","op":"contains","value":"0% Z"}]"#, "3"),
        (r#"[{"column":"name","op":"starts","value":"Bi"}]"#, "2"),
        (r#"[{"column":"id","op":"gt","value":"1"}]"#, "2,3"),
        (r#"[{"column":"price","op":"is_null"}]"#, "2"),
        (r#"[{"column":"price","op":"eq","value":"12.5"}]"#, "1,3"),
    ] {
        // SQL Server tells no capital from a small letter, as it is born.
        if ids.is_empty() && dialect == "mssql" {
            continue;
        }
        let found = page(url, "probe_seen", None, None, Some(filter)).expect(filter);
        let found: Vec<String> = found.rows.iter().flat_map(|row| row[0].clone()).collect();
        assert_eq!(found.join(","), ids, "{filter}");
    }

    let seen = sample(url, &all_name(url), 2).expect("a sample");
    assert_eq!((seen.rows.len(), seen.total), (2, 3));
    let query = "SELECT id, name FROM probe_seen WHERE id = 3;";
    let seen = sample_sql(url, query, 5).expect("a query");
    assert_eq!(seen.rows, [[text("3"), text("100% Zé")]]);

    let snapshot: Value = serde_json::from_str(&snapshot_json(url).expect("read")).expect("JSON");
    assert_eq!(snapshot["dialect"], dialect);
    let table = &snapshot["tables"][all_name(url)]["columns"];
    assert_eq!(table[0]["primary_key"], true, "{snapshot}");
    assert_eq!(table[1]["type"], declared, "{snapshot}");

    let (code, wrong) = answer(&[
        "--url".into(),
        url.into(),
        "--table".into(),
        "no_such".into(),
    ]);
    assert_eq!(code, 1, "{wrong}");
    run("DROP TABLE probe_seen").expect("clean");
}

/// The table as the database calls it: Firebird keeps a plain name in capitals.
fn all_name(url: &str) -> String {
    let name = "probe_seen";
    if url.starts_with("firebird") {
        name.to_uppercase()
    } else {
        name.to_string()
    }
}

#[test]
#[ignore = "needs a Firebird server: set PORTADB_FIREBIRD_URL"]
fn firebird() {
    prove(
        "PORTADB_FIREBIRD_URL",
        "firebird",
        "VARCHAR(20)",
        "VARCHAR(20)",
    );
}

#[test]
#[ignore = "needs a SQL Server: set PORTADB_MSSQL_URL"]
fn sql_server() {
    prove("PORTADB_MSSQL_URL", "mssql", "NVARCHAR(20)", "nvarchar");
}
