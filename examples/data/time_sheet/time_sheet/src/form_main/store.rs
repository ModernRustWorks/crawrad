//! Where the time sheet is kept: one SQLite file in the folder of the user.

use crawrad_binding::{DatasetAdapter, PortaDbBridge};
use crawrad_runtime::data_dir::data_dir;

/// What the database went through since the first version. Never change a step
/// already delivered: add another one at the end.
const STEPS: [(&str, &str); 1] = [("projects, entries and the clock", FIRST)];

const FIRST: &str = "
    CREATE TABLE projects (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL UNIQUE CHECK (trim(name) <> ''),
        color TEXT NOT NULL DEFAULT '#0F766E',
        planned NUMERIC NOT NULL DEFAULT 0 CHECK (planned >= 0)
    );
    CREATE TABLE entries (
        id INTEGER PRIMARY KEY,
        day TEXT NOT NULL,
        started TEXT,
        project TEXT NOT NULL CHECK (trim(project) <> ''),
        note TEXT,
        minutes INTEGER NOT NULL CHECK (minutes BETWEEN 1 AND 1440)
    );
    CREATE INDEX entries_by_day ON entries (day);
    CREATE TABLE running (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        since INTEGER NOT NULL,
        day TEXT NOT NULL,
        started TEXT NOT NULL,
        project TEXT NOT NULL,
        note TEXT
    );
    CREATE TRIGGER project_renamed AFTER UPDATE OF name ON projects BEGIN
        UPDATE entries SET project = NEW.name WHERE project = OLD.name;
        UPDATE running SET project = NEW.name WHERE project = OLD.name;
    END;
    INSERT INTO projects (name, color, planned) VALUES
        ('Client work', '#0F766E', 20), ('Study', '#B45309', 5), ('Admin', '#4F46E5', 3);
";

/// The clock while it runs. It is kept in the database, so it goes on when the
/// program is closed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Running {
    /// When it started, in seconds from 1970.
    pub since: u64,
    pub day: String,
    pub started: String,
    pub project: String,
    pub note: String,
}

/// The address of the database, for a `Connection`.
pub fn url() -> String {
    let file = data_dir("Time Sheet").join("time_sheet.db");
    format!("sqlite:{}", file.display())
}

/// Creates the tables the first time, and brings an older file up to date.
pub fn prepare(url: &str) -> Result<(), String> {
    PortaDbBridge::migrate(url, &STEPS).map(|_| ())
}

/// The clock left running, if any.
pub fn running(url: &str) -> Result<Option<Running>, String> {
    let table = PortaDbBridge::open_table(url, "running")?;
    let rows = table.collection().window(0, 1);
    Ok(rows.first().map(|row| Running {
        since: row["since"].parse().unwrap_or_default(),
        day: row["day"].clone(),
        started: row["started"].clone(),
        project: row["project"].clone(),
        note: row["note"].clone(),
    }))
}

/// Keeps the clock that runs, or that none does.
pub fn keep_running(url: &str, clock: Option<&Running>) -> Result<(), String> {
    let table = PortaDbBridge::open_table(url, "running")?;
    let empty = table.collection().window(0, 1).is_empty();
    let Some(clock) = clock else {
        return if empty { Ok(()) } else { said(table.delete()) };
    };
    said(if empty { table.insert() } else { table.edit() })?;
    let set = |table: &DatasetAdapter, field, value: &str| {
        table.field_or_create(field).set(value.to_string());
    };
    set(&table, "id", "1");
    set(&table, "since", &clock.since.to_string());
    set(&table, "day", &clock.day);
    set(&table, "started", &clock.started);
    set(&table, "project", &clock.project);
    set(&table, "note", &clock.note);
    said(table.post())
}

fn said<E: std::fmt::Display>(done: Result<(), E>) -> Result<(), String> {
    done.map_err(|why| why.to_string())
}

#[cfg(test)]
#[path = "../test/store/test.rs"]
mod tests;
