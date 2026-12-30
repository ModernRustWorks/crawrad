//! The rows of a database server, copied into a private SQLite table.
//!
//! A grid filters, sorts, groups and pages with SQL written for SQLite. For PostgreSQL,
//! MySQL, SQL Server and whatever else [`portadb`] opens, the rows of the table or of the
//! query are read once, in their own order, and the grid works on the copy. What is changed
//! goes to the server first, and to the copy only when the server took it.

use std::sync::Mutex;

use datagrid::filter::Owned;
use datagrid::source::{Change, SourceError};
use portadb::connection::Connection;
use portadb::database::Database;
use portadb::dialect::{Dialect, SqliteDialect};
use portadb::drivers::RusqliteDriver;
use portadb::options::ConnectOptions;
use portadb::params::NamedParams;
use portadb::value::Value;
use portadb::{ColumnDef, DataType, Dataset, DatasetSource, Engine, Row};

/// Whether the rows at `url` are on a server, and so are read through a copy. An address
/// that names no known database is left to SQLite, which says what is wrong with it.
pub(crate) fn is_server(url: &str) -> bool {
    Database::from_url(url.trim()).is_some_and(|db| db != Database::Sqlite)
}

/// The table on the server behind a copy, where the changes are saved.
pub(crate) struct Server {
    dataset: Dataset,
    /// The columns of the primary key; with none, the rows are read only.
    key: Vec<String>,
    /// The key of each row of the copy: the row of `rowid` 1 is the first.
    keys: Mutex<Vec<Vec<Value>>>,
}

fn backend(error: impl std::fmt::Display) -> SourceError {
    SourceError::Backend(error.to_string())
}

impl Server {
    /// Reads `source` at `url` and copies it to the table `copy` of a new private database.
    pub(crate) async fn open(
        url: &str,
        source: DatasetSource,
        params: NamedParams,
        copy: &str,
    ) -> Result<(Self, Connection), SourceError> {
        let table = source.table().map(str::to_string);
        let engine = Engine::connect(&ConnectOptions::new(url.trim()))
            .await
            .map_err(|e| SourceError::Backend(format!("database connection failed: {e}")))?;
        let dataset = Dataset::open_with(&engine, source, params)
            .await
            .map_err(backend)?;
        let schema = dataset.schema();
        if schema.columns().is_empty() {
            return Err(SourceError::Backend(match table {
                Some(table) => format!("table not found: {table}"),
                None => "the query brought no rows and no columns".to_string(),
            }));
        }
        let rows: Vec<Row> = (0..dataset.len())
            .filter_map(|i| dataset.view().row(i))
            .collect();
        let conn = copied(copy, schema.columns(), &rows).await?;
        let key: Vec<String> = match table {
            Some(_) => schema
                .primary_key()
                .iter()
                .map(|c| c.name.clone())
                .collect(),
            None => Vec::new(),
        };
        let keys = rows.iter().map(|row| key_of(row, &key)).collect();
        let server = Self {
            dataset,
            key,
            keys: Mutex::new(keys),
        };
        Ok((server, conn))
    }

    /// Whether a change can find its row on the server again.
    pub(crate) fn can_write(&self) -> bool {
        !self.key.is_empty() && self.dataset.can_write()
    }

    /// The column of a numbered primary key, which the database fills in. Any other key is
    /// what the person types, so it is not one.
    pub(crate) fn key_column(&self) -> Option<&str> {
        let [key] = self.key.as_slice() else {
            return None;
        };
        let schema = self.dataset.schema();
        let numbered = schema.find_column(key)?.data_type == DataType::Integer;
        numbered.then_some(key.as_str())
    }

    /// Saves `changes` in the row `id` of the copy, on the server.
    pub(crate) async fn update(&self, id: u64, changes: &[Change]) -> Result<(), SourceError> {
        let gone = || SourceError::Backend(format!("row {id} no longer exists"));
        let place = usize::try_from(id).ok().and_then(|id| id.checked_sub(1));
        let place = place.ok_or_else(gone)?;
        let key = self.keys()?.get(place).cloned().ok_or_else(gone)?;
        let view = self.dataset.view();
        // The rows of the server move when one is added; the key does not.
        let is_it = |i: &usize| {
            view.row(*i)
                .is_some_and(|row| key_of(&row, &self.key) == key)
        };
        let at = Some(place)
            .filter(is_it)
            .or_else(|| (0..view.len()).find(is_it))
            .ok_or_else(gone)?;
        self.dataset.move_to(at).map_err(backend)?;
        self.dataset.edit().map_err(backend)?;
        self.save(changes).await?;
        if let Some(row) = view.row(at)
            && let Some(kept) = self.keys()?.get_mut(place)
        {
            *kept = key_of(&row, &self.key);
        }
        Ok(())
    }

