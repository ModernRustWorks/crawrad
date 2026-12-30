//! **A snapshot of the database's schema, and SQL checked against it** (#154).
//!
//! The IDE takes the snapshot from the database and writes it into the
//! project as [`SNAPSHOT_FILE`]; the `query!` macro of `portadb-derive` reads
//! it at compile time and refuses SQL that names a table or a column the
//! snapshot does not have. The build therefore needs no database -- the
//! owner's decision, so CI and a fresh clone keep building.
//!
//! The check reports only what it is sure of. A guard that refuses good SQL
//! is worse than none, so:
//!
//! - an unknown **table** is reported, unless a CTE of the same statement
//!   defines it;
//! - an unknown **column** is reported only when every table in the
//!   statement is a snapshot table -- a CTE or a subquery in `FROM` brings
//!   columns the snapshot cannot know, and then columns are not checked;
//! - a qualified column whose qualifier is not a table or alias of the
//!   statement (`excluded.price` in an upsert) is left alone;
//! - a name a `SELECT` gives with `AS` may be used as a column.

use std::collections::BTreeMap;
use std::ops::ControlFlow;

use serde::{Deserialize, Serialize};
use sqlparser::ast::{
    AssignmentTarget, Expr, ObjectName, Query, SelectItem, SetExpr, Statement, TableFactor, Visit,
    Visitor,
};
use sqlparser::dialect::{
    Dialect, GenericDialect, MsSqlDialect, MySqlDialect, PostgreSqlDialect, SQLiteDialect,
};
use sqlparser::parser::Parser;

/// The snapshot's file name, at the root of the crate that uses `query!`.
pub const SNAPSHOT_FILE: &str = "portadb-schema.json";

/// The version of the snapshot format this crate reads and writes.
pub const SNAPSHOT_VERSION: u32 = 1;

/// The tables and columns of one database, as the IDE read them.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SchemaSnapshot {
    /// The format's version: [`SNAPSHOT_VERSION`].
    pub version: u32,
    /// The engine the SQL is written for (`sqlite`, `postgres`, `mysql`);
    /// empty reads as generic SQL.
    #[serde(default)]
    pub dialect: String,
    /// Every table, by name.
    pub tables: BTreeMap<String, TableSnapshot>,
}

/// One table of a [`SchemaSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TableSnapshot {
    /// The table's columns, in the table's order.
    pub columns: Vec<ColumnSnapshot>,
}

/// One column of a [`TableSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnSnapshot {
    /// The column's name.
    pub name: String,
    /// The column's type, as the database declares it.
    #[serde(rename = "type", default)]
    pub kind: String,
    /// Whether the column admits NULL.
    #[serde(default = "admits_null")]
    pub nullable: bool,
}

fn admits_null() -> bool {
    true
}

impl SchemaSnapshot {
    /// An empty snapshot for `dialect`.
    pub fn new(dialect: impl Into<String>) -> Self {
        SchemaSnapshot {
            version: SNAPSHOT_VERSION,
            dialect: dialect.into(),
            tables: BTreeMap::new(),
        }
    }

