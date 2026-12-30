//! Runs the queries of `fluentsql` through PortaDB.
//!
//! ```no_run
//! use fluentsql::prelude::*;
//! use fluentsql_portadb::Run;
//! # fluentsql::table! { customers { id: Integer, name: Text, city: Text } }
//! # async fn example() -> Result<(), portadb::Error> {
//! let engine = portadb::Engine::connect(&portadb::ConnectOptions::new("sqlite:shop.db")).await?;
//! let c = customers();
//!
//! let here: Vec<(i64, String)> = select((c.id, c.name))
//!     .from(c)
//!     .filter(c.city.eq("Recife"))
//!     .fetch(&engine)
//!     .await?;
//!
//! let mut connection = engine.acquire().await?;
//! let mut change = connection.begin().await?;
//! update(c).set(c.city.to("Olinda")).filter(c.id.eq(7)).run(&mut change).await?;
//! change.commit().await?;
//! # Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]

use std::future::Future;

use portadb::driver::DriverConnection;
use portadb::row_ref::FromRow;
use portadb::{BoxFuture, Executor};
use portadb::{
    Connection, Database, Engine, Error, NamedParams, PooledConnection, Row, Transaction,
};

use fluentsql::{Dialect, Insert, Placeholders, Query, Statement, Value};

/// Where a query runs: an `&Engine`, or an `&mut` connection or transaction.
pub trait On: Send {
    /// The database that is there.
    fn database(&self) -> Database;

    /// Runs a statement that gives rows.
    fn query<'a>(
        self,
        sql: &'a str,
        params: &'a NamedParams,
    ) -> BoxFuture<'a, Result<Vec<Row>, Error>>
    where
        Self: 'a;

    /// Runs a statement that changes rows, and counts them.
    fn execute<'a>(
        self,
        sql: &'a str,
        params: &'a NamedParams,
    ) -> BoxFuture<'a, Result<u64, Error>>
    where
        Self: 'a;
}

impl On for &Engine {
    fn database(&self) -> Database {
        Engine::database(self)
    }

    fn query<'a>(
        self,
        sql: &'a str,
        params: &'a NamedParams,
    ) -> BoxFuture<'a, Result<Vec<Row>, Error>>
    where
        Self: 'a,
    {
        Box::pin(Engine::query(self, sql, params))
    }

    fn execute<'a>(self, sql: &'a str, params: &'a NamedParams) -> BoxFuture<'a, Result<u64, Error>>
    where
        Self: 'a,
    {
        Box::pin(Engine::execute(self, sql, params))
    }
}

macro_rules! on {
    ($([$($generics:tt)*] $on:ty;)*) => {$(
        impl<$($generics)*> On for &mut $on {
            fn database(&self) -> Database {
                (**self).database()
            }

            fn query<'a>(
                self,
                sql: &'a str,
                params: &'a NamedParams,
            ) -> BoxFuture<'a, Result<Vec<Row>, Error>>
            where
                Self: 'a,
            {
                Executor::query(self, sql, params)
            }

            fn execute<'a>(
                self,
                sql: &'a str,
                params: &'a NamedParams,
            ) -> BoxFuture<'a, Result<u64, Error>>
            where
                Self: 'a,
            {
                Executor::execute(self, sql, params)
            }
        }
    )*};
}

on! {
    [C: DriverConnection] Connection<C>;
    [] PooledConnection;
    [] Transaction<'_>;
}

/// Runs any [`Query`].
pub trait Run: Query {
    /// The rows, each as a `T`: a tuple, a type that derives `FromRow`, or a `Row`.
    ///
    /// # Errors
    ///
    /// The query cannot be written for this database, the database refuses it, or a value is
    /// not of the type asked for.
    fn fetch<T: FromRow + Send>(
        &self,
        on: impl On,
    ) -> impl Future<Output = Result<Vec<T>, Error>> + Send {
        let ready = ready(self, on.database());
        async move {
            let (sql, params) = ready?;
            decoded(&on.query(&sql, &params).await?)
        }
    }

    /// The first row, if there is any. It asks for all of them: say `limit(1)` when there
    /// may be many.
    ///
    /// # Errors
    ///
    /// Those of [`fetch`](Run::fetch).
    fn first<T: FromRow + Send>(
        &self,
        on: impl On,
    ) -> impl Future<Output = Result<Option<T>, Error>> + Send {
        let ready = ready(self, on.database());
        async move {
            let (sql, params) = ready?;
            let mut rows = on.query(&sql, &params).await?;
            rows.truncate(1);
            Ok(decoded(&rows)?.pop())
        }
    }

    /// Makes the change, and gives how many rows it reached.
    ///
    /// # Errors
    ///
    /// The query cannot be written for this database, or the database refuses it.
    fn run(&self, on: impl On) -> impl Future<Output = Result<u64, Error>> + Send {
        let ready = ready(self, on.database());
        async move {
            let (sql, params) = ready?;
            on.execute(&sql, &params).await
        }
    }
}

impl<Q: Query> Run for Q {}

/// Runs an [`Insert`] of any number of rows.
pub trait RunBatches {
    /// Inserts them in as many statements as the database takes. All go in or none does, for
    /// it is given the transaction they go in.
    ///
    /// # Errors
    ///
    /// Those of [`run`](Run::run).
    fn run_batches(
        &self,
        on: &mut Transaction<'_>,
    ) -> impl Future<Output = Result<u64, Error>> + Send;
}

impl RunBatches for Insert {
    async fn run_batches(&self, on: &mut Transaction<'_>) -> Result<u64, Error> {
        let dialect = dialect_of(on.database())?;
        let batches = self
            .to_batches(dialect, Placeholders::Named)
            .map_err(unwritten)?;
        let mut count = 0;
        for batch in batches {
            let (sql, params) = named(batch);
            count += on.execute(&sql, &params).await?;
        }
        Ok(count)
    }
}

fn dialect_of(database: Database) -> Result<Dialect, Error> {
    match database {
        Database::Sqlite => Ok(Dialect::Sqlite),
        Database::Postgres => Ok(Dialect::Postgres),
        Database::MySql => Ok(Dialect::MySql),
        Database::SqlServer => Ok(Dialect::SqlServer),
        Database::Firebird => Ok(Dialect::Firebird),
        other => Err(Error::QueryError(format!("{other} takes no SQL"))),
    }
}

fn unwritten(error: fluentsql::Error) -> Error {
    Error::QueryError(error.to_string())
}

fn ready(query: &(impl Query + ?Sized), on: Database) -> Result<(String, NamedParams), Error> {
    query
        .to_sql_with(dialect_of(on)?, Placeholders::Named)
        .map(named)
        .map_err(unwritten)
}

/// The statement with each value by the name it has there.
fn named(statement: Statement) -> (String, NamedParams) {
    let mut params = NamedParams::with_capacity(statement.params.len());
    for (i, value) in statement.params.into_iter().enumerate() {
        let name = format!("p{}", i + 1);
        match value {
            Value::Integer(v) => params.insert(name, v),
            Value::Real(v) => params.insert(name, v),
            Value::Text(v) => params.insert(name, v),
            Value::Bool(v) => params.insert(name, v),
            Value::Bytes(v) => params.insert(name, v),
        }
    }
    (statement.sql, params)
}

fn decoded<T: FromRow>(rows: &[Row]) -> Result<Vec<T>, Error> {
    let Some(first) = rows.first() else {
        return Ok(Vec::new());
    };
    let plan = T::plan(first.columns())?;
    rows.iter().map(|row| T::from_row(&plan, row)).collect()
}