    /// Adds a row on the server and answers with it as the server saved it: its key and
    /// its defaults included.
    pub(crate) async fn insert(&self, values: &[Change]) -> Result<Row, SourceError> {
        self.dataset.insert().map_err(backend)?;
        self.save(values).await?;
        let row = self
            .dataset
            .view()
            .selected_row()
            .ok_or_else(|| SourceError::Backend("the new row was not read back".to_string()))?;
        self.keys()?.push(key_of(&row, &self.key));
        Ok(row)
    }

    /// Posts the record being changed; what the server refuses is given up.
    async fn save(&self, changes: &[Change]) -> Result<(), SourceError> {
        let set = changes
            .iter()
            .try_for_each(|(column, value)| self.dataset.set_field(column, to_value(value)));
        let saved = match set {
            Ok(()) => self.dataset.post().await,
            Err(e) => Err(e),
        };
        if saved.is_err() {
            self.dataset.cancel();
        }
        saved.map_err(backend)
    }

    fn keys(&self) -> Result<std::sync::MutexGuard<'_, Vec<Vec<Value>>>, SourceError> {
        self.keys
            .lock()
            .map_err(|_| SourceError::Backend("the keys of the rows are lost".to_string()))
    }
}

fn to_value(value: &Option<Owned>) -> Value {
    match value {
        None => Value::Null,
        Some(Owned::Int(i)) => Value::Integer(*i),
        Some(Owned::Float(f)) => Value::Real(*f),
        Some(Owned::Bool(b)) => Value::Boolean(*b),
        Some(Owned::Text(t)) => Value::Text(t.clone()),
    }
}

fn key_of(row: &Row, key: &[String]) -> Vec<Value> {
    key.iter()
        .map(|name| row.get_value(name).cloned().unwrap_or(Value::Null))
        .collect()
}

/// The names of `columns`, a repeated one with a number: a join may bring two `id`s, and
/// a table may not have them.
fn distinct_names(columns: &[ColumnDef]) -> Vec<String> {
    let mut names: Vec<String> = Vec::with_capacity(columns.len());
    for column in columns {
        let taken = |name: &str| names.iter().any(|n| n.eq_ignore_ascii_case(name));
        let name = std::iter::once(column.name.clone())
            .chain((1..).map(|i| format!("{}_{i}", column.name)))
            .find(|name| !taken(name))
            .unwrap_or_default();
        names.push(name);
    }
    names
}

/// A private database with `rows` in the table `copy`, in their order.
async fn copied(
    copy: &str,
    columns: &[ColumnDef],
    rows: &[Row],
) -> Result<Connection, SourceError> {
    let quoted = SqliteDialect.quote_identifier(copy);
    let names = distinct_names(columns);
    let declared: Vec<String> = names
        .iter()
        .zip(columns)
        .map(|(name, column)| {
            // The names `sqlite_kind` reads back. REAL also turns the exact text of a
            // decimal into a number, which sorts and adds up.
            let kind = match column.data_type {
                DataType::Integer => "INTEGER",
                DataType::Real => "REAL",
                DataType::Text => "TEXT",
                DataType::Blob => "BLOB",
                DataType::Boolean => "BOOLEAN",
            };
            let null = if column.nullable { "" } else { " NOT NULL" };
            format!("{} {kind}{null}", SqliteDialect.quote_identifier(name))
        })
        .collect();
    let mut conn = Connection::open(RusqliteDriver::new(), &ConnectOptions::new(":memory:"))
        .await
        .map_err(backend)?;
    let create = format!("CREATE TABLE {quoted} ({})", declared.join(", "));
    conn.execute(&create, &NamedParams::new())
        .await
        .map_err(backend)?;
    let insert = insert_sql(&quoted, columns.len());
    let mut all = conn.begin().await.map_err(backend)?;
    for row in rows {
        all.execute(&insert, &params_of(row))
            .await
            .map_err(backend)?;
    }
    all.commit().await.map_err(backend)?;
    Ok(conn)
}

/// The `INSERT` of one whole row in the copy, whose values are [`params_of`] it.
pub(crate) fn insert_sql(quoted: &str, columns: usize) -> String {
    let values: Vec<String> = (0..columns).map(|i| format!(":v{i}")).collect();
    format!("INSERT INTO {quoted} VALUES ({})", values.join(", "))
}

pub(crate) fn params_of(row: &Row) -> NamedParams {
    let mut params = NamedParams::new();
    for (i, value) in row.values().iter().enumerate() {
        params.insert(format!("v{i}"), value.clone());
    }
    params
}
