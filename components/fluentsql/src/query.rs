use crate::dialect::{Dialect, Placeholders};
use crate::error::Error;
use crate::value::Value;
use crate::writer::Writer;

/// A statement ready for the database: the SQL, and the value of each parameter in order.
#[derive(Debug, Clone, PartialEq)]
pub struct Statement {
    /// The SQL. No value is written in it.
    pub sql: String,
    /// The values, the first for the first placeholder.
    pub params: Vec<Value>,
}

/// What can be written as SQL: a [`Select`](crate::Select), an [`Insert`](crate::Insert),
/// an [`Update`](crate::Update) or a [`Delete`](crate::Delete).
pub trait Query {
    #[doc(hidden)]
    fn write(&self, writer: &mut Writer) -> Result<(), Error>;

    /// Writes the statement for `dialect`, with the placeholders of that database.
    ///
    /// # Errors
    ///
    /// The query is incomplete, names a table it does not have, or asks for what this
    /// database cannot do. See [`Error`].
    fn to_sql(&self, dialect: Dialect) -> Result<Statement, Error> {
        self.to_sql_with(dialect, Placeholders::Native)
    }

    /// [`to_sql`](Query::to_sql), choosing how the parameters are marked.
    ///
    /// # Errors
    ///
    /// Those of [`to_sql`](Query::to_sql).
    fn to_sql_with(
        &self,
        dialect: Dialect,
        placeholders: Placeholders,
    ) -> Result<Statement, Error> {
        let mut writer = Writer::new(dialect, placeholders);
        self.write(&mut writer)?;
        writer.finish()
    }
}
