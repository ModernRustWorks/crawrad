//! A dataset with bound controls on a real server: the record moves, changes and is saved.
//!
//! It is here because this crate has the driver of every database. Each test needs the
//! address of a server: `PORTADB_POSTGRES_URL`, `PORTADB_MYSQL_URL` or `PORTADB_MSSQL_URL`.
//! Without it, it does nothing.

use crawrad_binding::PortaDbBridge;
use crawrad_binding::adapter::DatasetAdapter;

const TABLE: &str = "bound_proof";

fn field(rows: &DatasetAdapter, at: usize, name: &str) -> String {
    rows.collection().set_cursor(Some(at));
    rows.field(name).expect("the field").get()
}

fn run(url: &str, sql: &str) {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    rt.block_on(async {
        let options = portadb::ConnectOptions::new(url);
        let mut conn = portadb::Connection::connect(&options).await?;
        conn.execute(sql, &portadb::NamedParams::new()).await
    })
    .expect(sql);
}

fn a_dataset_works(variable: &str, key: &str) {
    let Ok(url) = std::env::var(variable) else {
        return;
    };
    for sql in [
        format!("DROP TABLE IF EXISTS {TABLE}"),
        format!("CREATE TABLE {TABLE} (id {key} PRIMARY KEY, name varchar(40), age int)"),
        format!("INSERT INTO {TABLE} (name, age) VALUES ('Ana', 30)"),
        format!("INSERT INTO {TABLE} (name, age) VALUES ('Bento', 41)"),
    ] {
        run(&url, &sql);
    }

    let rows = PortaDbBridge::open_table(&url, TABLE).expect("the table opens");
    assert_eq!(rows.collection().len(), 2);
    assert_eq!(field(&rows, 1, "name"), "Bento");
    rows.edit().expect("it can be changed");
    rows.field("age").expect("the field").set("42".to_string());
    rows.post().expect("it is saved");
    rows.insert().expect("a new record");
    rows.field("name")
        .expect("the field")
        .set("Davi".to_string());
    rows.post().expect("it is saved too");
    rows.refresh().expect("read again");
    assert_eq!(rows.collection().len(), 3);

    let again = PortaDbBridge::open_table(&url, TABLE).expect("it opens again");
    assert_eq!(field(&again, 1, "age"), "42");
    assert_eq!(field(&again, 2, "name"), "Davi");
    again.delete().expect("it goes");
    assert_eq!(again.collection().len(), 2);
}

#[test]
fn postgres() {
    a_dataset_works("PORTADB_POSTGRES_URL", "serial");
}

#[test]
fn mysql() {
    a_dataset_works("PORTADB_MYSQL_URL", "int AUTO_INCREMENT");
}

#[test]
fn sql_server() {
    a_dataset_works("PORTADB_MSSQL_URL", "int IDENTITY");
}
