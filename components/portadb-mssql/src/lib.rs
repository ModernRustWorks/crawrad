use std::any::Any;
use std::future::Future;
use std::ops::ControlFlow;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use rust_decimal::Decimal;
use tiberius::{AuthMethod, Client, ColumnType, Config, EncryptionLevel, Query, Uuid};
use tokio::net::TcpStream;
use tokio_util::compat::{Compat, TokioAsyncWriteCompatExt};

use portadb_core::database::Database;
use portadb_core::dialect::{Dialect, SqlServerDialect};
use portadb_core::driver::{Driver as DriverTrait, DriverConnection, DriverTransaction};
use portadb_core::error::Error;
use portadb_core::options::ConnectOptions;
use portadb_core::params::NamedParams;
use portadb_core::row::Row;
use portadb_core::row_ref::{Converted, RowRef, RowVisitor, ValueRef as PortaDbValueRef};
use portadb_core::value::Value;

/// Driver for Microsoft SQL Server using the `tiberius` TDS client.
#[derive(Debug, Default, Clone, Copy)]
pub struct MsSqlDriver;

/// Standard alias for SQL Server driver.
pub type Driver = MsSqlDriver;
/// Standard alias for SQL Server connection.
pub type Connection = MsSqlConnection;
/// Standard alias for SQL Server transaction.
pub type Transaction<'a> = MsSqlTransaction<'a>;

impl MsSqlDriver {
    /// Creates a new `MsSqlDriver` instance.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParsedMssqlUrl {
    pub(crate) host: String,
    pub(crate) port: u16,
    pub(crate) database: Option<String>,
    pub(crate) user: Option<String>,
    pub(crate) password: Option<String>,
    pub(crate) trust_server_certificate: bool,
    pub(crate) encrypt: Option<bool>,
}

fn percent_decode(input: &str) -> Result<String, Error> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err(Error::ConfigurationError(
                    "truncated percent-encoding in SQL Server URL".to_string(),
                ));
            }
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).map_err(|_| {
                Error::ConfigurationError("invalid percent-encoding in SQL Server URL".to_string())
            })?;
            let byte = u8::from_str_radix(hex, 16).map_err(|_| {
                Error::ConfigurationError(format!("invalid hex escape '%{hex}' in SQL Server URL"))
            })?;
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| {
        Error::ConfigurationError("invalid UTF-8 in percent-decoded SQL Server URL".to_string())
    })
}

