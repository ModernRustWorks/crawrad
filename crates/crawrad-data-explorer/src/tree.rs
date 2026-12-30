//! Connection schema tree parsed from `crawrad-dbprobe --snapshot`.

use std::collections::BTreeMap;

use portadb_core::schema_snapshot::{ColumnSnapshot, SchemaSnapshot, TableSnapshot};
use serde::Deserialize;

use crate::probe::Probe;

/// One column in the Data Explorer tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnInfo {
    /// Column name.
    pub name: String,
    /// Declared type name (e.g. `"INTEGER"`, `"TEXT"`).
    pub kind: String,
    /// Whether the column admits `NULL`.
    pub nullable: bool,
    /// Whether the column is part of the table's primary key.
    pub pk: bool,
}

/// One table in the Data Explorer tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableInfo {
    /// Table name.
    pub name: String,
    /// Columns in table order.
    pub columns: Vec<ColumnInfo>,
}

/// The tables and columns of one database connection.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tree {
    /// SQL dialect name (`sqlite`, `postgres`, `mysql`, `mssql`, `firebird`, or empty).
    pub dialect: String,
    /// Tables in deterministic order.
    pub tables: Vec<TableInfo>,
}

#[derive(Deserialize)]
struct SnapshotPayload {
    #[serde(default)]
    dialect: String,
    #[serde(default)]
    tables: BTreeMap<String, SnapshotTable>,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Deserialize)]
struct SnapshotTable {
    #[serde(default)]
    columns: Vec<SnapshotColumn>,
}

#[derive(Deserialize)]
struct SnapshotColumn {
    name: String,
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default = "default_true")]
    nullable: bool,
    #[serde(default)]
    primary_key: bool,
}

fn default_true() -> bool {
    true
}

impl Tree {
    /// Probes `url` with `--snapshot` and parses the resulting schema tree.
    pub fn load(probe: &dyn Probe, url: &str) -> Result<Self, String> {
        let raw = probe.call(&["--url", url, "--snapshot"])?;
        Self::from_snapshot_json(&raw)
    }

    /// Parses a `--snapshot` JSON answer into a [`Tree`].
    pub fn from_snapshot_json(json: &str) -> Result<Self, String> {
        let payload: SnapshotPayload =
            serde_json::from_str(json.trim()).map_err(|e| format!("invalid snapshot JSON: {e}"))?;
        if let Some(err) = payload.error {
            return Err(err);
        }
        let tables = payload
            .tables
            .into_iter()
            .map(|(name, table)| TableInfo {
                name,
                columns: table
                    .columns
                    .into_iter()
                    .map(|c| ColumnInfo {
                        name: c.name,
                        kind: c.kind,
                        nullable: c.nullable,
                        pk: c.primary_key,
                    })
                    .collect(),
            })
            .collect();
        Ok(Self {
            dialect: payload.dialect,
            tables,
        })
    }

    /// Converts this tree into a [`SchemaSnapshot`] for `QueryTab::check`.
    pub fn to_schema_snapshot(&self) -> SchemaSnapshot {
        let mut snap = SchemaSnapshot::new(&self.dialect);
        for table in &self.tables {
            let columns = table
                .columns
                .iter()
                .map(|c| ColumnSnapshot {
                    name: c.name.clone(),
                    kind: c.kind.clone(),
                    nullable: c.nullable,
                })
                .collect();
            snap.tables
                .insert(table.name.clone(), TableSnapshot { columns });
        }
        snap
    }
}
