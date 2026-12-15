use std::any::Any;
use std::borrow::Cow;
use std::future::Future;
use std::ops::ControlFlow;
use std::pin::Pin;
use std::sync::Arc;

use sqlx::types::Decimal;
use sqlx::types::chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use sqlx::{Column, Row as _, TypeInfo, ValueRef};

use portadb_core::database::Database;
use portadb_core::dialect::{Dialect, MySqlDialect};
use portadb_core::driver::{Driver as DriverTrait, DriverConnection, DriverTransaction};
use portadb_core::error::Error;
use portadb_core::options::ConnectOptions;
use portadb_core::params::NamedParams;
use portadb_core::row::Row;
use portadb_core::row_ref::{RowRef, RowVisitor, ValueRef as PortaDbValueRef};
use portadb_core::value::Value;

/// Driver for MySQL and MariaDB using the `sqlx` engine library.
#[derive(Debug, Default, Clone, Copy)]
pub struct SqlxMySqlDriver;

/// Standard alias for MySQL driver.
pub type Driver = SqlxMySqlDriver;
/// Standard alias for MySQL connection.
pub type Connection = SqlxMySqlConnection;
/// Standard alias for MySQL transaction.
pub type Transaction<'a> = SqlxMySqlTransaction<'a>;

impl SqlxMySqlDriver {
    /// Creates a new `SqlxMySqlDriver` instance.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

/// Rewrites `mariadb://` URLs to `mysql://` because `sqlx` only recognizes the
/// `mysql://` scheme even though MariaDB uses the same wire protocol.
fn normalize_mysql_url(url: &str) -> Cow<'_, str> {
    const MARIADB_SCHEME: &str = "mariadb://";
    if url
        .get(..MARIADB_SCHEME.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(MARIADB_SCHEME))
    {
        Cow::Owned(format!("mysql://{}", &url[MARIADB_SCHEME.len()..]))
    } else {
        Cow::Borrowed(url)
    }
}

impl DriverTrait for SqlxMySqlDriver {
    type Connection = SqlxMySqlConnection;

    fn name(&self) -> &'static str {
        "sqlx-mysql"
    }

    fn supports_database(&self, database: Database) -> bool {
        matches!(database, Database::MySql)
    }

    fn capabilities(&self) -> portadb_core::capability::Capabilities {
        portadb_core::capability::Capabilities::mysql()
    }

    async fn connect(&self, options: &ConnectOptions) -> Result<Self::Connection, Error> {
        use sqlx::Connection;
        let normalized_url = normalize_mysql_url(&options.url);
        let conn = sqlx::MySqlConnection::connect(normalized_url.as_ref())
            .await
            .map_err(map_sqlx_mysql_error)?;

        Ok(SqlxMySqlConnection {
            inner: Arc::new(tokio::sync::Mutex::new(Some(conn))),
        })
    }
}

/// Active connection handle backed by `sqlx::MySqlConnection`.
pub struct SqlxMySqlConnection {
    inner: Arc<tokio::sync::Mutex<Option<sqlx::MySqlConnection>>>,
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

struct SqlxMySqlRowRef<'a> {
    columns: &'a [String],
    row: &'a sqlx::mysql::MySqlRow,
}

/// Borrowed row view over a MySQL row.
///
/// Unlike the owned `Row` conversion which formats temporal values, overflowing
/// `BIGINT UNSIGNED` values, or unsupported MySQL types as owned `Value::Text`
/// strings, typed borrowed decoding returns [`Error::TypeMismatch`] when a value
/// cannot be borrowed directly without allocation.
impl<'a> RowRef for SqlxMySqlRowRef<'a> {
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
        let raw_val = self.row.try_get_raw(index).map_err(map_sqlx_mysql_error)?;
        if raw_val.is_null() {
            return Ok(PortaDbValueRef::Null);
        }
        let type_info = self.row.columns()[index].type_info();
        let type_name = type_info.name();