pub(crate) fn parse_mssql_url_parts(url: &str) -> Result<ParsedMssqlUrl, Error> {
    const MSSQL_SCHEME: &str = "mssql://";
    const SQLSERVER_SCHEME: &str = "sqlserver://";

    let rest = if url
        .get(..MSSQL_SCHEME.len())
        .is_some_and(|p| p.eq_ignore_ascii_case(MSSQL_SCHEME))
    {
        &url[MSSQL_SCHEME.len()..]
    } else if url
        .get(..SQLSERVER_SCHEME.len())
        .is_some_and(|p| p.eq_ignore_ascii_case(SQLSERVER_SCHEME))
    {
        &url[SQLSERVER_SCHEME.len()..]
    } else {
        return Err(Error::ConfigurationError(format!(
            "unsupported SQL Server URL scheme: expected 'mssql://' or 'sqlserver://' in '{url}'"
        )));
    };

    let (before_query, query_opt) = match rest.split_once('?') {
        Some((before, q)) => (before, Some(q)),
        None => (rest, None),
    };

    let (authority, database) = match before_query.split_once('/') {
        Some((auth, db)) if !db.is_empty() => (auth, Some(percent_decode(db)?)),
        Some((auth, _)) => (auth, None),
        None => (before_query, None),
    };

    if authority.is_empty() {
        return Err(Error::ConfigurationError(
            "missing host in SQL Server URL".to_string(),
        ));
    }

    let (user, password, host_port) = match authority.rsplit_once('@') {
        Some((userinfo, hp)) => {
            let (u, p) = match userinfo.split_once(':') {
                Some((raw_u, raw_p)) => (percent_decode(raw_u)?, percent_decode(raw_p)?),
                None => (percent_decode(userinfo)?, String::new()),
            };
            (Some(u), Some(p), hp)
        }
        None => (None, None, authority),
    };

    let (host, port) = if host_port.starts_with('[') {
        let end = host_port.find(']').ok_or_else(|| {
            Error::ConfigurationError("unclosed IPv6 host bracket in SQL Server URL".to_string())
        })?;
        let h = &host_port[1..end];
        let after = &host_port[end + 1..];
        let p = if let Some(port_str) = after.strip_prefix(':') {
            port_str.parse::<u16>().map_err(|_| {
                Error::ConfigurationError(format!("invalid port '{port_str}' in SQL Server URL"))
            })?
        } else if after.is_empty() {
            1433
        } else {
            return Err(Error::ConfigurationError(
                "invalid host/port in SQL Server URL".to_string(),
            ));
        };
        (h.to_string(), p)
    } else if let Some((h, port_str)) = host_port.rsplit_once(':') {
        let p = port_str.parse::<u16>().map_err(|_| {
            Error::ConfigurationError(format!("invalid port '{port_str}' in SQL Server URL"))
        })?;
        (h.to_string(), p)
    } else {
        (host_port.to_string(), 1433)
    };

    if host.is_empty() {
        return Err(Error::ConfigurationError(
            "missing host in SQL Server URL".to_string(),
        ));
    }

    let mut trust_server_certificate = false;
    let mut encrypt = None;

    if let Some(query) = query_opt {
        for pair in query.split('&').filter(|s| !s.is_empty()) {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            if k.eq_ignore_ascii_case("trust_server_certificate") {
                trust_server_certificate = v.eq_ignore_ascii_case("true") || v == "1";
            } else if k.eq_ignore_ascii_case("encrypt") {
                if v.eq_ignore_ascii_case("false") || v == "0" {
                    encrypt = Some(false);
                } else if v.eq_ignore_ascii_case("true") || v == "1" {
                    encrypt = Some(true);
                }
            }
        }
    }

    Ok(ParsedMssqlUrl {
        host,
        port,
        database,
        user,
        password,
        trust_server_certificate,
        encrypt,
    })
}

fn parse_mssql_url(url: &str) -> Result<Config, Error> {
    let parsed = parse_mssql_url_parts(url)?;
    let mut config = Config::new();
    config.host(&parsed.host);
    config.port(parsed.port);
    if let Some(db) = &parsed.database {
        config.database(db);
    }
    if let Some(user) = &parsed.user {
        let password = parsed.password.as_deref().unwrap_or("");
        config.authentication(AuthMethod::sql_server(user.as_str(), password));
    }
    if parsed.trust_server_certificate {
        config.trust_cert();
    }
    if let Some(encrypt) = parsed.encrypt {
        if encrypt {
            config.encryption(EncryptionLevel::Required);
        } else {
            config.encryption(EncryptionLevel::NotSupported);
        }
    }
    Ok(config)
}

impl DriverTrait for MsSqlDriver {
    type Connection = MsSqlConnection;

    fn name(&self) -> &'static str {
        "mssql"
    }

    fn supports_database(&self, database: Database) -> bool {
        matches!(database, Database::SqlServer)
    }

    fn capabilities(&self) -> portadb_core::capability::Capabilities {
        portadb_core::capability::Capabilities::sqlserver()
    }

    async fn connect(&self, options: &ConnectOptions) -> Result<Self::Connection, Error> {
        let config = parse_mssql_url(&options.url)?;
        let tcp = TcpStream::connect(config.get_addr())
            .await
            .map_err(|e| Error::ConnectionFailed(e.to_string()))?;
        tcp.set_nodelay(true)
            .map_err(|e| Error::ConnectionFailed(e.to_string()))?;

        let client = Client::connect(config, tcp.compat_write())
            .await
            .map_err(|e| Error::ConnectionFailed(e.to_string()))?;

        Ok(MsSqlConnection {
            inner: Arc::new(tokio::sync::Mutex::new(Some(client))),
            undo: Arc::default(),
        })
    }
}

/// Active connection handle backed by `tiberius::Client`.
pub struct MsSqlConnection {
    inner: Arc<tokio::sync::Mutex<Option<Client<Compat<TcpStream>>>>>,
    /// A transaction was let go, and its `ROLLBACK` is still to be sent.
    undo: Arc<AtomicBool>,
}

