use super::*;

fn named(names: &[&str]) -> Vec<String> {
    let mut taken = Vec::new();
    names
        .iter()
        .map(|name| ident(name, &mut taken).to_string())
        .collect()
}

#[test]
fn a_name_becomes_the_way_rust_writes_it() {
    assert_eq!(
        named(&[
            "customer_id",
            "CustomerName",
            "ORDER_DATE",
            "HTTPStatus",
            "Unit Price",
            "região",
            "address2",
            "Line1Text",
        ]),
        [
            "customer_id",
            "customer_name",
            "order_date",
            "http_status",
            "unit_price",
            "região",
            "address2",
            "line1_text",
        ]
    );
}

#[test]
fn a_name_rust_cannot_write_still_gets_one() {
    assert_eq!(
        named(&["type", "self", "2nd", "%", "a b", "a-b", "A_B"]),
        ["r#type", "self_", "n2nd", "n", "a_b", "a_b_2", "a_b_3"]
    );
}

#[test]
fn the_types_of_each_database_find_their_kind() {
    for (dialect, declared, expected) in [
        ("sqlite", "INTEGER", "Integer"),
        ("sqlite", "VARCHAR(80)", "Text"),
        ("sqlite", "", "Other"),
        ("postgres", "character varying", "Text"),
        ("postgres", "double precision", "Real"),
        ("postgres", "timestamp without time zone", "DateTime"),
        ("postgres", "time without time zone", "Time"),
        ("postgres", "numeric(10,2)", "Decimal"),
        ("postgres", "USER-DEFINED", "Other"),
        ("postgres", "ARRAY", "Other"),
        ("postgres", "integer[]", "Other"),
        ("postgres", "bit", "Other"),
        ("mysql", "tinyint", "Flag"),
        ("mysql", "tinyint(1)", "Flag"),
        ("mysql", "int unsigned", "Integer"),
        ("mysql", "enum('new','sent')", "Text"),
        ("mysql", "enum", "Text"),
        ("sqlserver", "tinyint", "Integer"),
        ("sqlserver", "bit", "Bool"),
        ("firebird", "BLOB SUB_TYPE TEXT", "Text"),
        ("firebird", "BLOB", "Bytes"),
        ("firebird", "DOUBLE PRECISION", "Real"),
        ("firebird", "DECFLOAT(34)", "Decimal"),
        ("firebird", "INT128", "Integer"),
        ("firebird", "TIMESTAMP WITH TIME ZONE", "DateTime"),
        ("sqlserver", "uniqueidentifier", "Uuid"),
        ("sqlserver", "datetime2", "DateTime"),
    ] {
        assert_eq!(kind(dialect, declared), expected, "{dialect} {declared}");
    }
}

#[test]
fn a_type_of_postgres_keeps_its_name() {
    let own = |declared| own("postgres", kind("postgres", declared), declared);
    assert_eq!(own("order_state").as_deref(), Some("order_state"));
    assert_eq!(own("inet").as_deref(), Some("inet"));
    for none in ["ARRAY", "USER-DEFINED", "bit varying", "integer", ""] {
        assert_eq!(own(none), None, "{none}");
    }
}

#[test]
fn a_snapshot_of_another_version_is_refused() {
    let error = |text| read(text).err().unwrap_or_default();
    assert!(error("{").contains("not a schema snapshot"));
    assert!(error(r#"{"version": 9, "tables": {}}"#).contains("version 9 is not 1"));
    assert!(error(r#"{"version": 1}"#).contains("tables"));
    assert_eq!(
        read(r#"{"version": 1, "tables": {}}"#).map(|t| t.len()),
        Ok(0)
    );
}

#[test]
fn its_own_name_comes_before_the_one_crawrad_writes() {
    let project = std::env::temp_dir().join(format!("fluentsql-beside-{}", std::process::id()));
    std::fs::create_dir_all(&project).expect("a folder");
    assert_eq!(super::beside(&project), "fluentsql-schema.json", "none yet");
    std::fs::write(project.join("portadb-schema.json"), "{}").expect("written");
    assert_eq!(super::beside(&project), "portadb-schema.json");
    std::fs::write(project.join("fluentsql-schema.json"), "{}").expect("written");
    assert_eq!(super::beside(&project), "fluentsql-schema.json");
    std::fs::remove_dir_all(&project).expect("removed");
}
