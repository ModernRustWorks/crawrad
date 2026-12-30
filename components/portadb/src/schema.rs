use crate::database::Database;
use crate::engine::Engine;
use crate::error::Error;
use crate::params;
use crate::view::{ColumnDef, DataType, TableSchema};

/// Introspects database schema to discover available tables and columns dynamically.
pub struct SchemaInspector;

impl SchemaInspector {
    /// Discovers all user table names in the target database.
    pub async fn inspect_tables(engine: &Engine) -> Result<Vec<String>, Error> {
        match engine.database() {
            Database::Sqlite => {
                let rows = engine
                    .query(
                        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' AND name NOT LIKE '_portadb_%' ORDER BY name",
                        &params![],
                    )
                    .await?;
                let mut tables = Vec::new();
                for r in rows {
                    if let Ok(name) = r.get::<String>("name") {
                        tables.push(name);
                    }
                }
                Ok(tables)
            }
            Database::Postgres => {
                let rows = engine
                    .query(
                        "SELECT table_name FROM information_schema.tables WHERE table_schema = 'public' AND table_name NOT LIKE '_portadb_%' ORDER BY table_name",
                        &params![],
                    )
                    .await?;
                let mut tables = Vec::new();
                for r in rows {
                    if let Ok(name) = r.get::<String>("table_name") {
                        tables.push(name);
                    }
                }
                Ok(tables)
            }
            Database::MySql => {
                // MySQL 8 names information_schema's columns in CAPITALS
                // (`TABLE_NAME`) and sends them as binary strings: the CAST
                // makes them text, and the alias gives back the spelling read
                // below. Without both, every name fails to read -- silently.
                let rows = engine
                    .query(
                        "SELECT CAST(table_name AS CHAR) AS table_name FROM information_schema.tables WHERE table_schema = DATABASE() AND table_type = 'BASE TABLE' AND table_name NOT LIKE '_portadb_%' ORDER BY table_name",
                        &params![],
                    )
                    .await?;
                let mut tables = Vec::new();
                for r in rows {
                    if let Ok(name) = r.get::<String>("table_name") {
                        tables.push(name);
                    }
                }
                Ok(tables)
            }
            Database::SqlServer => {
                let rows = engine
                    .query(
                        "SELECT CAST(table_name AS NVARCHAR(256)) AS table_name FROM information_schema.tables WHERE table_catalog = DB_NAME() AND table_type = 'BASE TABLE' AND table_name NOT LIKE '_portadb_%' ORDER BY table_name",
                        &params![],
                    )
                    .await?;
                let mut tables = Vec::new();
                for r in rows {
                    if let Ok(name) = r.get::<String>("table_name") {
                        tables.push(name);
                    }
                }
                Ok(tables)
            }
            Database::Redis => {
                // In Redis, abstract keys as a single 'keys' or 'kv' collection
                Ok(vec!["kv".to_string()])
            }
        }
    }