enum RowSink<'s, F, V> {
    Owned(F),
    Ref(&'s mut V),
}

struct NoVisitor;

impl RowVisitor for NoVisitor {
    fn visit<R: RowRef>(&mut self, _row: &R) -> Result<ControlFlow<()>, Error> {
        Ok(ControlFlow::Continue(()))
    }
}

struct MsSqlRowRef<'a> {
    columns: &'a [String],
    row: &'a tiberius::Row,
    converted: Converted,
}

impl<'a> RowRef for MsSqlRowRef<'a> {
    fn columns(&self) -> &[String] {
        self.columns
    }

    fn value(&self, index: usize) -> Result<PortaDbValueRef<'_>, Error> {
        if index >= self.columns.len() {
            return Err(Error::QueryError(format!(
                "column index {index} out of range (row has {} columns)",
                self.columns.len()
            )));
        }

        let col_type = self.row.columns()[index].column_type();

        match col_type {
            ColumnType::Null => Ok(PortaDbValueRef::Null),
            ColumnType::Bit | ColumnType::Bitn => {
                match self
                    .row
                    .try_get::<bool, _>(index)
                    .map_err(map_tiberius_error)?
                {
                    Some(b) => Ok(PortaDbValueRef::Boolean(b)),
                    None => Ok(PortaDbValueRef::Null),
                }
            }
            ColumnType::Int1 => {
                match self
                    .row
                    .try_get::<u8, _>(index)
                    .map_err(map_tiberius_error)?
                {
                    Some(n) => Ok(PortaDbValueRef::Integer(i64::from(n))),
                    None => Ok(PortaDbValueRef::Null),
                }
            }
            ColumnType::Int2 => {
                match self
                    .row
                    .try_get::<i16, _>(index)
                    .map_err(map_tiberius_error)?
                {
                    Some(n) => Ok(PortaDbValueRef::Integer(i64::from(n))),
                    None => Ok(PortaDbValueRef::Null),
                }
            }
            ColumnType::Int4 => {
                match self
                    .row
                    .try_get::<i32, _>(index)
                    .map_err(map_tiberius_error)?
                {
                    Some(n) => Ok(PortaDbValueRef::Integer(i64::from(n))),
                    None => Ok(PortaDbValueRef::Null),
                }
            }
            ColumnType::Int8 => {
                match self
                    .row
                    .try_get::<i64, _>(index)
                    .map_err(map_tiberius_error)?
                {
                    Some(n) => Ok(PortaDbValueRef::Integer(n)),
                    None => Ok(PortaDbValueRef::Null),
                }
            }
            ColumnType::Intn => decode_intn_ref(self.row, index),
            ColumnType::Float4 => {
                match self
                    .row
                    .try_get::<f32, _>(index)
                    .map_err(map_tiberius_error)?
                {
                    Some(f) => Ok(PortaDbValueRef::Real(f64::from(f))),
                    None => Ok(PortaDbValueRef::Null),
                }
            }
            ColumnType::Float8 => {
                match self
                    .row
                    .try_get::<f64, _>(index)
                    .map_err(map_tiberius_error)?
                {
                    Some(f) => Ok(PortaDbValueRef::Real(f)),
                    None => Ok(PortaDbValueRef::Null),
                }
            }
            ColumnType::Floatn => decode_floatn_ref(self.row, index),
            ColumnType::BigVarChar
            | ColumnType::BigChar
            | ColumnType::NVarchar
            | ColumnType::NChar
            | ColumnType::Text
            | ColumnType::NText
            | ColumnType::Xml => {
                match self
                    .row
                    .try_get::<&str, _>(index)
                    .map_err(map_tiberius_error)?
                {
                    Some(s) => Ok(PortaDbValueRef::Text(s)),
                    None => Ok(PortaDbValueRef::Null),
                }
            }
            ColumnType::BigVarBin | ColumnType::BigBinary | ColumnType::Image => {
                match self
                    .row
                    .try_get::<&[u8], _>(index)
                    .map_err(map_tiberius_error)?
                {
                    Some(b) => Ok(PortaDbValueRef::Blob(b)),
                    None => Ok(PortaDbValueRef::Null),
                }
            }
            _ => self
                .converted
                .value(index, self.columns.len(), || value_of(self.row, index)),
        }
    }
}

