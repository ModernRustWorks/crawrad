use crate::connection::noted;
use crate::database::Database;
use crate::driver::DriverTransaction;
use crate::error::Error;
use crate::executor::{BoxFuture, Executor};
use crate::params::NamedParams;
use crate::row::Row;

/// Active database transaction wrapping the underlying engine driver transaction.
///
/// Guarantees automatic rollback on [`Drop`] if neither `commit` nor `rollback` was called.
pub struct Transaction<'a> {
    pub(crate) inner: Option<Box<dyn DriverTransaction + 'a>>,
    database: Database,
    lost: &'a mut bool,
}

impl<'a> Transaction<'a> {
    /// Constructs a new transaction handle.
    #[must_use]
    pub(crate) fn new(
        driver_tx: Box<dyn DriverTransaction + 'a>,
        database: Database,
        lost: &'a mut bool,
    ) -> Self {
        Self {
            inner: Some(driver_tx),
            database,
            lost,
        }
    }

    /// Returns the target database RDBMS type (e.g. SQLite, PostgreSQL).
    #[must_use]
    pub fn database(&self) -> Database {
        self.database
    }

    /// Executes a SQL command within the transaction.
    pub async fn execute(&mut self, sql: &str, params: &NamedParams) -> Result<u64, Error> {
        let tx = self.inner.as_mut().ok_or(Error::TransactionAlreadyClosed)?;
        let result = tx.execute(sql, params).await;
        noted(self.lost, result)
    }

    /// Queries within the transaction.
    pub async fn query(&mut self, sql: &str, params: &NamedParams) -> Result<Vec<Row>, Error> {
        let tx = self.inner.as_mut().ok_or(Error::TransactionAlreadyClosed)?;
        let result = tx.query(sql, params).await;
        noted(self.lost, result)
    }

    /// Commits the transaction, persisting all changes.
    pub async fn commit(mut self) -> Result<(), Error> {
        let mut tx = self.inner.take().ok_or(Error::TransactionAlreadyClosed)?;
        let result = tx.commit().await;
        drop(tx);
        noted(self.lost, result)
    }

    /// Explicitly rolls back the transaction, discarding all changes.
    pub async fn rollback(mut self) -> Result<(), Error> {
        let mut tx = self.inner.take().ok_or(Error::TransactionAlreadyClosed)?;
        let result = tx.rollback().await;
        drop(tx);
        noted(self.lost, result)
    }
}

impl Executor for Transaction<'_> {
    fn execute<'a>(
        &'a mut self,
        sql: &'a str,
        params: &'a NamedParams,
    ) -> BoxFuture<'a, Result<u64, Error>> {
        Box::pin(self.execute(sql, params))
    }

    fn query<'a>(
        &'a mut self,
        sql: &'a str,
        params: &'a NamedParams,
    ) -> BoxFuture<'a, Result<Vec<Row>, Error>> {
        Box::pin(self.query(sql, params))
    }
}

impl Drop for Transaction<'_> {
    fn drop(&mut self) {
        drop(self.inner.take());
    }
}