    /// Discovers column definitions and types for a specific table, returning a [`TableSchema`].
    pub async fn inspect_table_schema(engine: &Engine, table: &str) -> Result<TableSchema, Error> {
        match engine.database() {
            Database::Sqlite => {
                let sql = format!("PRAGMA table_info(\"{table}\")");
                let rows = engine.query(&sql, &params![]).await?;
                let mut schema = TableSchema::new();
                for r in rows {
                    let name: String = r.get("name")?;
                    let type_str: String = r.get::<String>("type").unwrap_or_default();
                    let notnull: i64 = r.get::<i64>("notnull").unwrap_or(0);
                    let nullable = notnull == 0;
                    let pk: i64 = r.get::<i64>("pk").unwrap_or(0);

                    let data_type = map_sqlite_type(&type_str);
                    let mut col = ColumnDef::new(name, data_type, nullable).declared(type_str);
                    if pk > 0 {
                        col = col.primary_key();
                    }
                    schema = schema.with_column(col);
                }
                Ok(schema)
            }
            Database::Postgres => {
                let pk_sql = "SELECT kcu.column_name::text AS column_name \
                    FROM information_schema.table_constraints tc \
                    INNER JOIN information_schema.key_column_usage kcu \
                      ON tc.constraint_name = kcu.constraint_name \
                      AND tc.table_schema = kcu.table_schema \
                      AND tc.table_name = kcu.table_name \
                    WHERE tc.table_schema = current_schema() \
                      AND tc.table_name = :table \
                      AND tc.constraint_type = 'PRIMARY KEY'";
                let pk_rows = engine.query(pk_sql, &params![("table", table)]).await?;
                let pk_columns: Vec<String> = pk_rows
                    .into_iter()
                    .filter_map(|r| r.get::<String>("column_name").ok())
                    .collect();

                // Only the search-path schema: a same-named table elsewhere must not add columns.
                let sql = "SELECT column_name::text AS column_name, (CASE data_type WHEN 'USER-DEFINED' THEN udt_name ELSE data_type END)::text AS data_type, is_nullable::text AS is_nullable FROM information_schema.columns WHERE table_schema = current_schema() AND table_name = :table ORDER BY ordinal_position";
                let rows = engine.query(sql, &params![("table", table)]).await?;
                let mut schema = TableSchema::new();
                for r in rows {
                    let name: String = r.get("column_name")?;
                    let type_str: String = r.get::<String>("data_type").unwrap_or_default();
                    let is_null_str: String = r.get::<String>("is_nullable").unwrap_or_default();
                    let nullable = is_null_str.eq_ignore_ascii_case("YES");

                    let data_type = map_postgres_type(&type_str);
                    let mut col =
                        ColumnDef::new(name.clone(), data_type, nullable).declared(type_str);
                    if pk_columns.iter().any(|pk| pk == &name) {
                        col = col.primary_key();
                    }
                    schema = schema.with_column(col);
                }
                Ok(schema)
            }
            Database::MySql => {
                let sql = "SELECT CAST(column_name AS CHAR) AS column_name, CAST(column_type AS CHAR) AS data_type, CAST(is_nullable AS CHAR) AS is_nullable, CAST(column_key AS CHAR) AS column_key FROM information_schema.columns WHERE table_schema = DATABASE() AND table_name = :table ORDER BY ordinal_position";
                let rows = engine.query(sql, &params![("table", table)]).await?;
                let mut schema = TableSchema::new();
                for r in rows {
                    let name: String = r.get("column_name")?;
                    let type_str: String = r.get::<String>("data_type").unwrap_or_default();
                    let is_null_str: String = r.get::<String>("is_nullable").unwrap_or_default();
                    let nullable = is_null_str.eq_ignore_ascii_case("YES");
                    let column_key: String = r.get::<String>("column_key").unwrap_or_default();

                    let data_type = map_mysql_type(&type_str);
                    let mut col = ColumnDef::new(name, data_type, nullable).declared(type_str);
                    if column_key.eq_ignore_ascii_case("PRI") {
                        col = col.primary_key();
                    }
                    schema = schema.with_column(col);
                }
                Ok(schema)
            }
            Database::SqlServer => {
                let pk_sql = "SELECT CAST(kcu.column_name AS NVARCHAR(256)) AS column_name \
                    FROM information_schema.table_constraints tc \
                    INNER JOIN information_schema.key_column_usage kcu \
                      ON tc.constraint_name = kcu.constraint_name \
                      AND tc.table_schema = kcu.table_schema \
                      AND tc.table_name = kcu.table_name \
                    WHERE tc.table_catalog = DB_NAME() \
                      AND tc.table_name = :table \
                      AND tc.constraint_type = 'PRIMARY KEY'";
                let pk_rows = engine.query(pk_sql, &params![("table", table)]).await?;
                let pk_columns: Vec<String> = pk_rows
                    .into_iter()
                    .filter_map(|r| r.get::<String>("column_name").ok())
                    .collect();

                let sql = "SELECT CAST(column_name AS NVARCHAR(256)) AS column_name, \
                    CAST(data_type AS NVARCHAR(256)) AS data_type, \
                    CAST(is_nullable AS NVARCHAR(256)) AS is_nullable \
                    FROM information_schema.columns \
                    WHERE table_catalog = DB_NAME() AND table_name = :table \
                    ORDER BY ordinal_position";
                let rows = engine.query(sql, &params![("table", table)]).await?;
                let mut schema = TableSchema::new();
                for r in rows {
                    let name: String = r.get("column_name")?;
                    let type_str: String = r.get::<String>("data_type").unwrap_or_default();
                    let is_null_str: String = r.get::<String>("is_nullable").unwrap_or_default();
                    let nullable = is_null_str.eq_ignore_ascii_case("YES");

                    let data_type = map_sqlserver_type(&type_str);
                    let mut col =
                        ColumnDef::new(name.clone(), data_type, nullable).declared(type_str);
                    if pk_columns.iter().any(|pk| pk == &name) {
                        col = col.primary_key();
                    }
                    schema = schema.with_column(col);
                }
                Ok(schema)
            }
            Database::Redis => {
                // Key-value default schema (no primary key guessing).
                let schema = TableSchema::new()
                    .with_column(ColumnDef::new("key", DataType::Text, false))
                    .with_column(ColumnDef::new("value", DataType::Text, true));
                Ok(schema)
            }
        }
    }
}