        match type_name {
            "BOOLEAN" | "BOOL" => {
                let b: bool = self.row.try_get(index).map_err(map_sqlx_mysql_error)?;
                Ok(PortaDbValueRef::Boolean(b))
            }
            "BIT" => {
                let b: bool = self.row.try_get(index).map_err(map_sqlx_mysql_error)?;
                Ok(PortaDbValueRef::Boolean(b))
            }
            "TINYINT" => {
                let n: i8 = self.row.try_get(index).map_err(map_sqlx_mysql_error)?;
                Ok(PortaDbValueRef::Integer(i64::from(n)))
            }
            "TINYINT UNSIGNED" => {
                let n: u8 = self.row.try_get(index).map_err(map_sqlx_mysql_error)?;
                Ok(PortaDbValueRef::Integer(i64::from(n)))
            }
            "SMALLINT" => {
                let n: i16 = self.row.try_get(index).map_err(map_sqlx_mysql_error)?;
                Ok(PortaDbValueRef::Integer(i64::from(n)))
            }
            "SMALLINT UNSIGNED" => {
                let n: u16 = self.row.try_get(index).map_err(map_sqlx_mysql_error)?;
                Ok(PortaDbValueRef::Integer(i64::from(n)))
            }
            "INT" | "MEDIUMINT" | "INTEGER" => {
                let n: i32 = self.row.try_get(index).map_err(map_sqlx_mysql_error)?;
                Ok(PortaDbValueRef::Integer(i64::from(n)))
            }
            "INT UNSIGNED" | "MEDIUMINT UNSIGNED" => {
                let n: u32 = self.row.try_get(index).map_err(map_sqlx_mysql_error)?;
                Ok(PortaDbValueRef::Integer(i64::from(n)))
            }
            "BIGINT" => {
                let n: i64 = self.row.try_get(index).map_err(map_sqlx_mysql_error)?;
                Ok(PortaDbValueRef::Integer(n))
            }
            "BIGINT UNSIGNED" => {
                let n: u64 = self.row.try_get(index).map_err(map_sqlx_mysql_error)?;
                if let Ok(signed) = i64::try_from(n) {
                    Ok(PortaDbValueRef::Integer(signed))
                } else {
                    Err(Error::TypeMismatch {
                        column: self.columns[index].clone(),
                        expected: "i64-compatible BIGINT UNSIGNED",
                        found: type_name.to_string(),
                    })
                }
            }
            "FLOAT" => {
                let f: f32 = self.row.try_get(index).map_err(map_sqlx_mysql_error)?;
                Ok(PortaDbValueRef::Real(f64::from(f)))
            }
            "DOUBLE" => {
                let f: f64 = self.row.try_get(index).map_err(map_sqlx_mysql_error)?;
                Ok(PortaDbValueRef::Real(f))
            }
            "CHAR" | "VARCHAR" | "TEXT" | "TINYTEXT" | "MEDIUMTEXT" | "LONGTEXT" | "ENUM"
            | "SET" | "JSON" => {
                let s: &str = self.row.try_get(index).map_err(map_sqlx_mysql_error)?;
                Ok(PortaDbValueRef::Text(s))
            }
            "DECIMAL" | "NUMERIC" => {
                // Borrowed RowRef cannot own a formatted String from Decimal.
                if let Ok(s) = self.row.try_get::<&str, _>(index) {
                    Ok(PortaDbValueRef::Text(s))
                } else {
                    Err(Error::TypeMismatch {
                        column: self.columns[index].clone(),
                        expected: "borrowed DECIMAL text",
                        found: type_name.to_string(),
                    })
                }
            }
            "BINARY" | "VARBINARY" | "BLOB" | "TINYBLOB" | "MEDIUMBLOB" | "LONGBLOB" => {
                let b: &[u8] = self.row.try_get(index).map_err(map_sqlx_mysql_error)?;
                Ok(PortaDbValueRef::Blob(b))
            }
            _ => {
                if let Ok(s) = self.row.try_get::<&str, _>(index) {
                    Ok(PortaDbValueRef::Text(s))
                } else if let Ok(n) = self.row.try_get::<i64, _>(index) {
                    Ok(PortaDbValueRef::Integer(n))
                } else {
                    Err(Error::TypeMismatch {
                        column: self.columns[index].clone(),
                        expected: "supported mysql type",
                        found: type_name.to_string(),
                    })
                }
            }
        }
    }
}