fn decode_intn_ref<'a>(row: &'a tiberius::Row, index: usize) -> Result<PortaDbValueRef<'a>, Error> {
    if let Ok(opt) = row.try_get::<i64, _>(index) {
        return Ok(opt.map_or(PortaDbValueRef::Null, PortaDbValueRef::Integer));
    }
    if let Ok(opt) = row.try_get::<i32, _>(index) {
        return Ok(opt.map_or(PortaDbValueRef::Null, |n| {
            PortaDbValueRef::Integer(i64::from(n))
        }));
    }
    if let Ok(opt) = row.try_get::<i16, _>(index) {
        return Ok(opt.map_or(PortaDbValueRef::Null, |n| {
            PortaDbValueRef::Integer(i64::from(n))
        }));
    }
    match row.try_get::<u8, _>(index).map_err(map_tiberius_error)? {
        Some(n) => Ok(PortaDbValueRef::Integer(i64::from(n))),
        None => Ok(PortaDbValueRef::Null),
    }
}

fn decode_floatn_ref<'a>(
    row: &'a tiberius::Row,
    index: usize,
) -> Result<PortaDbValueRef<'a>, Error> {
    if let Ok(opt) = row.try_get::<f64, _>(index) {
        return Ok(opt.map_or(PortaDbValueRef::Null, PortaDbValueRef::Real));
    }
    match row.try_get::<f32, _>(index).map_err(map_tiberius_error)? {
        Some(f) => Ok(PortaDbValueRef::Real(f64::from(f))),
        None => Ok(PortaDbValueRef::Null),
    }
}

impl MsSqlConnection {
    /// Escape hatch: provides access to the underlying [`tiberius::Client`] mutex.
    #[must_use]
    pub fn raw_conn(&self) -> &Arc<tokio::sync::Mutex<Option<Client<Compat<TcpStream>>>>> {
        &self.inner
    }

    async fn step_internal<F, V>(
        &self,
        sql: &str,
        params: &NamedParams,
        sink: &mut RowSink<'_, F, V>,
    ) -> Result<u64, Error>
    where
        F: FnMut(Row) -> ControlFlow<()> + Send,
        V: RowVisitor + Send,
    {
        let prepared = SqlServerDialect.prepare_query(sql, params)?;
        let mut guard = self.ready().await?;
        let client = guard
            .as_mut()
            .ok_or_else(|| Error::ConnectionLost("connection is closed".to_string()))?;

        let mut query = Query::new(prepared.sql);
        for p in &prepared.params {
            bind_mssql_param(&mut query, p);
        }

        use futures_util::TryStreamExt as _;
        let stream = query.query(client).await.map_err(map_tiberius_error)?;
        let mut row_stream = stream.into_row_stream();

        let mut columns: Option<Arc<[String]>> = None;
        let mut count = 0u64;

        while let Some(mssql_row) = row_stream.try_next().await.map_err(map_tiberius_error)? {
            let cols = columns.get_or_insert_with(|| {
                let column_names: Vec<String> = mssql_row
                    .columns()
                    .iter()
                    .map(|c| c.name().to_string())
                    .collect();
                column_names.into()
            });

            count += 1;
            match sink {
                RowSink::Owned(on_row) => {
                    let row = convert_tiberius_row(&mssql_row, cols)?;
                    if on_row(row).is_break() {
                        break;
                    }
                }
                RowSink::Ref(visitor) => {
                    let row_ref = MsSqlRowRef {
                        columns: cols,
                        row: &mssql_row,
                        converted: Converted::default(),
                    };
                    if visitor.visit(&row_ref)?.is_break() {
                        break;
                    }
                }
            }
        }

        Ok(count)
    }
}

type Held<'a> = tokio::sync::MutexGuard<'a, Option<Client<Compat<TcpStream>>>>;