    /// Reads a snapshot from its JSON.
    ///
    /// # Errors
    ///
    /// The text is not a snapshot, or one of a version this crate does not read.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let snapshot: SchemaSnapshot =
            serde_json::from_str(text).map_err(|e| format!("not a schema snapshot: {e}"))?;
        if snapshot.version != SNAPSHOT_VERSION {
            return Err(format!(
                "schema snapshot version {} is not {SNAPSHOT_VERSION}: refresh it from the IDE",
                snapshot.version
            ));
        }
        Ok(snapshot)
    }

    /// The snapshot as the JSON the project keeps: pretty, with a newline,
    /// so a refresh reads as a diff of tables and columns.
    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).unwrap_or_default();
        text.push('\n');
        text
    }

    /// The table `name`, compared as SQL compares an unquoted name: without case.
    pub fn table(&self, name: &str) -> Option<&TableSnapshot> {
        self.tables
            .iter()
            .find(|(t, _)| t.eq_ignore_ascii_case(name))
            .map(|(_, table)| table)
    }

    /// Checks `sql` against the snapshot. What a `CREATE` of the same text makes is known to
    /// the statements after it, and the tables of the database itself are not looked for.
    ///
    /// # Errors
    ///
    /// Every problem found, one message each: SQL that does not parse, a
    /// table the snapshot does not have, a column none of the statement's
    /// tables has.
    pub fn check_sql(&self, sql: &str) -> Result<(), Vec<String>> {
        let dialect = dialect_named(&self.dialect);
        let statements = match Parser::parse_sql(dialect.as_ref(), sql) {
            Ok(statements) => statements,
            // The parser does not know what only Firebird has, such as `SELECT FIRST 10` and
            // `EXECUTE BLOCK`: there the server is the one to say.
            Err(_) if self.dialect.eq_ignore_ascii_case("firebird") => return Ok(()),
            Err(error) => return Err(vec![format!("the SQL does not parse: {error}")]),
        };
        let mut problems = Vec::new();
        let mut made = Vec::new();
        for statement in &statements {
            if let Some(name) = made_by(statement) {
                made.extend(last_part(name));
                continue;
            }
            problems.extend(self.check_statement(statement, &made));
        }
        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems)
        }
    }

    fn check_statement(&self, statement: &Statement, made: &[String]) -> Vec<String> {
        let mut seen = Seen::default();
        let _ = statement.visit(&mut seen);
        seen.ctes.extend_from_slice(made);
        // The columns a statement WRITES are names, not expressions, so the
        // walk does not see them: an INSERT's column list, an UPDATE's SET.
        match statement {
            Statement::Insert(insert) => seen.columns.extend(
                insert
                    .columns
                    .iter()
                    .filter_map(last_part)
                    .map(|c| (None, c)),
            ),
            Statement::Update(update) => {
                for assignment in &update.assignments {
                    let targets: Vec<&ObjectName> = match &assignment.target {
                        AssignmentTarget::ColumnName(name) => vec![name],
                        AssignmentTarget::Tuple(names) => names.iter().collect(),
                    };
                    seen.columns
                        .extend(targets.into_iter().filter_map(last_part).map(|c| (None, c)));
                }
            }
            _ => {}
        }

        let mut problems = Vec::new();
        // A table is changed with columns that it does not have yet, or has no more.
        let mut all_known = !seen.derived && !matches!(statement, Statement::AlterTable { .. });
        for table in &seen.tables {
            let defined_here = seen.ctes.iter().any(|c| c.eq_ignore_ascii_case(table));
            if defined_here {
                all_known = false;
            } else if self.table(table).is_none() {
                problems.push(format!("no table `{table}` in the schema snapshot"));
                all_known = false;
            }
        }
        if !all_known {
            return problems;
        }

        let in_scope: Vec<&TableSnapshot> =
            seen.tables.iter().filter_map(|t| self.table(t)).collect();
        for (qualifier, column) in &seen.columns {
            // `@p1` is a SQL Server variable or parameter, never a column.
            if NILADIC.iter().any(|k| k.eq_ignore_ascii_case(column)) || column.starts_with('@') {
                continue;
            }
            match qualifier {
                None => {
                    let found = in_scope.iter().any(|t| has_column(t, column))
                        || seen.aliases.iter().any(|a| a.eq_ignore_ascii_case(column));
                    if !found {
                        problems.push(format!("no column `{column}` in {}", seen.tables_named()));
                    }
                }
                Some(q) => {
                    let table = seen
                        .table_aliases
                        .iter()
                        .find(|(alias, _)| alias.eq_ignore_ascii_case(q))
                        .map(|(_, t)| t.as_str())
                        .or_else(|| {
                            seen.tables
                                .iter()
                                .find(|t| t.eq_ignore_ascii_case(q))
                                .map(String::as_str)
                        });
                    if let Some(name) = table
                        && let Some(snapshot) = self.table(name)
                        && !has_column(snapshot, column)
                    {
                        problems.push(format!("no column `{column}` in table `{name}`"));
                    }
                }
            }
        }
        problems
    }
}

fn has_column(table: &TableSnapshot, column: &str) -> bool {
    table
        .columns
        .iter()
        .any(|c| c.name.eq_ignore_ascii_case(column))
}

/// Names SQL reads as values, not columns, when written bare.
const NILADIC: [&str; 9] = [
    "CURRENT_DATE",
    "CURRENT_TIME",
    "CURRENT_TIMESTAMP",
    "CURRENT_USER",
    "LOCALTIME",
    "LOCALTIMESTAMP",
    "SESSION_USER",
    "USER",
    "NULL",
];

fn dialect_named(name: &str) -> Box<dyn Dialect> {
    match name.to_ascii_lowercase().as_str() {
        "sqlite" => Box::new(SQLiteDialect {}),
        "postgres" | "postgresql" => Box::new(PostgreSqlDialect {}),
        "mysql" | "mariadb" => Box::new(MySqlDialect {}),
        "mssql" | "sqlserver" => Box::new(MsSqlDialect {}),
        _ => Box::new(GenericDialect {}),
    }
}