impl SqlxMySqlConnection {
    /// Escape hatch: provides access to the underlying [`sqlx::MySqlConnection`] mutex.
    #[must_use]
    pub fn raw_conn(&self) -> &Arc<tokio::sync::Mutex<Option<sqlx::MySqlConnection>>> {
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
        // MySQL uses `?` positional placeholders rather than PostgreSQL's `$1`.
        let prepared = MySqlDialect.prepare_query(sql, params)?;
        let mut guard = self.inner.lock().await;
        let conn = guard
            .as_mut()
            .ok_or_else(|| Error::ConnectionLost("connection is closed".to_string()))?;

        let mut query = sqlx::query(sqlx::AssertSqlSafe(prepared.sql));
        for p in &prepared.params {
            query = bind_mysql_param(query, p);
        }

        use futures_util::TryStreamExt as _;
        use sqlx::Executor as _;
        let mut stream = conn.fetch(query);

        let mut columns: Option<Arc<[String]>> = None;
        let mut count = 0u64;

        while let Some(mysql_row) = stream.try_next().await.map_err(map_sqlx_mysql_error)? {
            let cols = columns.get_or_insert_with(|| {
                let column_names: Vec<String> = mysql_row
                    .columns()
                    .iter()
                    .map(|c| c.name().to_string())
                    .collect();
                column_names.into()
            });

            count += 1;
            match sink {
                RowSink::Owned(on_row) => {
                    let row = convert_sqlx_mysql_row(&mysql_row, cols)?;
                    if on_row(row).is_break() {
                        break;
                    }
                }
                RowSink::Ref(visitor) => {
                    let row_ref = SqlxMySqlRowRef {
                        columns: cols,
                        row: &mysql_row,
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

impl DriverConnection for SqlxMySqlConnection {
    async fn execute(&mut self, sql: &str, params: &NamedParams) -> Result<u64, Error> {
        let prepared = MySqlDialect.prepare_query(sql, params)?;
        let mut guard = self.inner.lock().await;
        let conn = guard
            .as_mut()
            .ok_or_else(|| Error::ConnectionLost("connection is closed".to_string()))?;

        let mut query = sqlx::query(sqlx::AssertSqlSafe(prepared.sql));
        for p in &prepared.params {
            query = bind_mysql_param(query, p);
        }

        use sqlx::Executor as _;
        let result = conn.execute(query).await.map_err(map_sqlx_mysql_error)?;

        Ok(result.rows_affected())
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
            let mut guard = self.inner.lock().await;
            let conn = guard
                .as_mut()
                .ok_or_else(|| Error::ConnectionLost("connection is closed".to_string()))?;
            use sqlx::Executor as _;
            conn.execute("BEGIN;").await.map_err(map_sqlx_mysql_error)?;
        }

        let tx: Box<dyn DriverTransaction + '_> = Box::new(SqlxMySqlTransaction {
            conn: self,
            is_active: true,
        });
        Ok(tx)
    }

    async fn close(&mut self) -> Result<(), Error> {
        let mut guard = self.inner.lock().await;
        if let Some(conn) = guard.take() {
            use sqlx::Connection;
            conn.close().await.map_err(map_sqlx_mysql_error)?;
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

/// Transaction handle backed by `sqlx::MySqlConnection`.
pub struct SqlxMySqlTransaction<'a> {
    conn: &'a mut SqlxMySqlConnection,
    is_active: bool,
}

impl DriverTransaction for SqlxMySqlTransaction<'_> {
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
            let mut guard = self.conn.inner.lock().await;
            let conn = guard
                .as_mut()
                .ok_or_else(|| Error::ConnectionLost("connection is closed".to_string()))?;
            use sqlx::Executor as _;
            conn.execute("COMMIT;")
                .await
                .map_err(map_sqlx_mysql_error)?;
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
            let conn = guard
                .as_mut()
                .ok_or_else(|| Error::ConnectionLost("connection is closed".to_string()))?;
            use sqlx::Executor as _;
            conn.execute("ROLLBACK;")
                .await
                .map_err(map_sqlx_mysql_error)?;
            Ok(())
        })
    }
}

impl Drop for SqlxMySqlTransaction<'_> {
    fn drop(&mut self) {
        if self.is_active {
            self.is_active = false;
            let inner_clone = Arc::clone(&self.conn.inner);
            tokio::spawn(async move {
                if let Ok(mut guard) = inner_clone.try_lock()
                    && let Some(conn) = guard.as_mut()
                {
                    use sqlx::Executor as _;
                    let _ = conn.execute("ROLLBACK;").await;
                }
            });
        }
    }
}