/// Sends the `ROLLBACK` of a transaction that was let go. That there was none open any more
/// is no error; that the connection is gone is one.
async fn undo_what_was_let_go(held: &mut Held<'_>, undo: &AtomicBool) -> Result<(), Error> {
    if undo.load(Ordering::SeqCst)
        && let Some(conn) = held.as_mut()
    {
        let sent = run_batch(conn, "ROLLBACK;").await;
        if let Err(why @ Error::ConnectionLost(_)) = sent {
            return Err(why);
        }
        undo.store(false, Ordering::SeqCst);
    }
    Ok(())
}

impl MsSqlConnection {
    /// The connection, with nothing left open by who used it before.
    async fn ready(&self) -> Result<Held<'_>, Error> {
        let mut held = self.inner.lock().await;
        undo_what_was_let_go(&mut held, &self.undo).await?;
        Ok(held)
    }
}

impl DriverConnection for MsSqlConnection {
    async fn execute(&mut self, sql: &str, params: &NamedParams) -> Result<u64, Error> {
        let prepared = SqlServerDialect.prepare_query(sql, params)?;
        let mut guard = self.ready().await?;
        let client = guard
            .as_mut()
            .ok_or_else(|| Error::ConnectionLost("connection is closed".to_string()))?;

        if prepared.params.is_empty() && is_definition(&prepared.sql) {
            run_batch(client, &prepared.sql).await?;
            return Ok(0);
        }

        let mut query = Query::new(prepared.sql);
        for p in &prepared.params {
            bind_mssql_param(&mut query, p);
        }

        let result = query.execute(client).await.map_err(map_tiberius_error)?;
        Ok(result.total())
    }

    async fn query(&mut self, sql: &str, params: &NamedParams) -> Result<Vec<Row>, Error> {
        let mut rows = Vec::new();
        let on_row = |row: Row| {
            rows.push(row);
            ControlFlow::Continue(())
        };
        let mut sink = RowSink::<_, NoVisitor>::Owned(on_row);
        self.step_internal(sql, params, &mut sink).await?;
        Ok(rows)
    }

    async fn query_each<F: FnMut(Row) -> ControlFlow<()> + Send>(
        &mut self,
        sql: &str,
        params: &NamedParams,
        on_row: F,
    ) -> Result<u64, Error> {
        let mut sink = RowSink::<F, NoVisitor>::Owned(on_row);
        self.step_internal(sql, params, &mut sink).await
    }

    async fn query_each_ref<V: RowVisitor + Send>(
        &mut self,
        sql: &str,
        params: &NamedParams,
        visitor: &mut V,
    ) -> Result<u64, Error> {
        let mut sink = RowSink::<fn(Row) -> ControlFlow<()>, V>::Ref(visitor);
        self.step_internal(sql, params, &mut sink).await
    }

    async fn begin_transaction(&mut self) -> Result<Box<dyn DriverTransaction + '_>, Error> {
        {
            let mut guard = self.ready().await?;
            let client = guard
                .as_mut()
                .ok_or_else(|| Error::ConnectionLost("connection is closed".to_string()))?;
            run_batch(client, "BEGIN TRANSACTION;").await?;
        }

        let tx: Box<dyn DriverTransaction + '_> = Box::new(MsSqlTransaction {
            conn: self,
            is_active: true,
        });
        Ok(tx)
    }

    async fn ping(&mut self) -> Result<(), Error> {
        let mut held = self.ready().await?;
        let conn = held
            .as_mut()
            .ok_or_else(|| Error::ConnectionLost("connection is closed".to_string()))?;
        run_batch(conn, "SELECT 1;").await.map(|_| ())
    }

    async fn close(&mut self) -> Result<(), Error> {
        let mut guard = self.inner.lock().await;
        if let Some(client) = guard.take() {
            client.close().await.map_err(map_tiberius_error)?;
        }
        Ok(())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Transaction handle backed by `tiberius::Client`.
pub struct MsSqlTransaction<'a> {
    conn: &'a mut MsSqlConnection,
    is_active: bool,
}

