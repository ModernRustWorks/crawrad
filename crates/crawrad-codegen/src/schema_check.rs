//! Compile-time SQL schema checking for generated Makepad forms (#154).
//!
//! When the project carries a `portadb-schema.json` snapshot, the generator
//! emits `const _: &str = portadb_derive::query!("...");` checks at module level
//! so invalid tables, columns, or queries fail to compile.

/// Snapshot file name expected at the app crate root; must equal
/// `portadb_core::schema_snapshot::SNAPSHOT_FILE`.
pub const SCHEMA_SNAPSHOT_FILE: &str = "portadb-schema.json";

std::thread_local! {
    static SCHEMA_CHECK_ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Sets whether generated forms should emit compile-time SQL schema checks.
pub fn set_schema_check(active: bool) {
    SCHEMA_CHECK_ACTIVE.with(|c| c.set(active));
}

/// Returns whether compile-time SQL schema checks are active for this generation thread.
pub fn schema_check() -> bool {
    SCHEMA_CHECK_ACTIVE.with(|c| c.get())
}

/// RAII scope for temporarily enabling or disabling compile-time SQL schema checks.
pub struct SchemaCheckScope(bool);

impl SchemaCheckScope {
    /// Activates or deactivates schema checks for the lifetime of this guard.
    pub fn new(active: bool) -> Self {
        let prev = schema_check();
        set_schema_check(active);
        Self(prev)
    }
}

impl Drop for SchemaCheckScope {
    fn drop(&mut self) {
        set_schema_check(self.0);
    }
}

/// Returns one SQL query per `Dataset` node in `doc` (in paint order).
///
/// Uses `sql` when non-empty, otherwise builds `SELECT <cols> FROM <table>`
/// from the dataset's persistent fields (or `*` when none exist). Datasets
/// with neither `sql` nor `table` are skipped.
pub fn checks(doc: &crawrad_ir::Document) -> Vec<String> {
    let mut out = Vec::new();
    for id in doc.in_paint_order() {
        let Some(node) = doc.node(&id) else {
            continue;
        };
        if node.class != "Dataset" {
            continue;
        }
        if let Some(crawrad_ir::Value::Str(sql)) = node.props.get("sql") {
            let trimmed = sql.trim();
            if !trimmed.is_empty() {
                out.push(trimmed.to_string());
                continue;
            }
        }
        if let Some(crawrad_ir::Value::Str(table)) = node.props.get("table") {
            let table = table.trim();
            if !table.is_empty() {
                let fields = crawrad_ir::field::FieldDescriptor::of_dataset_named(doc, node);
                let cols = if fields.is_empty() {
                    "*".to_string()
                } else {
                    fields
                        .into_iter()
                        .map(|(_, descriptor)| descriptor.name)
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                out.push(format!("SELECT {cols} FROM {table}"));
            }
        }
    }
    out
}

/// Emits module-level `portadb_derive::query!` checks for `doc`, or an empty
/// string when schema checking is disabled or `doc` has no dataset queries.
pub fn checks_code(doc: &crawrad_ir::Document) -> String {
    if !schema_check() {
        return String::new();
    }
    let queries = checks(doc);
    if queries.is_empty() {
        return String::new();
    }
    let mut out = String::from(
        "// Checked at compile time against portadb-schema.json (#154): a table,\n\
         // a column or a query the database's snapshot does not have does not build.\n",
    );
    for sql in queries {
        out.push_str(&format!(
            "const _: &str = portadb_derive::query!({sql:?});\n"
        ));
    }
    out
}

#[cfg(test)]
#[path = "test/schema_check/test.rs"]
mod tests;