fn bind_mysql_param<'q>(
    query: sqlx::query::Query<'q, sqlx::MySql, sqlx::mysql::MySqlArguments>,
    val: &'q Value,
) -> sqlx::query::Query<'q, sqlx::MySql, sqlx::mysql::MySqlArguments> {
    match val {
        Value::Null => query.bind(Option::<String>::None),
        Value::Integer(i) => query.bind(*i),
        Value::Real(r) => query.bind(*r),
        Value::Text(s) => query.bind(s.as_str()),
        Value::Blob(b) => query.bind(b.as_slice()),
        Value::Boolean(b) => query.bind(*b),
    }
}

fn convert_sqlx_mysql_row(
    mysql_row: &sqlx::mysql::MySqlRow,
    columns: &Arc<[String]>,
) -> Result<Row, Error> {
    let col_count = columns.len();
    let mut values = Vec::with_capacity(col_count);

    for i in 0..col_count {
        let raw_val = mysql_row.try_get_raw(i).map_err(map_sqlx_mysql_error)?;
        let v = if raw_val.is_null() {
            Value::Null
        } else {
            let type_info = mysql_row.columns()[i].type_info();
            let type_name = type_info.name();

            match type_name {
                "BOOLEAN" | "BOOL" => {
                    let b: bool = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Boolean(b)
                }
                "BIT" => {
                    // MySQL BIT(1) decodes as `bool`; wider BIT(N) values fall back to integer/blob.
                    if let Ok(b) = mysql_row.try_get::<bool, _>(i) {
                        Value::Boolean(b)
                    } else if let Ok(n) = mysql_row.try_get::<u64, _>(i) {
                        if let Ok(signed) = i64::try_from(n) {
                            Value::Integer(signed)
                        } else {
                            Value::Text(n.to_string())
                        }
                    } else {
                        let bytes: Vec<u8> = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                        Value::Blob(bytes)
                    }
                }
                "TINYINT" => {
                    let n: i8 = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Integer(i64::from(n))
                }
                "TINYINT UNSIGNED" => {
                    let n: u8 = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Integer(i64::from(n))
                }
                "SMALLINT" => {
                    let n: i16 = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Integer(i64::from(n))
                }
                "SMALLINT UNSIGNED" => {
                    let n: u16 = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Integer(i64::from(n))
                }
                "INT" | "MEDIUMINT" | "INTEGER" => {
                    let n: i32 = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Integer(i64::from(n))
                }
                "INT UNSIGNED" | "MEDIUMINT UNSIGNED" => {
                    let n: u32 = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Integer(i64::from(n))
                }
                "BIGINT" => {
                    let n: i64 = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Integer(n)
                }
                "BIGINT UNSIGNED" => {
                    // Unsigned 64-bit values larger than `i64::MAX` do not fit in `Value::Integer`,
                    // so we preserve their exact decimal digits as `Value::Text`.
                    let n: u64 = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    if let Ok(signed) = i64::try_from(n) {
                        Value::Integer(signed)
                    } else {
                        Value::Text(n.to_string())
                    }
                }
                "FLOAT" => {
                    let f: f32 = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Real(f64::from(f))
                }
                "DOUBLE" => {
                    let f: f64 = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Real(f)
                }
                "CHAR" | "VARCHAR" | "TEXT" | "TINYTEXT" | "MEDIUMTEXT" | "LONGTEXT" | "ENUM"
                | "SET" | "JSON" => {
                    let s: String = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Text(s)
                }
                "DECIMAL" | "NUMERIC" => {
                    let d: Decimal = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Text(d.to_string())
                }
                "DATE" => {
                    let d: NaiveDate = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Text(d.to_string())
                }
                "DATETIME" => {
                    let dt: NaiveDateTime = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Text(dt.to_string())
                }
                "TIMESTAMP" => {
                    let ts: DateTime<Utc> = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Text(ts.to_string())
                }
                "TIME" => {
                    let t: NaiveTime = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Text(t.to_string())
                }
                "YEAR" => {
                    if let Ok(y) = mysql_row.try_get::<i16, _>(i) {
                        Value::Integer(i64::from(y))
                    } else if let Ok(y) = mysql_row.try_get::<u16, _>(i) {
                        Value::Integer(i64::from(y))
                    } else {
                        Value::Text(format!("<unsupported mysql type: {type_name}>"))
                    }
                }
                "BINARY" | "VARBINARY" | "BLOB" | "TINYBLOB" | "MEDIUMBLOB" | "LONGBLOB" => {
                    let b: Vec<u8> = mysql_row.try_get(i).map_err(map_sqlx_mysql_error)?;
                    Value::Blob(b)
                }
                _ => {
                    if let Ok(s) = mysql_row.try_get::<String, _>(i) {
                        Value::Text(s)
                    } else if let Ok(n) = mysql_row.try_get::<i64, _>(i) {
                        Value::Integer(n)
                    } else {
                        Value::Text(format!("<unsupported mysql type: {type_name}>"))
                    }
                }
            }
        };
        values.push(v);
    }

    Ok(Row::with_columns(Arc::clone(columns), values))
}