impl DriverTransaction for MsSqlTransaction<'_> {
    fn execute<'a>(
        &'a mut self,
        sql: &'a str,
        params: &'a NamedParams,
    ) -> Pin<Box<dyn Future<Output = Result<u64, Error>> + Send + 'a>> {
        Box::pin(async move {
            if !self.is_active {
                return Err(Error::TransactionAlreadyClosed);
            }
            self.conn.execute(sql, params).await
        })
    }

    fn query<'a>(
        &'a mut self,
        sql: &'a str,
        params: &'a NamedParams,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<Row>, Error>> + Send + 'a>> {
        Box::pin(async move {
            if !self.is_active {
                return Err(Error::TransactionAlreadyClosed);
            }
            self.conn.query(sql, params).await
        })
    }

    fn commit<'a>(&'a mut self) -> Pin<Box<dyn Future<Output = Result<(), Error>> + Send + 'a>> {
        Box::pin(async move {
            if !self.is_active {
                return Err(Error::TransactionAlreadyClosed);
            }
            self.is_active = false;
            // Unless the server says that it is done
            self.conn.undo.store(true, Ordering::SeqCst);
            let mut guard = self.conn.inner.lock().await;
            let client = guard
                .as_mut()
                .ok_or_else(|| Error::ConnectionLost("connection is closed".to_string()))?;
            run_batch(client, "COMMIT;").await?;
            self.conn.undo.store(false, Ordering::SeqCst);
            Ok(())
        })
    }

    fn rollback<'a>(&'a mut self) -> Pin<Box<dyn Future<Output = Result<(), Error>> + Send + 'a>> {
        Box::pin(async move {
            if !self.is_active {
                return Err(Error::TransactionAlreadyClosed);
            }
            self.is_active = false;
            let mut guard = self.conn.inner.lock().await;
            let client = guard
                .as_mut()
                .ok_or_else(|| Error::ConnectionLost("connection is closed".to_string()))?;
            run_batch(client, "ROLLBACK;").await?;
            Ok(())
        })
    }
}

impl Drop for MsSqlTransaction<'_> {
    fn drop(&mut self) {
        if self.is_active {
            self.is_active = false;
            self.conn.undo.store(true, Ordering::SeqCst);
            // Now, to free what it holds. If there is no time for it, or no runtime, the
            // next command of this connection sends it first.
            if let Ok(runtime) = tokio::runtime::Handle::try_current() {
                let (inner, undo) = (Arc::clone(&self.conn.inner), Arc::clone(&self.conn.undo));
                runtime.spawn(async move {
                    let mut held = inner.lock().await;
                    let _ = undo_what_was_let_go(&mut held, &undo).await;
                });
            }
        }
    }
}

fn bind_mssql_param<'q>(query: &mut Query<'q>, val: &'q Value) {
    match val {
        Value::Null => query.bind(Option::<&'q str>::None),
        Value::Integer(i) => query.bind(*i),
        Value::Real(r) => query.bind(*r),
        Value::Text(s) => query.bind(s.as_str()),
        Value::Blob(b) => query.bind(b.as_slice()),
        Value::Boolean(b) => query.bind(*b),
    }
}

fn decode_intn_owned(row: &tiberius::Row, index: usize) -> Result<Value, Error> {
    if let Ok(opt) = row.try_get::<i64, _>(index) {
        return Ok(opt.map_or(Value::Null, Value::Integer));
    }
    if let Ok(opt) = row.try_get::<i32, _>(index) {
        return Ok(opt.map_or(Value::Null, |n| Value::Integer(i64::from(n))));
    }
    if let Ok(opt) = row.try_get::<i16, _>(index) {
        return Ok(opt.map_or(Value::Null, |n| Value::Integer(i64::from(n))));
    }
    match row.try_get::<u8, _>(index).map_err(map_tiberius_error)? {
        Some(n) => Ok(Value::Integer(i64::from(n))),
        None => Ok(Value::Null),
    }
}

fn decode_floatn_owned(row: &tiberius::Row, index: usize) -> Result<Value, Error> {
    if let Ok(opt) = row.try_get::<f64, _>(index) {
        return Ok(opt.map_or(Value::Null, Value::Real));
    }
    match row.try_get::<f32, _>(index).map_err(map_tiberius_error)? {
        Some(f) => Ok(Value::Real(f64::from(f))),
        None => Ok(Value::Null),
    }
}

