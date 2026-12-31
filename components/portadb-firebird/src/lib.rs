//! Firebird for PortaDB, through the client of `rsfbclient` written in Rust.

use std::any::Any;
use std::net::{IpAddr, ToSocketAddrs as _};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use percent_encoding::percent_decode_str;
use rsfbclient::{Execute as _, FbError, Queryable as _, SimpleConnection, SqlType, StmtType};
use url::Url;

use portadb_core::capability::Capabilities;
use portadb_core::database::Database;
use portadb_core::dialect::{Dialect as _, FirebirdDialect, PreparedQuery};
use portadb_core::driver::{BoxFuture, Driver as DriverTrait, DriverConnection, DriverTransaction};
use portadb_core::error::Error;
use portadb_core::options::ConnectOptions;
use portadb_core::params::NamedParams;
use portadb_core::row::Row;
use portadb_core::value::Value;

/// The port a server of Firebird listens to, unless told.
const PORT: u16 = 3050;

/// Driver for Firebird 3 and newer.
#[derive(Debug, Default, Clone, Copy)]
pub struct Driver;

impl Driver {
    /// Creates a new `Driver` instance.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

/// Where a URL says the database is, and who asks for it.
#[derive(Debug, PartialEq, Eq)]
struct Address {
    host: String,
    port: u16,
    database: String,
    user: String,
    password: String,
}

/// Reads `firebird://user:password@host:3050/database`. The URL never goes in the error, for
/// it has the password.
fn address(url: &str) -> Result<Address, Error> {
    let wrong = |what: &str| Error::ConfigurationError(format!("Firebird URL: {what}"));
    let read = Url::parse(url).map_err(|error| wrong(&error.to_string()))?;
    if read.scheme() != "firebird" {
        return Err(wrong("it does not begin with `firebird://`"));
    }
    let plain = |text: &str| {
        percent_decode_str(text)
            .decode_utf8()
            .map(std::borrow::Cow::into_owned)
            .map_err(|_| wrong("what is after a `%` is not UTF-8"))
    };
    let host = read.host_str().filter(|host| !host.is_empty());
    let host = host.ok_or_else(|| wrong("it has no host"))?;
    let path = plain(read.path().trim_start_matches('/'))?;
    if path.is_empty() {
        return Err(wrong("it has no database"));
    }
    // An alias has no `/`, and a path of Windows has the letter of a drive. Any other begins
    // at the root of the server, as the one that a URL has after the host does.
    let database = if path.contains('/') && path.chars().nth(1) != Some(':') {
        format!("/{path}")
    } else {
        path
    };
    Ok(Address {
        host: plain(host)?.trim_matches(['[', ']']).to_string(),
        port: read.port().unwrap_or(PORT),
        database,
        user: plain(read.username())?,
        password: plain(read.password().unwrap_or_default())?,
    })
}

impl Address {
    /// Opens the database at the first address of the host where a server answers.
    fn open(&self) -> Result<SimpleConnection, FbError> {
        let mut last = None;
        for ip in places(&self.host, self.port)? {
            match self.open_at(ip) {
                Err(FbError::Io(error)) => last = Some(error),
                done => return done,
            }
        }
        let none = || std::io::Error::other(format!("`{}` has no address", self.host));
        Err(FbError::Io(last.unwrap_or_else(none)))
    }

    fn open_at(&self, ip: IpAddr) -> Result<SimpleConnection, FbError> {
        rsfbclient::builder_pure_rust()
            .host(ip.to_string())
            .port(self.port)
            .db_name(self.database.as_str())
            .user(self.user.as_str())
            .pass(self.password.as_str())
            // A statement kept ready holds its tables: for as long as this connection has
            // one, a change to a table waits in every other, and with no end.
            .stmt_cache_size(0)
            .connect()
            .map(Into::into)
    }
}

/// The addresses of `host`, those of version 4 first. In Windows `localhost` is `::1` before
/// it is `127.0.0.1`, and a server in a container, which has only the second, leaves the first
/// with no answer until the client gives up.
fn places(host: &str, port: u16) -> std::io::Result<Vec<IpAddr>> {
    let mut found: Vec<IpAddr> = (host, port)
        .to_socket_addrs()?
        .map(|place| place.ip())
        .collect();
    found.sort_by_key(IpAddr::is_ipv6);
    Ok(found)
}

impl DriverTrait for Driver {
    type Connection = Connection;

    fn name(&self) -> &'static str {
        "firebird"
    }

    fn supports_database(&self, database: Database) -> bool {
        database == Database::Firebird
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities::firebird()
    }

    async fn connect(&self, options: &ConnectOptions) -> Result<Connection, Error> {
        let to = address(&options.url)?;
        let open = move || to.open();
        let client = tokio::task::spawn_blocking(open)
            .await
            .map_err(stopped)?
            .map_err(|error| Error::ConnectionFailed(error.to_string()))?;
        Ok(Connection {
            shared: Arc::new(Shared {
                client: Mutex::new(Some(client)),
                left: AtomicBool::new(false),
            }),
        })
    }
}