fn map_sqlx_mysql_error(err: sqlx::Error) -> Error {
    match err {
        sqlx::Error::Database(db_err) => {
            let message = db_err.message().to_string();
            let constraint = db_err.constraint().map(std::string::ToString::to_string);

            if let Some(code) = db_err.code() {
                // MySQL / MariaDB error numbers:
                // 1062: ER_DUP_ENTRY (unique violation)
                // 1216, 1217, 1451, 1452: foreign key constraint violations
                if code == "1062" {
                    return Error::UniqueViolation {
                        constraint,
                        message,
                    };
                } else if matches!(code.as_ref(), "1216" | "1217" | "1451" | "1452") {
                    return Error::ForeignKeyViolation {
                        constraint,
                        message,
                    };
                }
            }

            if message.contains("Duplicate entry") || message.contains("UNIQUE constraint") {
                Error::UniqueViolation {
                    constraint,
                    message,
                }
            } else if message.contains("foreign key constraint fails") {
                Error::ForeignKeyViolation {
                    constraint,
                    message,
                }
            } else {
                Error::QueryError(message)
            }
        }
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed => {
            Error::ConnectionLost("sqlx mysql pool closed or timed out".to_string())
        }
        sqlx::Error::Io(io_err) => Error::ConnectionLost(io_err.to_string()),
        _ => Error::from_engine(err),
    }
}

#[cfg(test)]
#[path = "test/mysql/test.rs"]
mod tests;