/// The value at `index` of a row.
///
/// Numbers, texts and bytes are what they are; what [`Value`] has no kind for comes as text:
/// `decimal` and `money`, dates and times, and `uniqueidentifier`.
fn value_of(row: &tiberius::Row, index: usize) -> Result<Value, Error> {
    let col_type = row.columns()[index].column_type();
    Ok(match col_type {
        ColumnType::Null => Value::Null,
        ColumnType::Bit | ColumnType::Bitn => {
            match row.try_get::<bool, _>(index).map_err(map_tiberius_error)? {
                Some(b) => Value::Boolean(b),
                None => Value::Null,
            }
        }
        ColumnType::Int1 => match row.try_get::<u8, _>(index).map_err(map_tiberius_error)? {
            Some(n) => Value::Integer(i64::from(n)),
            None => Value::Null,
        },
        ColumnType::Int2 => match row.try_get::<i16, _>(index).map_err(map_tiberius_error)? {
            Some(n) => Value::Integer(i64::from(n)),
            None => Value::Null,
        },
        ColumnType::Int4 => match row.try_get::<i32, _>(index).map_err(map_tiberius_error)? {
            Some(n) => Value::Integer(i64::from(n)),
            None => Value::Null,
        },
        ColumnType::Int8 => match row.try_get::<i64, _>(index).map_err(map_tiberius_error)? {
            Some(n) => Value::Integer(n),
            None => Value::Null,
        },
        ColumnType::Intn => decode_intn_owned(row, index)?,
        ColumnType::Float4 => match row.try_get::<f32, _>(index).map_err(map_tiberius_error)? {
            Some(f) => Value::Real(f64::from(f)),
            None => Value::Null,
        },
        ColumnType::Float8 => match row.try_get::<f64, _>(index).map_err(map_tiberius_error)? {
            Some(f) => Value::Real(f),
            None => Value::Null,
        },
        ColumnType::Floatn => decode_floatn_owned(row, index)?,
        ColumnType::Decimaln | ColumnType::Numericn => {
            match row
                .try_get::<Decimal, _>(index)
                .map_err(map_tiberius_error)?
            {
                Some(d) => Value::Text(d.to_string()),
                None => Value::Null,
            }
        }
        ColumnType::Money | ColumnType::Money4 => {
            if let Ok(opt) = row.try_get::<Decimal, _>(index) {
                opt.map_or(Value::Null, |d| Value::Text(d.to_string()))
            } else {
                match row.try_get::<f64, _>(index).map_err(map_tiberius_error)? {
                    Some(f) => Value::Text(f.to_string()),
                    None => Value::Null,
                }
            }
        }
        ColumnType::BigVarChar
        | ColumnType::BigChar
        | ColumnType::NVarchar
        | ColumnType::NChar
        | ColumnType::Text
        | ColumnType::NText
        | ColumnType::Xml => match row.try_get::<&str, _>(index).map_err(map_tiberius_error)? {
            Some(s) => Value::Text(s.to_string()),
            None => Value::Null,
        },
        ColumnType::BigVarBin | ColumnType::BigBinary | ColumnType::Image => {
            match row.try_get::<&[u8], _>(index).map_err(map_tiberius_error)? {
                Some(b) => Value::Blob(b.to_vec()),
                None => Value::Null,
            }
        }
        ColumnType::Daten => {
            match row
                .try_get::<NaiveDate, _>(index)
                .map_err(map_tiberius_error)?
            {
                Some(d) => Value::Text(d.to_string()),
                None => Value::Null,
            }
        }
        ColumnType::Timen => {
            match row
                .try_get::<NaiveTime, _>(index)
                .map_err(map_tiberius_error)?
            {
                Some(t) => Value::Text(t.to_string()),
                None => Value::Null,
            }
        }
        ColumnType::Datetime
        | ColumnType::Datetime4
        | ColumnType::Datetime2
        | ColumnType::Datetimen => {
            match row
                .try_get::<NaiveDateTime, _>(index)
                .map_err(map_tiberius_error)?
            {
                Some(dt) => Value::Text(dt.to_string()),
                None => Value::Null,
            }
        }
        ColumnType::DatetimeOffsetn => {
            if let Ok(opt) = row.try_get::<DateTime<FixedOffset>, _>(index) {
                opt.map_or(Value::Null, |dt| Value::Text(dt.to_string()))
            } else {
                match row
                    .try_get::<DateTime<Utc>, _>(index)
                    .map_err(map_tiberius_error)?
                {
                    Some(dt) => Value::Text(dt.to_string()),
                    None => Value::Null,
                }
            }
        }
        ColumnType::Guid => match row.try_get::<Uuid, _>(index).map_err(map_tiberius_error)? {
            Some(u) => Value::Text(u.to_string()),
            None => Value::Null,
        },
        _ => {
            if let Ok(opt_s) = row.try_get::<&str, _>(index) {
                opt_s.map_or(Value::Null, |s| Value::Text(s.to_string()))
            } else if let Ok(opt_n) = row.try_get::<i64, _>(index) {
                opt_n.map_or(Value::Null, Value::Integer)
            } else {
                return Err(Error::TypeMismatch {
                    column: row.columns()[index].name().to_string(),
                    expected: "supported sqlserver type",
                    found: format!("{col_type:?}"),
                });
            }
        }
    })
}