/// An open connection. The client waits for the server, so each call to it goes to a thread
/// that may wait.
pub struct Connection {
    shared: Arc<Shared>,
}

struct Shared {
    client: Mutex<Option<SimpleConnection>>,
    /// A transaction was dropped with neither a commit nor a rollback, and is still open.
    left: AtomicBool,
}

impl Shared {
    /// The client, with no transaction that was left open.
    fn client(&self) -> Result<MutexGuard<'_, Option<SimpleConnection>>, Error> {
        // A call that panicked has left the client as the server's last answer did.
        let mut guard = self.client.lock().unwrap_or_else(PoisonError::into_inner);
        if self.left.swap(false, Ordering::AcqRel)
            && let Some(client) = guard.as_mut()
        {
            client.rollback().map_err(failed)?;
        }
        Ok(guard)
    }
}

impl Connection {
    /// `work` done with the client, where it may wait.
    async fn with<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut SimpleConnection) -> Result<T, FbError> + Send + 'static,
    ) -> Result<T, Error> {
        let shared = Arc::clone(&self.shared);
        let work = move || {
            let mut guard = shared.client()?;
            let client = guard
                .as_mut()
                .ok_or_else(|| Error::ConnectionLost("connection is closed".to_string()))?;
            work(client).map_err(failed)
        };
        tokio::task::spawn_blocking(work).await.map_err(stopped)?
    }

    async fn run(&self, sql: &str, params: &NamedParams) -> Result<u64, Error> {
        let (sql, params) = statement(sql, params)?;
        let count = self
            .with(move |client| client.execute(&sql, params))
            .await?;
        u64::try_from(count).map_err(|error| Error::QueryError(error.to_string()))
    }

    async fn rows(&self, sql: &str, params: &NamedParams) -> Result<Vec<Row>, Error> {
        let (sql, params) = statement(sql, params)?;
        let read = move |client: &mut SimpleConnection| {
            let found: Vec<rsfbclient::Row> = if one_row(client, &sql)? {
                vec![client.execute_returnable(&sql, params)?]
            } else {
                client.query(&sql, params)?
            };
            let names: Arc<[String]> = found
                .first()
                .map_or_else(Vec::new, |row| {
                    row.cols
                        .iter()
                        .map(|column| column.name.to_string())
                        .collect()
                })
                .into();
            Ok(found
                .into_iter()
                .map(|row| {
                    let values = row.cols.into_iter().map(value).collect();
                    Row::with_columns(Arc::clone(&names), values)
                })
                .collect())
        };
        self.with(read).await
    }
}

/// Whether `sql` answers with a row that comes with the end of it, and not with a cursor: an
/// `INSERT` of one row with a `RETURNING`, a procedure. Only the server knows for sure.
fn one_row(client: &mut SimpleConnection, sql: &str) -> Result<bool, FbError> {
    let first = sql.split_whitespace().next().unwrap_or_default();
    if ["SELECT", "WITH"]
        .iter()
        .any(|word| first.eq_ignore_ascii_case(word))
    {
        return Ok(false);
    }
    Ok(client.prepare_statement_type(sql)? == StmtType::ExecProcedure)
}

/// The statement as Firebird takes it: each value by its place.
fn statement(sql: &str, params: &NamedParams) -> Result<(String, Vec<SqlType>), Error> {
    let PreparedQuery { sql, params } = FirebirdDialect.prepare_query(sql, params)?;
    Ok((sql, params.into_iter().map(sent).collect()))
}

fn sent(value: Value) -> SqlType {
    // The most bytes a `VARCHAR` has.
    const LONGEST: usize = 32_765;
    match value {
        Value::Null => SqlType::Null,
        Value::Integer(value) => SqlType::Integer(value),
        Value::Real(value) => SqlType::Floating(value),
        Value::Text(value) if value.len() > LONGEST => SqlType::TextBlob(value),
        Value::Text(value) => SqlType::Text(value),
        Value::Blob(value) => SqlType::Binary(value),
        Value::Boolean(value) => SqlType::Boolean(value),
    }
}

/// A value of a row: a decimal and a date as the text of it, as the other drivers give them.
fn value(column: rsfbclient::Column) -> Value {
    // The numbers of the types in the protocol, whose lowest bit says that it may be `NULL`.
    const DATE: u32 = 570;
    const TIME: u32 = 560;
    match column.value {
        SqlType::Null => Value::Null,
        SqlType::Integer(value) => Value::Integer(value),
        SqlType::Int128(value) => {
            i64::try_from(value).map_or_else(|_| Value::Text(value.to_string()), Value::Integer)
        }
        SqlType::Floating(value) => Value::Real(value),
        SqlType::Boolean(value) => Value::Boolean(value),
        SqlType::Text(value) | SqlType::TextBlob(value) => Value::Text(value),
        SqlType::Binary(value) | SqlType::Octets(value) => Value::Blob(value),
        SqlType::Decimal(value) => Value::Text(value.to_string()),
        SqlType::Timestamp(value) => {
            let text = value.to_string();
            let (day, hour) = text.split_once(' ').unwrap_or((&text, ""));
            Value::Text(match column.raw_type & !1 {
                DATE => day.to_string(),
                TIME => hour.to_string(),
                _ => text,
            })
        }
        other => Value::Text(format!("{other:?}")),
    }
}