fn map_sqlite_type(t: &str) -> DataType {
    let s = t.to_ascii_uppercase();
    if s.contains("INT") {
        DataType::Integer
    } else if s.contains("CHAR") || s.contains("TEXT") || s.contains("CLOB") {
        DataType::Text
    } else if s.contains("REAL") || s.contains("FLOA") || s.contains("DOUB") {
        DataType::Real
    } else if s.contains("BLOB") {
        DataType::Blob
    } else if s.contains("BOOL") {
        DataType::Boolean
    } else {
        DataType::Text
    }
}

fn map_postgres_type(t: &str) -> DataType {
    let s = t.to_ascii_uppercase();
    // An `interval` is a length of time and a `point` a place, whatever their letters.
    let whole = s.contains("INT") && !s.starts_with("INTERVAL") && s != "POINT";
    if whole || s.contains("SERIAL") {
        DataType::Integer
    } else if s.contains("CHAR") || s.contains("TEXT") {
        DataType::Text
    } else if s.contains("DOUBLE") || s.contains("NUMERIC") || s.contains("REAL") {
        DataType::Real
    } else if s.contains("BYTEA") {
        DataType::Blob
    } else if s.contains("BOOL") {
        DataType::Boolean
    } else {
        DataType::Text
    }
}

fn map_mysql_type(t: &str) -> DataType {
    // The name alone: what follows may be the values of an `enum('int', 'date')`.
    let name = t.split(|c: char| !c.is_ascii_alphabetic()).next();
    let s = name.unwrap_or_default().to_ascii_uppercase();
    if s.contains("INT") && s != "POINT" {
        DataType::Integer
    } else if s.contains("CHAR")
        || s.contains("TEXT")
        || s.contains("ENUM")
        || s.contains("SET")
        || s.contains("JSON")
    {
        DataType::Text
    } else if s.contains("DOUBLE")
        || s.contains("FLOAT")
        || s.contains("DECIMAL")
        || s.contains("NUMERIC")
    {
        DataType::Real
    } else if s.contains("BLOB") || s.contains("BINARY") {
        DataType::Blob
    } else if s.contains("BOOL") || s.contains("BIT") {
        DataType::Boolean
    } else {
        DataType::Text
    }
}

fn map_sqlserver_type(t: &str) -> DataType {
    let s = t.to_ascii_uppercase();
    if s.contains("INT") {
        DataType::Integer
    } else if s.contains("CHAR") || s.contains("TEXT") || s == "XML" || s == "UNIQUEIDENTIFIER" {
        DataType::Text
    } else if s.contains("FLOAT")
        || s.contains("REAL")
        || s.contains("DECIMAL")
        || s.contains("NUMERIC")
        || s.contains("MONEY")
    {
        DataType::Real
    } else if s.contains("BINARY") || s.contains("IMAGE") {
        DataType::Blob
    } else if s == "BIT" {
        DataType::Boolean
    } else {
        DataType::Text
    }
}

#[cfg(test)]
#[path = "test/schema/test.rs"]
mod tests;