fn convert_tiberius_row(mssql_row: &tiberius::Row, columns: &Arc<[String]>) -> Result<Row, Error> {
    let values = (0..columns.len())
        .map(|index| match value_of(mssql_row, index) {
            Err(Error::TypeMismatch { found, .. }) => Ok(Value::Text(format!(
                "<unsupported sqlserver type: {found}>"
            ))),
            value => value,
        })
        .collect::<Result<Vec<Value>, Error>>()?;

    Ok(Row::with_columns(Arc::clone(columns), values))
}

/// Whether `sql` begins by making or changing a thing of the database.
///
/// `CREATE VIEW`, `PROCEDURE`, `FUNCTION`, `TRIGGER` and `SCHEMA` have to be the first of
/// their batch, and in a parameterised call the parameters are, even when there are none.
/// None of them counts rows, so nothing is lost by the plain batch.
fn is_definition(sql: &str) -> bool {
    let mut rest = sql.trim_start();
    loop {
        let after = if let Some(comment) = rest.strip_prefix("--") {
            comment.split_once('\n')
        } else if let Some(comment) = rest.strip_prefix("/*") {
            comment.split_once("*/")
        } else {
            break;
        };
        rest = after.map_or("", |(_, rest)| rest.trim_start());
    }
    let first = rest.split(|c: char| !c.is_ascii_alphabetic()).next();
    first.is_some_and(|word| {
        word.eq_ignore_ascii_case("CREATE") || word.eq_ignore_ascii_case("ALTER")
    })
}

/// Sends `sql` as a plain batch, not as a parameterised call.
///
/// A parameterised call runs inside `sp_executesql`, and SQL Server refuses
/// to return from it with a transaction opened or closed in between
/// ("mismatching number of BEGIN and COMMIT statements"): `BEGIN
/// TRANSACTION`, `COMMIT` and `ROLLBACK` must go as a batch. Found against a
/// real SQL Server 2022 (#288).
async fn run_batch(
    client: &mut tiberius::Client<tokio_util::compat::Compat<tokio::net::TcpStream>>,
    sql: &str,
) -> Result<(), Error> {
    client
        .simple_query(sql)
        .await
        .map_err(map_tiberius_error)?
        .into_results()
        .await
        .map_err(map_tiberius_error)?;
    Ok(())
}

fn map_tiberius_error(err: tiberius::error::Error) -> Error {
    match err {
        tiberius::error::Error::Server(token_err) => {
            let code = token_err.code();
            let message = token_err.message().to_string();
            // SQL Server error numbers:
            // 2627: Violation of PRIMARY KEY / UNIQUE KEY constraint
            // 2601: Cannot insert duplicate key row with unique index
            // 547: Foreign key / check constraint conflict
            if code == 2627 || code == 2601 {
                Error::UniqueViolation {
                    constraint: None,
                    message,
                }
            } else if code == 547 {
                Error::ForeignKeyViolation {
                    constraint: None,
                    message,
                }
            } else {
                Error::QueryError(message)
            }
        }
        tiberius::error::Error::Io { message, .. } => Error::ConnectionLost(message),
        other => Error::from_engine(other),
    }
}

#[cfg(test)]
#[path = "test/mssql/test.rs"]
mod tests;
