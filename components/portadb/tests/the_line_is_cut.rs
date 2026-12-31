//! A record that was saved, and then the line was cut before the answer: the program must
//! not write it a second time.
#![cfg(all(feature = "pool", feature = "sqlx-sqlite"))]

use std::any::Any;
use std::sync::atomic::{AtomicBool, Ordering};

use portadb::drivers::{SqlxSqliteConnection, SqlxSqliteDriver};
use portadb::{
    Capabilities, ConnectOptions, Database, Dataset, DatasetSource, DatasetState, Driver,
    DriverConnection, DriverTransaction, Engine, Error, NamedParams, Row, Value,
};

/// The next record written is the last thing that goes through.
static CUT_AFTER_WRITING: AtomicBool = AtomicBool::new(false);
static IS_CUT: AtomicBool = AtomicBool::new(false);

/// SQLite, as a server without `RETURNING` at the other end of a line.
struct OverALine;
struct Line(SqlxSqliteConnection);

impl Driver for OverALine {
    type Connection = Line;

    fn name(&self) -> &'static str {
        "over-a-line"
    }

    fn supports_database(&self, database: Database) -> bool {
        database == Database::Sqlite
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities::relational_default()
    }

    async fn connect(&self, options: &ConnectOptions) -> Result<Line, Error> {
        SqlxSqliteDriver.connect(options).await.map(Line)
    }
}

impl DriverConnection for Line {
    async fn execute(&mut self, sql: &str, params: &NamedParams) -> Result<u64, Error> {
        let done = self.0.execute(sql, params).await?;
        if CUT_AFTER_WRITING.swap(false, Ordering::SeqCst) {
            IS_CUT.store(true, Ordering::SeqCst);
        }
        Ok(done)
    }

    async fn query(&mut self, sql: &str, params: &NamedParams) -> Result<Vec<Row>, Error> {
        match IS_CUT.swap(false, Ordering::SeqCst) {
            true => Err(Error::ConnectionLost("the line was cut".to_string())),
            false => self.0.query(sql, params).await,
        }
    }

    async fn begin_transaction(&mut self) -> Result<Box<dyn DriverTransaction + '_>, Error> {
        self.0.begin_transaction().await
    }

    async fn close(&mut self) -> Result<(), Error> {
        self.0.close().await
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[tokio::test]
async fn a_record_that_was_saved_is_not_saved_twice() {
    let file = std::env::temp_dir().join(format!("portadb-line-{}.db", std::process::id()));
    std::fs::write(&file, "").expect("an empty database");
    portadb::register_driver(OverALine);
    let url = format!("sqlite://{}", file.display().to_string().replace('\\', "/"));
    let options = ConnectOptions::new(url).with_engine("over-a-line");
    let engine = Engine::connect(&options).await.expect("connected");
    let none = NamedParams::new();
    engine
        .execute(
            "CREATE TABLE orders (id INTEGER PRIMARY KEY, item TEXT)",
            &none,
        )
        .await
        .expect("made");
    let orders = Dataset::open(&engine, DatasetSource::Table("orders".to_string()))
        .await
        .expect("open");

    orders.insert().expect("a new record");
    orders.set_field("item", "bread").expect("filled");
    CUT_AFTER_WRITING.store(true, Ordering::SeqCst);
    let why = orders.post().await.expect_err("the line was cut");
    assert!(why.to_string().contains("was saved"), "{why}");
    assert!(why.to_string().contains("the line was cut"), "{why}");
    assert_eq!(orders.state(), DatasetState::Browse, "nothing left to save");

    // Who presses Save again does not write it again
    assert!(orders.post().await.is_err());
    orders.refresh().await.expect("the line is back");
    assert_eq!(orders.len(), 1);
    let item = orders.row(0).expect("the record");
    assert_eq!(
        item.get_value("item").ok(),
        Some(&Value::Text("bread".into()))
    );
    drop((orders, engine));
    let _ = std::fs::remove_file(&file);
}