fn stopped(error: tokio::task::JoinError) -> Error {
    Error::ConnectionLost(error.to_string())
}

fn failed(error: FbError) -> Error {
    // The numbers Firebird gives its errors.
    const REPEATED: [u32; 2] = [335_544_349, 335_544_665];
    const UNRELATED: [u32; 3] = [335_544_466, 335_544_838, 335_544_839];
    // The network, in the four ways of losing it, and an attachment that was shut down
    const HUNG_UP: [u32; 5] = [
        335_544_648,
        335_544_721,
        335_544_726,
        335_544_727,
        335_544_856,
    ];
    match error {
        FbError::Io(error) => Error::ConnectionLost(error.to_string()),
        FbError::Other(message) => Error::QueryError(message),
        FbError::Sql {
            msg, diagnostics, ..
        } => {
            let any = |codes: &[u32]| diagnostics.gds_codes.iter().any(|c| codes.contains(c));
            if any(&HUNG_UP) {
                Error::ConnectionLost(msg)
            } else if any(&REPEATED) {
                Error::UniqueViolation {
                    constraint: None,
                    message: msg,
                }
            } else if any(&UNRELATED) {
                Error::ForeignKeyViolation {
                    constraint: None,
                    message: msg,
                }
            } else {
                Error::QueryError(msg)
            }
        }
    }
}

impl DriverConnection for Connection {
    async fn execute(&mut self, sql: &str, params: &NamedParams) -> Result<u64, Error> {
        self.run(sql, params).await
    }

    async fn query(&mut self, sql: &str, params: &NamedParams) -> Result<Vec<Row>, Error> {
        self.rows(sql, params).await
    }

    async fn begin_transaction(&mut self) -> Result<Box<dyn DriverTransaction + '_>, Error> {
        self.with(SimpleConnection::begin_transaction).await?;
        Ok(Box::new(Transaction {
            connection: self,
            open: true,
        }))
    }

    async fn ping(&mut self) -> Result<(), Error> {
        self.rows("SELECT 1 FROM RDB$DATABASE", &NamedParams::new())
            .await
            .map(|_| ())
    }

    async fn close(&mut self) -> Result<(), Error> {
        let shared = Arc::clone(&self.shared);
        let close = move || match shared.client()?.take() {
            Some(client) => client.close().map_err(failed),
            None => Ok(()),
        };
        tokio::task::spawn_blocking(close).await.map_err(stopped)?
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A transaction of a [`Connection`]. Dropped before its commit, it is rolled back.
pub struct Transaction<'a> {
    connection: &'a mut Connection,
    open: bool,
}

impl Transaction<'_> {
    fn still_open(&self) -> Result<(), Error> {
        if self.open {
            Ok(())
        } else {
            Err(Error::TransactionAlreadyClosed)
        }
    }

    async fn end(
        &mut self,
        how: fn(&mut SimpleConnection) -> Result<(), FbError>,
    ) -> Result<(), Error> {
        self.still_open()?;
        self.connection.with(how).await?;
        self.open = false;
        Ok(())
    }
}

impl DriverTransaction for Transaction<'_> {
    fn execute<'a>(
        &'a mut self,
        sql: &'a str,
        params: &'a NamedParams,
    ) -> BoxFuture<'a, Result<u64, Error>> {
        Box::pin(async move {
            self.still_open()?;
            self.connection.run(sql, params).await
        })
    }

    fn query<'a>(
        &'a mut self,
        sql: &'a str,
        params: &'a NamedParams,
    ) -> BoxFuture<'a, Result<Vec<Row>, Error>> {
        Box::pin(async move {
            self.still_open()?;
            self.connection.rows(sql, params).await
        })
    }

    fn commit<'a>(&'a mut self) -> BoxFuture<'a, Result<(), Error>> {
        Box::pin(self.end(SimpleConnection::commit))
    }

    fn rollback<'a>(&'a mut self) -> BoxFuture<'a, Result<(), Error>> {
        Box::pin(self.end(SimpleConnection::rollback))
    }
}

impl Drop for Transaction<'_> {
    fn drop(&mut self) {
        if !self.open {
            return;
        }
        // Whoever uses the connection next rolls it back first, if this has not yet.
        let shared = Arc::clone(&self.connection.shared);
        shared.left.store(true, Ordering::Release);
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn_blocking(move || drop(shared.client()));
        }
    }
}

#[cfg(test)]
#[path = "test/firebird/test.rs"]
mod tests;