/// What one statement names, gathered by one walk over it.
#[derive(Default)]
struct Seen {
    /// Every table read or written, by its last name part.
    tables: Vec<String>,
    /// `alias -> table` for `FROM contacts c`.
    table_aliases: Vec<(String, String)>,
    /// The names CTEs define (`WITH recent AS (...)`).
    ctes: Vec<String>,
    /// A subquery or table function sits in `FROM`.
    derived: bool,
    /// The names a `SELECT` gives its items with `AS`.
    aliases: Vec<String>,
    /// Every column named: `(qualifier, column)`.
    columns: Vec<(Option<String>, String)>,
}

impl Seen {
    fn tables_named(&self) -> String {
        match self.tables.as_slice() {
            [one] => format!("table `{one}`"),
            many => format!(
                "tables {}",
                many.iter()
                    .map(|t| format!("`{t}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }
}

/// The table or view that `statement` makes, which the snapshot does not have yet.
fn made_by(statement: &Statement) -> Option<&ObjectName> {
    match statement {
        Statement::CreateTable(table) => Some(&table.name),
        Statement::CreateView(view) => Some(&view.name),
        _ => None,
    }
}

/// Whether `name` is a table of the database itself, such as `information_schema.tables`,
/// `sqlite_master` and `RDB$DATABASE`.
fn of_the_system(name: &ObjectName) -> bool {
    const SCHEMAS: [&str; 4] = [
        "information_schema",
        "pg_catalog",
        "sys",
        "performance_schema",
    ];
    const BEGINNINGS: [&str; 5] = ["sqlite_", "pg_", "rdb$", "mon$", "sec$"];
    let parts: Vec<String> = name
        .0
        .iter()
        .filter_map(|part| part.as_ident())
        .map(|part| part.value.to_ascii_lowercase())
        .collect();
    let Some((table, before)) = parts.split_last() else {
        return false;
    };
    before.iter().any(|part| SCHEMAS.contains(&part.as_str()))
        || BEGINNINGS.iter().any(|begin| table.starts_with(begin))
}

fn last_part(name: &ObjectName) -> Option<String> {
    name.0
        .last()
        .and_then(|part| part.as_ident())
        .map(|ident| ident.value.clone())
}

impl Visitor for Seen {
    type Break = ();

    fn pre_visit_relation(&mut self, relation: &ObjectName) -> ControlFlow<()> {
        if of_the_system(relation) {
            self.derived = true;
            return ControlFlow::Continue(());
        }
        if let Some(name) = last_part(relation)
            && !self.tables.iter().any(|t| t.eq_ignore_ascii_case(&name))
        {
            self.tables.push(name);
        }
        ControlFlow::Continue(())
    }

    fn pre_visit_table_factor(&mut self, factor: &TableFactor) -> ControlFlow<()> {
        match factor {
            TableFactor::Table {
                name, alias, args, ..
            } => {
                if args.is_some() {
                    self.derived = true;
                }
                if let (Some(alias), Some(table)) = (alias, last_part(name)) {
                    self.table_aliases.push((alias.name.value.clone(), table));
                }
            }
            _ => self.derived = true,
        }
        ControlFlow::Continue(())
    }

    fn pre_visit_query(&mut self, query: &Query) -> ControlFlow<()> {
        if let Some(with) = &query.with {
            self.ctes
                .extend(with.cte_tables.iter().map(|c| c.alias.name.value.clone()));
        }
        if let SetExpr::Select(select) = query.body.as_ref() {
            for item in &select.projection {
                if let SelectItem::ExprWithAlias { alias, .. } = item {
                    self.aliases.push(alias.value.clone());
                }
            }
        }
        ControlFlow::Continue(())
    }

    fn pre_visit_expr(&mut self, expr: &Expr) -> ControlFlow<()> {
        match expr {
            Expr::Identifier(ident) => self.columns.push((None, ident.value.clone())),
            Expr::CompoundIdentifier(parts) if parts.len() >= 2 => {
                let qualifier = parts[parts.len() - 2].value.clone();
                let column = parts[parts.len() - 1].value.clone();
                self.columns.push((Some(qualifier), column));
            }
            _ => {}
        }
        ControlFlow::Continue(())
    }
}

#[cfg(test)]
#[path = "../tests/schema_snapshot/mod.rs"]
mod tests;
